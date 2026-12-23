//! Cached lists, vectors and beacon states against plain ones: the same edits to several live clones of a value, with
//! every clone checked after every step. The names of the invariants are those of docs/cached-lists.md.

use crate::generate::Tape;
use crate::model::{self, Hasher, Root, T};
use crate::{check, describe, hex, note};
use ssz::cached::{Item, List, ProgressiveList, Vector};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Debug;
use std::sync::LazyLock;

static SHA: LazyLock<Hasher> = LazyLock::new(|| Hasher::new(model::sha));

macro_rules! ops {
    ($($name:ident)*) => {
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, PartialEq)]
        enum Op { $($name),* }
        const OPS: &[(Op, &str)] = &[$((Op::$name, stringify!($name))),*];
    };
}

// The second word of the tape has one bit for each, so each is in a run with even odds. The first row edits a list,
// the second needs clones or wire, and the third is for states.
ops! {
    set same lend touch assign resize push root
    fork drop copy recode damage
    scalars kept turn graft relimit overfull preset
}

const LISTS: usize = 13;

/// One of the first `n` operations that this run includes.
fn pick(tape: &mut Tape, on: u32, n: usize) -> Option<Op> {
    let ops: Vec<Op> = OPS[..n].iter().enumerate().filter(|(i, _)| on >> i & 1 == 1).map(|(_, o)| o.0).collect();
    if ops.is_empty() { None } else { Some(tape.pick(&ops)) }
}

/// Whether to find the hashes just before an operation, so that there are some for it to leave stale.
fn eager(tape: &mut Tape, on: u32) -> bool {
    let root = on >> Op::root as u32 & 1 == 1 && tape.chance(40);
    if root { note(|| "(root first)".into()); }
    root
}

fn names(on: u32, n: usize) -> String {
    OPS[..n].iter().enumerate().filter(|(i, _)| on >> i & 1 == 1).map(|(_, o)| o.1).collect::<Vec<_>>().join(",")
}

/// An item type, and the type that the model takes it for.
trait Sample: Item + Clone + PartialEq + Debug + 'static {
    fn t() -> T;
}

macro_rules! samples {
    ($($x:ty = $t:expr;)*) => { $(impl Sample for $x { fn t() -> T { $t } })* };
}

const U64: T = T::Uint(8);
const HASH: T = T::ByteVector(32);
fn record(ts: &[T]) -> T { T::Container(ts.to_vec()) }
fn validator() -> T { record(&[T::ByteVector(48), HASH, U64, T::Bool, U64, U64, U64, U64]) }
fn builder_withdrawal() -> T { record(&[T::ByteVector(20), U64, U64]) }

samples! {
    u8 = T::Uint(1);
    u64 = U64;
    bool = T::Bool;
    [u8; 32] = HASH;
}

macro_rules! common {
    ($($fork:ident)*) => { $(samples! {
        ssz::structs::$fork::Eth1Data = record(&[HASH, U64, HASH]);
        ssz::structs::$fork::Validator = validator();
        ssz::structs::$fork::HistoricalSummary = record(&[HASH, HASH]);
    })* };
}
macro_rules! pending {
    ($($fork:ident)*) => { $(samples! {
        ssz::structs::$fork::PendingDeposit = record(&[T::ByteVector(48), HASH, U64, T::ByteVector(96), U64]);
        ssz::structs::$fork::PendingPartialWithdrawal = record(&[U64, U64, U64]);
        ssz::structs::$fork::PendingConsolidation = record(&[U64, U64]);
    })* };
}
common! { deneb electra fulu gloas }
pending! { electra fulu gloas }
samples! {
    ssz::structs::gloas::Builder = record(&[T::ByteVector(48), T::Uint(1), T::ByteVector(20), U64, U64, U64]);
    ssz::structs::gloas::BuilderPendingPayment = record(&[U64, builder_withdrawal(), U64]);
    ssz::structs::gloas::BuilderPendingWithdrawal = builder_withdrawal();
    ssz::structs::gloas::Withdrawal = record(&[U64, U64, T::ByteVector(20), U64]);
}

/// Item types of a user's own, of widths that the library's don't have, with the trait's defaults where it gives any.
macro_rules! own {
    ($($name:ident $n:literal $basic:literal $t:expr;)*) => { $(
        #[derive(Clone, Debug, PartialEq)]
        struct $name([u8; $n]);
        impl Item for $name {
            fn width() -> usize { $n }
            fn basic() -> bool { $basic }
            fn read(bytes: &[u8]) -> Result<Self, ssz::Error> { bytes.try_into().map($name).map_err(|_| ssz::Error::Length) }
            fn put(&self, out: &mut [u8]) { out.copy_from_slice(&self.0) }
            fn root(&self) -> Root { SHA.root(&SHA.tree(&$t, &model::decode(&$t, &self.0).unwrap())) }
            fn copies(items: &[Self]) -> Vec<Self> { items.to_vec() }
            fn valid(&self) {}
        }
        impl Sample for $name { fn t() -> T { $t } }
    )* };
}
own! {
    Two 2 true T::Uint(2);
    Sixteen 16 true T::Uint(16);
    Number 32 true T::Uint(32);
    One 1 false T::ByteVector(1);
    Address 20 false T::ByteVector(20);
    Wide 200 false T::ByteVector(200);
    Large 2100 false T::ByteVector(2100);
}

/// A random item, whose own encoding and root are the model's.
fn sample<X: Sample>(tape: &mut Tape) -> X {
    let t = X::t();
    let v = tape.value(&t, &mut 64);
    let raw = model::encode(&t, &v).unwrap();
    let x = X::read(&raw).unwrap_or_else(|e| panic!("item {}: {e:?}", hex(&raw)));
    let mut out = vec![0; X::width()];
    x.put(&mut out);
    check!(ITEM_WIRE, out == raw, "item {} writes {}", hex(&raw), hex(&out));
    check!(ITEM_ROOT, x.root() == SHA.root(&SHA.tree(&t, &v)), "item {}", hex(&raw));
    x
}

/// Many items: a few random ones, each stamped with its place, so that two in the wrong order show.
fn samples<X: Sample>(tape: &mut Tape, n: usize) -> Vec<X> {
    let few: Vec<X> = (0..n.min(4)).map(|_| sample(tape)).collect();
    let start = tape.u64();
    (0..n)
        .map(|i| {
            let x = &few[i % few.len()];
            if X::t() == T::Bool || n <= 4 { return x.clone(); }
            let mut raw = vec![0; X::width()];
            x.put(&mut raw);
            let k = raw.len().min(8);
            raw[..k].copy_from_slice(&start.wrapping_add(i as u64).to_le_bytes()[..k]);
            X::read(&raw).unwrap()
        })
        .collect()
}

fn wire<X: Item>(xs: &[X]) -> Vec<u8> {
    let mut out = vec![0; xs.len() * X::width()];
    for (x, slot) in xs.iter().zip(out.chunks_mut(X::width())) { x.put(slot); }
    out
}

/// What the three kinds share.
trait Kind<X: Sample>: Clone {
    const FIXED: bool = false;
    /// The model's type. `n` is the limit, or a vector's count.
    fn t(n: usize) -> T;
    /// An empty one, if the kind has it.
    fn new(limit: usize) -> Option<Self>;
    fn start(xs: &[X], limit: usize) -> Option<Self>;
    fn decode(wire: &[u8], n: usize) -> Option<Self>;
    fn encode(&self) -> Option<Vec<u8>>;
    fn len(&self) -> usize;
    fn limit(&self) -> usize;
    fn get(&self, i: usize) -> Option<&X>;
    fn get_mut(&mut self, i: usize) -> Option<&mut X>;
    fn set(&mut self, i: usize, x: X) -> bool;
    fn to_vec(&self) -> Vec<X>;
    fn assign(&mut self, xs: &[X]) -> bool;
    fn push(&mut self, x: X) -> bool;
    fn root(&mut self) -> Root;
    fn look(&self) -> Root;
}

macro_rules! kinds {
    ($($c:ident $t:expr;)*) => { $(impl<X: Sample> Kind<X> for $c<X> {
        fn t(n: usize) -> T { $t(T::List(Box::new(X::t()), n)) }
        fn new(limit: usize) -> Option<Self> {
            let c = $c::new(limit);
            check!(LIST_LEN, c.is_empty(), "a new list has {} items", c.len());
            Some(c)
        }
        fn start(xs: &[X], limit: usize) -> Option<Self> { $c::from_slice(xs, limit).ok() }
        fn limit(&self) -> usize { $c::limit(self) }
        fn push(&mut self, x: X) -> bool { $c::push(self, x).is_ok() }
        shared!($c X);
    })* };
}
macro_rules! shared {
    ($c:ident $x:ident) => {
        fn decode(wire: &[u8], n: usize) -> Option<Self> { $c::ssz_decode(wire, n).ok() }
        fn encode(&self) -> Option<Vec<u8>> { self.ssz_encode().ok() }
        fn len(&self) -> usize { $c::len(self) }
        fn get(&self, i: usize) -> Option<&$x> { $c::get(self, i) }
        fn get_mut(&mut self, i: usize) -> Option<&mut $x> { $c::get_mut(self, i) }
        fn set(&mut self, i: usize, x: $x) -> bool { $c::set(self, i, x).is_ok() }
        fn to_vec(&self) -> Vec<$x> { $c::to_vec(self) }
        fn assign(&mut self, xs: &[$x]) -> bool { $c::assign(self, xs).is_ok() }
        fn root(&mut self) -> Root { self.hash_tree_root() }
        fn look(&self) -> Root { $c::root(self) }
    };
}
kinds! {
    List (|list| list);
    ProgressiveList (|list| T::Progressive(Box::new(list), vec![]));
}
impl<X: Sample> Kind<X> for Vector<X> {
    const FIXED: bool = true;
    fn t(n: usize) -> T { T::Vector(Box::new(X::t()), n) }
    fn new(_: usize) -> Option<Self> { None }
    fn start(xs: &[X], _: usize) -> Option<Self> { Vector::from_slice(xs).ok() }
    fn limit(&self) -> usize { Vector::len(self) }
    fn push(&mut self, _: X) -> bool { false }
    shared!(Vector X);
}

/// A count on either side of a leaf node, a power of two or the end of a progressive subtree.
fn edge<X: Sample>(tape: &mut Tape, chunks: usize) -> usize {
    let per = if X::basic() { 32 / X::width() } else { 1 };
    let leaf = if X::basic() { 128 } else { 16 };
    let at = match tape.below(8) {
        0 => return tape.below(4),
        1..=3 => tape.pick(&[1, 5, 21, 85, 341, 1365]),
        4 | 5 => leaf << tape.below(6),
        6 => leaf * (1 + tape.below(9)),
        _ => 1 + tape.below(3 * leaf),
    };
    (at.min(chunks) * per + tape.below(5)).saturating_sub(2)
}

/// One edit of a list or vector and of its plain items.
fn edit<X: Sample, C: Kind<X>>(tape: &mut Tape, op: Op, c: &mut C, p: &mut Vec<X>, chunks: usize) {
    // More than two pages of numbers, also in a state.
    let chunks = if X::basic() { chunks.max(300) } else { chunks };
    let most = chunks * if X::basic() { 32 / X::width() } else { 1 };
    // Items near the last one often.
    let i = if tape.chance(30) { (p.len() + 1).saturating_sub(tape.below(4)) } else { tape.below(p.len() + 2) };
    match op {
        Op::set | Op::same => {
            let x = if op == Op::same { p.get(i).cloned() } else { None }.unwrap_or_else(|| sample(tape));
            note(|| format!("{i}={x:?}"));
            check!(LIST_BOUNDS, c.set(i, x.clone()) == (i < p.len()), "set {i} of {}", p.len());
            if let Some(y) = p.get_mut(i) { *y = x; }
        }
        Op::lend | Op::touch => {
            note(|| format!("{i}"));
            let lent = c.get_mut(i);
            check!(LIST_BOUNDS, lent.is_some() == (i < p.len()), "get_mut {i} of {}", p.len());
            if let (Some(a), Some(b)) = (lent, p.get_mut(i)) {
                check!(LIST_LENT, a == b, "item {i} is {b:?}, lends {a:?}");
                if op == Op::lend { *b = sample(tape); *a = b.clone(); }
            }
        }
        Op::assign => {
            let mut xs = c.to_vec();
            check!(LIST_VEC, xs == *p, "to_vec {xs:?}, not {p:?}");
            for _ in 0..tape.below(4) {
                if xs.is_empty() { break; }
                let i = tape.below(xs.len());
                note(|| format!("{i}"));
                xs[i] = sample(tape);
            }
            check!(LIST_ASSIGN, c.assign(&xs), "as many items refused");
            *p = xs;
        }
        Op::resize => {
            let n = if tape.chance(50) { edge::<X>(tape, chunks) } else { (p.len() + tape.below(5)).saturating_sub(2) };
            note(|| format!("to {n}"));
            let mut xs = p.clone();
            if tape.chance(30) { xs.clear(); }
            xs.truncate(n);
            let more = n - xs.len();
            xs.extend(samples(tape, more));
            let fits = if C::FIXED { n == p.len() } else { n <= c.limit() };
            check!(LIST_ASSIGN, c.assign(&xs) == fits, "{n} items over {}, limit {}", p.len(), c.limit());
            if fits { *p = xs; }
        }
        Op::push => {
            // One, or enough to cross into another leaf.
            let n = if tape.chance(60) { 1 } else { 1 + tape.below(if X::basic() { 1100 / X::width() } else { 36 }) };
            note(|| format!("{n}"));
            for x in samples::<X>(tape, n) {
                if p.len() >= most { break; }
                let fits = !C::FIXED && p.len() < c.limit();
                check!(LIST_FULL, c.push(x.clone()) == fits, "push on {} of {}", p.len(), c.limit());
                if fits { p.push(x); } else { break; }
            }
        }
        Op::root => { c.root(); }
        _ => unreachable!(),
    }
}

/// A list, the items it should hold, and what follows from them.
struct Pair<C, X> { c: C, p: Vec<X>, wire: Vec<u8>, root: Root }

impl<X: Sample, C: Kind<X>> Pair<C, X> {
    fn new(c: C, p: Vec<X>) -> Self {
        let mut it = Pair { c, p, wire: vec![], root: [0; 32] };
        it.expect();
        it
    }

    fn n(&self) -> usize { if C::FIXED { self.p.len() } else { self.c.limit() } }

    /// Works out the encoding and root again, from the plain items alone.
    fn expect(&mut self) {
        self.wire = wire(&self.p);
        let t = C::t(self.n());
        self.root = SHA.root(&SHA.tree(&t, &model::decode(&t, &self.wire).unwrap()));
    }

    fn check(&self, limit: usize) {
        let (c, p) = (&self.c, &self.p);
        check!(LIST_LEN, c.len() == p.len() && (C::FIXED || c.limit() == limit), "len {} of {}, limit {}", c.len(), p.len(), c.limit());
        for i in 0..p.len() + 2 { check!(LIST_ITEMS, c.get(i) == p.get(i), "item {i} is {:?}, not {:?}", c.get(i), p.get(i)); }
        check!(LIST_WIRE, c.encode().as_ref() == Some(&self.wire), "encodes {:?}", c.encode().map(|b| hex(&b)));
        check!(LIST_LOOK, c.look() == self.root, "root {}, not {}", hex(&c.look()), hex(&self.root));
        // A clone's root, so that the list itself stays as stale as it was.
        let root = c.clone().root();
        check!(LIST_ROOT, root == self.root, "root {}, not {}", hex(&root), hex(&self.root));
    }
}

fn list<X: Sample, C: Kind<X>>(tape: &mut Tape, on: u32, name: &str) {
    // The model hashes a record many times, so few cases have many.
    // Our own large item hashes slowest, as its root is the model's.
    let chunks = if X::width() > 1000 { 40 } else if tape.chance(6) { 1400 } else if X::width() > 32 { 90 } else { 350 };
    let count = edge::<X>(tape, chunks).max(C::FIXED as usize);
    let limit = match tape.below(8) {
        0 | 1 => count,
        2 => count + tape.below(4),
        3 => edge::<X>(tape, chunks).max(count),
        4 => usize::MAX - tape.below(40),
        5 => (1usize << tape.below(64)).max(count) + tape.below(2),
        _ => 1 << 40,
    };
    describe(|| format!("ops=[{}] {name} start={count} limit={limit}", names(on, LISTS)));
    let p: Vec<X> = samples(tape, count);
    check!(LIST_START, C::FIXED || limit == 0 || C::start(&samples(tape, 3), 2).is_none(), "three items under a limit of 2");
    // From nothing, item by item: the tree then has grown to the size that the others are built at.
    let grown = if tape.chance(30) { C::new(limit) } else { None };
    note(|| if grown.is_some() { "grown".into() } else { "built".into() });
    let c = match grown {
        Some(mut c) => {
            for x in &p { check!(LIST_FULL, c.push(x.clone()), "push on {} of {limit}", c.len()); }
            c
        }
        None => C::start(&p, limit).unwrap(),
    };
    let mut live = vec![Pair::new(c, p)];
    live[0].check(limit);
    for _ in 0..4 + tape.below(16) {
        let Some(op) = pick(tape, on, LISTS) else { break };
        let k = tape.below(live.len());
        note(|| format!("\n  {} on {k}:", OPS[op as usize].1));
        let count = live.len();
        let it = &mut live[k];
        if eager(tape, on) { it.c.root(); }
        match op {
            Op::fork if count < 4 => { let copy = Pair::new(it.c.clone(), it.p.clone()); live.push(copy); }
            Op::fork => {}
            Op::drop => if count > 1 { live.swap_remove(k); },
            Op::copy => {
                let from = tape.below(count);
                note(|| format!("from {from}"));
                live[k] = Pair::new(live[from].c.clone(), live[from].p.clone());
            }
            Op::recode => {
                let new = C::decode(&it.wire, it.n());
                check!(LIST_DECODE, new.is_some(), "its own encoding is refused");
                it.c = new.unwrap();
            }
            Op::damage => {
                let mut bytes = it.wire.clone();
                tape.mutate(&mut bytes);
                note(|| hex(&bytes));
                let v = model::decode(&C::t(it.n()), &bytes);
                let new = C::decode(&bytes, it.n());
                check!(LIST_DECODE, new.is_some() == v.is_some(), "accepts: {}, model: {}", new.is_some(), v.is_some());
                if let Some(c) = new {
                    let p = bytes.chunks(X::width()).map(|b| X::read(b).unwrap()).collect();
                    *it = Pair::new(c, p);
                }
            }
            op => {
                edit(tape, op, &mut it.c, &mut it.p, chunks);
                if !matches!(op, Op::root | Op::touch | Op::same) { it.expect(); }
            }
        }
        for it in &live { it.check(limit); }
    }
}

fn lists<X: Sample>(tape: &mut Tape, on: u32) {
    let name = std::any::type_name::<X>().trim_start_matches("ssz::structs::");
    match tape.below(3) {
        0 => list::<X, List<X>>(tape, on, &format!("List<{name}>")),
        1 => list::<X, ProgressiveList<X>>(tape, on, &format!("ProgressiveList<{name}>")),
        _ => list::<X, Vector<X>>(tape, on, &format!("Vector<{name}>")),
    }
}

pub fn run(data: &[u8]) {
    let mut tape = Tape::new(data);
    let tape = &mut tape;
    let on = tape.u32();
    match tape.below(32) {
        0 => lists::<u8>(tape, on),
        1 | 2 => lists::<u64>(tape, on),
        3 => lists::<bool>(tape, on),
        4 | 5 => lists::<[u8; 32]>(tape, on),
        6 | 7 => lists::<ssz::structs::deneb::Validator>(tape, on),
        8 => lists::<ssz::structs::electra::PendingDeposit>(tape, on),
        9 => lists::<ssz::structs::gloas::BuilderPendingPayment>(tape, on),
        10 => lists::<ssz::structs::fulu::PendingConsolidation>(tape, on),
        11 => lists::<Two>(tape, on),
        12 => lists::<Sixteen>(tape, on),
        13 => lists::<Number>(tape, on),
        14 => lists::<One>(tape, on),
        15 => lists::<Address>(tape, on),
        16 => lists::<Wide>(tape, on),
        17 => lists::<Large>(tape, on),
        18..=20 => deneb::run(tape, on),
        21..=23 => electra::run(tape, on),
        24..=26 => fulu::run(tape, on),
        _ => gloas::run(tape, on),
    }
}

/// The chunks that a state's list may grow to.
const FIELD: usize = 90;

/// A state's fields by kind. `turns` are pairs of fields of one type that a state swaps or moves along.
macro_rules! state {
    ($fork:ident, $schema:path, scalars [$($s:ident)*], lists [$($l:ident)*], vectors [$($v:ident)*], kept [$($k:ident)*],
     turns [$($a:ident $b:ident,)*]) => {
        mod $fork {
            use super::*;
            use ssz::cached::$fork::BeaconState as Cached;
            use ssz::structs::$fork::BeaconState as Plain;

            static TYPES: LazyLock<[T; 2]> = LazyLock::new(|| [false, true].map(|m| crate::model_type(&$schema(m))));

            thread_local! {
                static EMPTY: RefCell<HashMap<bool, Plain>> = RefCell::default();
            }

            fn empty(m: bool) -> Plain {
                EMPTY.with(|all| {
                    all.borrow_mut().entry(m).or_insert_with(|| {
                        let t = &TYPES[m as usize];
                        Plain::ssz_decode(&model::encode(t, &model::default(t).unwrap()).unwrap(), m).unwrap()
                    }).clone()
                })
            }

            struct Pair { c: Cached, p: Plain, wire: Option<Vec<u8>>, root: Option<Root> }

            impl Pair {
                fn new(c: Cached, p: Plain, m: bool) -> Pair {
                    let mut it = Pair { c, p, wire: None, root: None };
                    it.expect(m);
                    it
                }
                fn expect(&mut self, m: bool) {
                    self.wire = self.p.ssz_encode(m).ok();
                    self.root = self.p.hash_tree_root(m).ok();
                }
                fn check(&self, m: bool) {
                    let wire = self.c.ssz_encode(m).ok();
                    check!(STATE_WIRE, wire == self.wire, "encodes {:?}, not {:?}", wire.map(|b| hex(&b)), self.wire.as_ref().map(|b| hex(b)));
                    let look = self.c.root(m).ok();
                    check!(STATE_LOOK, look == self.root, "root {look:?}, not {:?}", self.root);
                    let root = self.c.clone().hash_tree_root(m).ok();
                    check!(STATE_ROOT, root == self.root, "root {root:?}, not {:?}", self.root);
                }
            }

            /// Gives a list field items that a list of another limit holds, or more than the state takes.
            fn refit<X: Sample, C: Kind<X>>(tape: &mut Tape, op: Op, c: &mut C, p: &mut Vec<X>) {
                let limit = c.limit();
                if op == Op::overfull && (C::FIXED || limit < 3000) {
                    let n = if C::FIXED && tape.chance(50) { limit - (limit > 1) as usize } else { limit + 1 + tape.below(3) };
                    p.truncate(n);
                    p.extend(samples(tape, n - p.len()));
                }
                let limit = tape.pick(&[p.len(), p.len() + 1, limit.saturating_add(1).max(p.len()), 1 << 40, usize::MAX]);
                note(|| format!("{} items, limit {limit}", p.len()));
                *c = C::start(p, limit).unwrap();
            }

            pub fn run(tape: &mut Tape, on: u32) {
                // Few cases are mainnet states, whose plain root takes milliseconds.
                let m = tape.u32() % 1024 != 7;
                let t = &TYPES[m as usize];
                let bytes = model::encode(t, &tape.value(t, &mut 200)).unwrap();
                let other = Plain::ssz_decode(&bytes, m).unwrap();
                let from = tape.below(2);
                describe(|| format!("ops=[{}] {} state minimal={m} from={} generated={}", names(on, OPS.len()), stringify!($fork),
                    if from == 0 { "the default" } else { "the generated" }, if m { hex(&bytes) } else { "(a mainnet state)".into() }));
                let start = if from == 0 { empty(m) } else { other.clone() };
                let c = Cached::ssz_decode(&start.ssz_encode(m).unwrap(), m);
                check!(STATE_DECODE, c.is_ok(), "a valid state is refused: {:?}", c.as_ref().err());
                let mut live = vec![Pair::new(c.unwrap_or_else(|_| unreachable!()), start, m)];
                live[0].check(m);
                for _ in 0..if m { 4 + tape.below(16) } else { 6 } {
                    let Some(op) = pick(tape, on, OPS.len()) else { break };
                    let k = tape.below(live.len());
                    note(|| format!("\n  {} on {k}:", OPS[op as usize].1));
                    if eager(tape, on) { let _ = live[k].c.hash_tree_root(m); }
                    step(tape, op, &mut live, k, m, &other);
                    if !matches!(op, Op::root | Op::drop | Op::recode) && k < live.len() { live[k].expect(m); }
                    for it in &live { it.check(m); }
                }
                // At the end, the plain struct's own root against the model's.
                if let Some(wire) = &live[0].wire {
                    let v = model::decode(t, wire).unwrap();
                    check!(NATIVE_ROOT, Some(SHA.root(&SHA.tree(t, &v))) == live[0].root, "the plain struct's root {:?}", live[0].root);
                }
            }

            #[allow(unused_assignments)]
            fn step(tape: &mut Tape, op: Op, live: &mut Vec<Pair>, k: usize, m: bool, other: &Plain) {
                let count = live.len();
                let from = tape.below(count);
                match op {
                    Op::fork => {
                        let copy = Pair::new(live[k].c.clone(), live[k].p.clone(), m);
                        if count < 4 { live.push(copy); }
                        return;
                    }
                    Op::drop => { if count > 1 { live.swap_remove(k); } return; }
                    Op::copy => {
                        note(|| format!("from {from}"));
                        live[k] = Pair::new(live[from].c.clone(), live[from].p.clone(), m);
                        return;
                    }
                    Op::recode => {
                        if let Some(wire) = &live[k].wire {
                            let new = Cached::ssz_decode(wire, m);
                            check!(STATE_DECODE, new.is_ok(), "its own encoding is refused: {:?}", new.as_ref().err());
                            live[k].c = new.unwrap_or_else(|_| unreachable!());
                        }
                        return;
                    }
                    Op::damage => {
                        let Some(wire) = &live[k].wire else { return };
                        let mut bytes = wire.clone();
                        tape.mutate(&mut bytes);
                        note(|| hex(&bytes));
                        let (c, p) = (Cached::ssz_decode(&bytes, m), Plain::ssz_decode(&bytes, m));
                        check!(STATE_REFUSE, c.is_ok() == p.is_ok(), "cached {:?}, plain {:?}", c.as_ref().err(), p.as_ref().err());
                        if let (Ok(c), Ok(p)) = (c, p) { live[k] = Pair::new(c, p, m); }
                        return;
                    }
                    Op::root => {
                        let root = live[k].c.hash_tree_root(m).ok();
                        check!(STATE_ROOT, root == live[k].root, "root {root:?}, not {:?}", live[k].root);
                        return;
                    }
                    Op::preset => {
                        // The other preset refuses a state of this one, and leaves no hash of its own behind.
                        let it = &mut live[k];
                        check!(STATE_ROOT, it.c.hash_tree_root(!m).ok() == it.p.hash_tree_root(!m).ok(), "in the other preset");
                        check!(STATE_WIRE, it.c.ssz_encode(!m).ok() == it.p.ssz_encode(!m).ok(), "in the other preset");
                        return;
                    }
                    Op::scalars => {
                        let source = if tape.chance(50) { empty(m) } else { other.clone() };
                        let Pair { c, p, .. } = &mut live[k];
                        $(if tape.chance(30) {
                            note(|| stringify!($s).into());
                            c.$s = source.$s.clone();
                            p.$s = source.$s.clone();
                        })*
                        let x = tape.u64();
                        c.slot = x;
                        p.slot = x;
                        return;
                    }
                    Op::turn => {
                        let Pair { c, p, .. } = &mut live[k];
                        let mut at = tape.below([$(stringify!($a)),*].len()) as isize;
                        let swap = tape.chance(50);
                        $(if at == 0 {
                            note(|| format!("{} {} swap={swap}", stringify!($a), stringify!($b)));
                            if swap {
                                std::mem::swap(&mut c.$a, &mut c.$b);
                                std::mem::swap(&mut p.$a, &mut p.$b);
                            } else {
                                c.$a = c.$b.clone();
                                p.$a = p.$b.clone();
                            }
                        } at -= 1;)*
                        return;
                    }
                    Op::kept => {
                        let source = if tape.chance(50) { empty(m) } else { other.clone() };
                        let mut at = tape.below([$(stringify!($k)),*].len()) as isize;
                        // A committee that is too short, or too long, has no encoding.
                        let wrong = tape.chance(10);
                        $(if at == 0 {
                            note(|| stringify!($k).into());
                            live[k].c.$k.set(source.$k.clone());
                            live[k].p.$k = source.$k.clone();
                        } at -= 1;)*
                        let Pair { c, p, .. } = &mut live[k];
                        if wrong {
                            note(|| "a short committee".into());
                            p.next_sync_committee.pubkeys.pop();
                            c.next_sync_committee.set(p.next_sync_committee.clone());
                        }
                        $(check!(STATE_KEPT, *c.$k.get() == p.$k, "{}", stringify!($k));)*
                        return;
                    }
                    _ => {}
                }
                // An operation on one list or vector.
                let mut at = tape.below([$(stringify!($l),)* $(stringify!($v)),*].len()) as isize;
                $(if at == 0 { note(|| stringify!($l).into()); field!(tape, op, live, k, from, $l); } at -= 1;)*
                $(if at == 0 { note(|| stringify!($v).into()); field!(tape, op, live, k, from, $v); } at -= 1;)*
            }
        }
    };
}

macro_rules! field {
    ($tape:ident, $op:ident, $live:ident, $k:ident, $from:ident, $f:ident) => {
        if $op == Op::graft {
            // The field of another state, with the tree that both then share.
            note(|| format!("from {}", $from));
            let (c, p) = ($live[$from].c.$f.clone(), $live[$from].p.$f.clone());
            $live[$k].c.$f = c;
            $live[$k].p.$f = p;
        } else {
            let it = &mut $live[$k];
            if matches!($op, Op::relimit | Op::overfull) {
                refit($tape, $op, &mut it.c.$f, &mut it.p.$f);
            } else {
                edit($tape, $op, &mut it.c.$f, &mut it.p.$f, FIELD);
            }
        }
    };
}

state!(deneb, ssz::deneb::state,
    scalars [genesis_time genesis_validators_root fork latest_block_header eth1_data eth1_deposit_index justification_bits
        previous_justified_checkpoint current_justified_checkpoint finalized_checkpoint next_withdrawal_index
        next_withdrawal_validator_index],
    lists [historical_roots eth1_data_votes validators balances previous_epoch_participation current_epoch_participation
        inactivity_scores historical_summaries],
    vectors [block_roots state_roots randao_mixes slashings],
    kept [current_sync_committee next_sync_committee latest_execution_payload_header],
    turns [previous_epoch_participation current_epoch_participation, current_sync_committee next_sync_committee,
        block_roots state_roots, balances inactivity_scores,]);

state!(electra, ssz::forks::electra_beacon_state,
    scalars [genesis_time genesis_validators_root fork latest_block_header eth1_data eth1_deposit_index justification_bits
        previous_justified_checkpoint current_justified_checkpoint finalized_checkpoint next_withdrawal_index
        next_withdrawal_validator_index deposit_requests_start_index deposit_balance_to_consume exit_balance_to_consume
        earliest_exit_epoch consolidation_balance_to_consume earliest_consolidation_epoch],
    lists [historical_roots eth1_data_votes validators balances previous_epoch_participation current_epoch_participation
        inactivity_scores historical_summaries pending_deposits pending_partial_withdrawals pending_consolidations],
    vectors [block_roots state_roots randao_mixes slashings],
    kept [current_sync_committee next_sync_committee latest_execution_payload_header],
    turns [previous_epoch_participation current_epoch_participation, current_sync_committee next_sync_committee,
        block_roots state_roots, balances inactivity_scores,]);

state!(fulu, ssz::forks::fulu_beacon_state,
    scalars [genesis_time genesis_validators_root fork latest_block_header eth1_data eth1_deposit_index justification_bits
        previous_justified_checkpoint current_justified_checkpoint finalized_checkpoint next_withdrawal_index
        next_withdrawal_validator_index deposit_requests_start_index deposit_balance_to_consume exit_balance_to_consume
        earliest_exit_epoch consolidation_balance_to_consume earliest_consolidation_epoch],
    lists [historical_roots eth1_data_votes validators balances previous_epoch_participation current_epoch_participation
        inactivity_scores historical_summaries pending_deposits pending_partial_withdrawals pending_consolidations],
    vectors [block_roots state_roots randao_mixes slashings proposer_lookahead],
    kept [current_sync_committee next_sync_committee latest_execution_payload_header],
    turns [previous_epoch_participation current_epoch_participation, current_sync_committee next_sync_committee,
        block_roots state_roots, balances inactivity_scores,]);

state!(gloas, ssz::forks::gloas_beacon_state,
    scalars [genesis_time genesis_validators_root fork latest_block_header eth1_data eth1_deposit_index justification_bits
        previous_justified_checkpoint current_justified_checkpoint finalized_checkpoint latest_block_hash next_withdrawal_index
        next_withdrawal_validator_index deposit_requests_start_index deposit_balance_to_consume exit_balance_to_consume
        earliest_exit_epoch consolidation_balance_to_consume earliest_consolidation_epoch next_withdrawal_builder_index
        execution_payload_availability],
    lists [historical_roots eth1_data_votes validators balances previous_epoch_participation current_epoch_participation
        inactivity_scores historical_summaries pending_deposits pending_partial_withdrawals pending_consolidations builders
        builder_pending_withdrawals payload_expected_withdrawals],
    vectors [block_roots state_roots randao_mixes slashings proposer_lookahead builder_pending_payments],
    kept [current_sync_committee next_sync_committee latest_execution_payload_bid ptc_window],
    turns [previous_epoch_participation current_epoch_participation, current_sync_committee next_sync_committee,
        block_roots state_roots, balances inactivity_scores,]);
