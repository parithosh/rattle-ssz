//! Random runs of the cached lists against a plain `Vec` and the generic codec. Each run leaves out about half of the
//! operations, and a failure names the seed, the operations in play and the invariant that broke.

use super::*;
use cached::{Item, List, ProgressiveList, Vector};
use std::fmt::Debug;
use structs::deneb::Validator;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() >> 33) as usize % n
    }
}

/// An item type as the tests see it: its schema, a random item, and its value.
trait Sample: Item + Clone + PartialEq + Debug {
    fn schema() -> Schema;
    fn random(r: &mut Rng) -> Self;
    fn plain(&self) -> Value;
}

impl Sample for u64 {
    fn schema() -> Schema { Schema::Uint64 }
    fn random(r: &mut Rng) -> u64 { r.next() }
    fn plain(&self) -> Value { Value::Uint64(*self) }
}

impl Sample for u8 {
    fn schema() -> Schema { Schema::Uint8 }
    fn random(r: &mut Rng) -> u8 { r.next() as u8 }
    fn plain(&self) -> Value { Value::Uint8(*self) }
}

impl Sample for bool {
    fn schema() -> Schema { Schema::Bool }
    fn random(r: &mut Rng) -> bool { r.next() & 1 == 1 }
    fn plain(&self) -> Value { Value::Bool(*self) }
}

impl Sample for [u8; 32] {
    fn schema() -> Schema { Schema::ByteVector(32) }
    fn random(r: &mut Rng) -> [u8; 32] { std::array::from_fn(|_| r.next() as u8) }
    fn plain(&self) -> Value { Value::Bytes(self.to_vec()) }
}

impl Sample for Validator {
    fn schema() -> Schema {
        use Schema::*;
        Container(vec![ByteVector(48), ByteVector(32), Uint64, Bool, Uint64, Uint64, Uint64, Uint64])
    }
    fn random(r: &mut Rng) -> Validator {
        // Often equal epochs, as in a real registry.
        let epoch = [0, u64::MAX, r.next()][r.below(3)];
        Validator {
            pubkey: std::array::from_fn(|_| r.next() as u8),
            withdrawal_credentials: [r.below(2) as u8; 32],
            effective_balance: 32_000_000_000,
            slashed: r.below(8) == 0,
            activation_eligibility_epoch: epoch,
            activation_epoch: epoch,
            exit_epoch: u64::MAX,
            withdrawable_epoch: r.next(),
        }
    }
    fn plain(&self) -> Value { self.to_value() }
}

fn items<T: Sample>(r: &mut Rng, n: usize) -> Vec<T> {
    (0..n).map(|_| T::random(r)).collect()
}

fn sequence<T: Sample>(xs: &[T]) -> Value {
    Value::Sequence(xs.iter().map(T::plain).collect())
}

/// The state under test and the items that it should hold.
struct Pair<C, T> {
    cached: C,
    plain: Vec<T>,
}

const OPS: [&str; 10] = ["set", "lend", "assign", "resize", "push", "pop", "root", "fork", "drop", "recode"];

/// The operations of a run, each with even odds.
fn pick_ops(r: &mut Rng) -> Vec<&'static str> {
    OPS.iter().copied().filter(|_| r.below(2) == 0).collect()
}

/// The two kinds of list, so that one run covers both.
trait Cached<T>: Sized {
    fn schema(item: Schema, limit: usize) -> Schema;
    fn start(items: &[T], limit: usize) -> Option<Self>;
    fn decode(wire: &[u8], limit: usize) -> Option<Self>;
    fn encode(&self) -> Result<Vec<u8>, Error>;
    fn size(&self) -> (usize, usize);
    fn at(&self, i: usize) -> Option<&T>;
    fn lend(&mut self, i: usize) -> Option<&mut T>;
    fn put(&mut self, i: usize, x: T) -> bool;
    fn items(&self) -> Vec<T>;
    /// The items by a walk over the list.
    fn walk(&self) -> Vec<T>;
    fn pop(&mut self, n: usize) -> bool;
    fn fill(&mut self, xs: &[T]) -> bool;
    fn add(&mut self, x: T) -> bool;
    fn root(&mut self) -> Root;
    fn look(&self) -> Root;
    fn fork(&self) -> Self;
}

macro_rules! cached {
    ($list:ident, $schema:expr, $walk:expr) => {
        impl<T: Item + Clone + PartialEq> Cached<T> for $list<T> {
            fn schema(item: Schema, limit: usize) -> Schema { $schema(Schema::List(Box::new(item), limit)) }
            fn start(items: &[T], limit: usize) -> Option<Self> { $list::from_slice(items, limit).ok() }
            fn decode(wire: &[u8], limit: usize) -> Option<Self> { $list::ssz_decode(wire, limit).ok() }
            fn encode(&self) -> Result<Vec<u8>, Error> { self.ssz_encode() }
            fn size(&self) -> (usize, usize) { (self.len(), self.limit()) }
            fn at(&self, i: usize) -> Option<&T> { self.get(i) }
            fn lend(&mut self, i: usize) -> Option<&mut T> { self.get_mut(i) }
            fn put(&mut self, i: usize, x: T) -> bool { self.set(i, x).is_ok() }
            fn items(&self) -> Vec<T> { self.to_vec() }
            fn walk(&self) -> Vec<T> { $walk(self) }
            fn pop(&mut self, n: usize) -> bool { self.pop_front(n).is_ok() }
            fn fill(&mut self, xs: &[T]) -> bool { self.assign(xs).is_ok() }
            fn add(&mut self, x: T) -> bool { self.push(x).is_ok() }
            fn root(&mut self) -> Root { self.hash_tree_root() }
            fn look(&self) -> Root { $list::root(self) }
            fn fork(&self) -> Self { self.clone() }
        }
    };
}

macro_rules! by_runs {
    ($list:ty) => {
        |list: &$list| {
            let mut out = Vec::new();
            while !list.run(out.len()).is_empty() { out.extend_from_slice(list.run(out.len())); }
            let mut each = Vec::new();
            for x in list.iter() { each.push(x.clone()); }
            assert!(each == out, "LIST-ITER");
            out
        }
    };
}

cached!(List, |list| list, by_runs!(List<T>));
cached!(ProgressiveList, |list| Schema::Progressive(Box::new(list), vec![]), by_runs!(ProgressiveList<T>));

fn check_list<T: Sample, L: Cached<T>>(p: &Pair<L, T>, limit: usize, at: &str) {
    let schema = L::schema(T::schema(), limit);
    let value = sequence(&p.plain);
    assert_eq!(p.cached.size(), (p.plain.len(), limit), "LIST-LEN {at}");
    assert!((0..=p.plain.len()).all(|i| p.cached.at(i) == p.plain.get(i)), "LIST-ITEMS {at}");
    assert_eq!(p.cached.walk(), p.plain, "LIST-WALK {at}");
    assert_eq!(p.cached.encode(), schema.encode(&value), "LIST-WIRE {at}");
    // A clone's root, so that the list itself stays as stale as it was.
    let root = schema.hash_tree_root(&value);
    assert_eq!(Ok(p.cached.fork().root()), root, "LIST-ROOT {at}");
    assert_eq!(Ok(p.cached.look()), root, "LIST-LOOK {at}");
}

fn list_run<T: Sample, L: Cached<T>>(seed: u64, limit: usize, start: usize, steps: usize) {
    let mut r = Rng(seed);
    let ops = pick_ops(&mut r);
    let plain = items::<T>(&mut r, start.min(limit));
    let cached = L::start(&plain, limit).unwrap();
    let mut live = vec![Pair { cached, plain }];
    for step in 0..steps {
        let k = r.below(live.len());
        let op = if ops.is_empty() { "none" } else { ops[r.below(ops.len())] };
        let at = format!("seed {seed} limit {limit} ops {ops:?} step {step} {op} on {k}");
        let count = live.len();
        let p = &mut live[k];
        match op {
            "set" => {
                let i = r.below(p.plain.len() + 1);
                // Half of the writes change nothing.
                let x = if r.below(2) == 0 { p.plain.get(i).cloned() } else { None }.unwrap_or_else(|| T::random(&mut r));
                assert_eq!(p.cached.put(i, x.clone()), i < p.plain.len(), "LIST-BOUNDS {at}");
                if let Some(y) = p.plain.get_mut(i) { *y = x; }
            }
            "lend" => {
                let i = r.below(p.plain.len() + 1);
                let x = T::random(&mut r);
                match (p.cached.lend(i), p.plain.get_mut(i)) {
                    (Some(a), Some(b)) => {
                        assert_eq!(a, b, "LIST-LENT {at}");
                        *a = x.clone();
                        *b = x;
                    }
                    (None, None) => {}
                    _ => panic!("LIST-BOUNDS {at}"),
                }
            }
            "assign" => {
                // As many items, a few of them new, or another count.
                let mut xs = p.cached.items();
                assert_eq!(xs, p.plain, "LIST-VEC {at}");
                if r.below(2) == 0 { let n = r.below(3 * p.plain.len() + 2); xs = items(&mut r, n); }
                for _ in 0..r.below(3) { if !xs.is_empty() { let i = r.below(xs.len()); xs[i] = T::random(&mut r); } }
                assert_eq!(p.cached.fill(&xs), xs.len() <= limit, "LIST-ASSIGN {at}");
                if xs.len() <= limit { p.plain = xs; }
            }
            "resize" => {
                // Fewer items or some more, and at times one of the others changed.
                let mut xs = p.plain.clone();
                if r.below(2) == 0 { xs.truncate(r.below(xs.len() + 1)); } else { let n = r.below(xs.len() / 3 + 2); xs.extend(items::<T>(&mut r, n)); }
                if r.below(2) == 0 && !xs.is_empty() { let i = r.below(xs.len()); xs[i] = T::random(&mut r); }
                assert_eq!(p.cached.fill(&xs), xs.len() <= limit, "LIST-ASSIGN {at}");
                if xs.len() <= limit { p.plain = xs; }
            }
            "pop" => {
                let n = r.below(p.plain.len() + 2);
                let fits = n <= p.plain.len();
                assert_eq!(p.cached.pop(n), fits, "LIST-POP {at}");
                if fits { p.plain.drain(..n); }
            }
            "push" => {
                let x = T::random(&mut r);
                let fits = p.plain.len() < limit;
                assert_eq!(p.cached.add(x.clone()), fits, "LIST-FULL {at}");
                if fits { p.plain.push(x); }
            }
            "root" => { p.cached.root(); }
            "fork" if count < 4 => {
                let copy = Pair { cached: p.cached.fork(), plain: p.plain.clone() };
                live.push(copy);
            }
            "drop" if count > 1 => { live.swap_remove(k); }
            "recode" => {
                let wire = p.cached.encode().unwrap();
                p.cached = L::decode(&wire, limit).unwrap_or_else(|| panic!("LIST-DECODE {at}"));
            }
            _ => {}
        }
        // Every copy, so that a write that reached another one shows.
        for p in &live { check_list(p, limit, &at); }
    }
}

/// Sizes on both sides of a leaf (`leaf` items) and of a power of two, under limits that are and aren't one.
fn list_runs<T: Sample>(leaf: usize) {
    runs::<T, List<T>>(leaf);
    // A progressive list's subtrees end at 1, 5, 21 and 85 chunks.
    let chunk = 32 / T::width().min(32);
    for (n, end) in [1, 5, 21, 85].into_iter().enumerate() {
        for run in 0..6 {
            let seed = (6 * n + run + 1) as u64 * 0x9e37_79b9;
            list_run::<T, ProgressiveList<T>>(seed, 1 << 40, (end * chunk).saturating_sub(run % 3), 16);
        }
    }
    runs::<T, ProgressiveList<T>>(leaf);
}

fn runs<T: Sample, L: Cached<T>>(leaf: usize) {
    let mut seed = 1;
    for limit in [1, leaf, leaf + 1, 5 * leaf, 8 * leaf, 1 << 40] {
        for start in [0, 1, leaf - 2, 2 * leaf - 2, 3 * leaf + 1, 4 * leaf - 2] {
            for _ in 0..3 {
                list_run::<T, L>(seed * 0x9e37_79b9, limit, start, 16);
                seed += 1;
            }
        }
    }
}

#[test]
fn list_of_u64_matches_a_vec() { list_runs::<u64>(128); }

#[test]
fn list_of_bool_matches_a_vec() { list_runs::<bool>(1024); }

#[test]
fn list_of_u8_matches_a_vec() { list_runs::<u8>(1024); }

#[test]
fn list_of_roots_matches_a_vec() { list_runs::<[u8; 32]>(16); }

#[test]
fn list_of_validators_matches_a_vec() { list_runs::<Validator>(16); }

/// Sizes on both sides of a page, `page` items under 128 chunks.
fn page_runs<T: Sample>(page: usize) {
    let mut seed = 1;
    for limit in [page, 3 * page + 1, 1 << 40] {
        for start in [page / 2, page - 1, page, 2 * page - 1, 2 * page + 1] {
            for _ in 0..4 {
                list_run::<T, List<T>>(seed * 0x9e37_79b9, limit, start, 12);
                // Its subtree of 256 chunks is the first with two pages.
                list_run::<T, ProgressiveList<T>>(seed * 0x9e37_79b9, limit, start, 12);
                seed += 1;
            }
        }
    }
}

#[test]
fn pages_of_u64_match_a_vec() { page_runs::<u64>(512); }

#[test]
fn pages_of_u8_match_a_vec() { page_runs::<u8>(4096); }

fn check_vector<T: Sample>(p: &Pair<Vector<T>, T>, at: &str) {
    let schema = Schema::Vector(Box::new(T::schema()), p.plain.len());
    let value = sequence(&p.plain);
    assert_eq!(p.cached.len(), p.plain.len(), "VECTOR-LEN {at}");
    assert!((0..=p.plain.len()).all(|i| p.cached.get(i) == p.plain.get(i)), "VECTOR-ITEMS {at}");
    assert_eq!(by_runs!(Vector<T>)(&p.cached), p.plain, "VECTOR-WALK {at}");
    assert_eq!(p.cached.ssz_encode(), schema.encode(&value), "VECTOR-WIRE {at}");
    let root = schema.hash_tree_root(&value);
    assert_eq!(Ok(p.cached.clone().hash_tree_root()), root, "VECTOR-ROOT {at}");
    assert_eq!(Ok(p.cached.root()), root, "VECTOR-LOOK {at}");
}

fn vector_runs<T: Sample>(leaf: usize) {
    for (n, count) in [1, 3, leaf, leaf + 1, 3 * leaf + 1, 4 * leaf].into_iter().enumerate() {
        for run in 0..4 {
            let seed = (n * 4 + run + 1) as u64 * 0x9e37_79b9;
            let mut r = Rng(seed);
            let ops = pick_ops(&mut r);
            let plain = items::<T>(&mut r, count);
            let mut p = Pair { cached: Vector::from_slice(&plain).unwrap_or_else(|_| panic!("empty")), plain };
            let mut other = Pair { cached: p.cached.clone(), plain: p.plain.clone() };
            for step in 0..16 {
                let op = if ops.is_empty() { "none" } else { ops[r.below(ops.len())] };
                let at = format!("seed {seed} count {count} ops {ops:?} step {step} {op}");
                match op {
                    "set" | "lend" => {
                        let i = r.below(count + 1);
                        let x = T::random(&mut r);
                        if op == "set" {
                            assert_eq!(p.cached.set(i, x.clone()).is_ok(), i < count, "VECTOR-BOUNDS {at}");
                        } else if let Some(y) = p.cached.get_mut(i) {
                            *y = x.clone();
                        }
                        if i < count { p.plain[i] = x; }
                    }
                    "assign" => {
                        let mut xs = p.cached.to_vec();
                        assert_eq!(xs, p.plain, "VECTOR-VEC {at}");
                        let i = r.below(count);
                        xs[i] = T::random(&mut r);
                        assert!(p.cached.assign(&xs).is_ok(), "VECTOR-ASSIGN {at}");
                        p.plain = xs.clone();
                        xs.push(T::random(&mut r));
                        assert!(p.cached.assign(&xs).is_err(), "VECTOR-ASSIGN {at}");
                    }
                    "root" => { p.cached.hash_tree_root(); }
                    "fork" => other = Pair { cached: p.cached.clone(), plain: p.plain.clone() },
                    "drop" => std::mem::swap(&mut p, &mut other),
                    "recode" => {
                        let wire = p.cached.ssz_encode().unwrap();
                        p.cached = Vector::ssz_decode(&wire, count).unwrap_or_else(|e| panic!("VECTOR-DECODE {at}: {e:?}"));
                    }
                    _ => {}
                }
                check_vector(&p, &at);
                check_vector(&other, &at);
            }
        }
    }
}

#[test]
fn vectors_match_a_vec() {
    vector_runs::<u64>(128);
    vector_runs::<u64>(512);
    vector_runs::<[u8; 32]>(16);
    vector_runs::<Validator>(16);
}

/// What decoding refuses, it refuses for the reasons that the generic codec does.
#[test]
fn cached_decoding_refuses_what_the_codec_does() {
    for n in 0..70 {
        let bytes: Vec<u8> = (0..n).map(|i| (i % 3) as u8).collect();
        let list = |s: Schema, limit| Schema::List(Box::new(s), limit).decode(&bytes).is_ok();
        let vector = |s: Schema, count| Schema::Vector(Box::new(s), count).decode(&bytes).is_ok();
        assert_eq!(List::<bool>::ssz_decode(&bytes, 40).is_ok(), list(Schema::Bool, 40), "bool {n}");
        assert_eq!(List::<u64>::ssz_decode(&bytes, 7).is_ok(), list(Schema::Uint64, 7), "u64 {n}");
        assert_eq!(List::<[u8; 32]>::ssz_decode(&bytes, 1).is_ok(), list(Schema::ByteVector(32), 1), "root {n}");
        let progressive = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), 7)), vec![]);
        assert_eq!(ProgressiveList::<u64>::ssz_decode(&bytes, 7).is_ok(), progressive.decode(&bytes).is_ok(), "progressive {n}");
        assert_eq!(Vector::<u64>::ssz_decode(&bytes, 5).is_ok(), vector(Schema::Uint64, 5), "u64 vector {n}");
        assert_eq!(Vector::<u64>::ssz_decode(&bytes, 0).is_ok(), vector(Schema::Uint64, 0), "no items {n}");
    }
}

/// A fork's state beside the plain struct: the same random edits to both, and to clones of both. `extra` makes an edit
/// that only the fork has.
macro_rules! states {
    ($fork:ident, $schema:path, $extra:expr) => {
mod $fork {
    use super::*;
    use cached::$fork::BeaconState as Cached;
    use structs::$fork::{BeaconState as Plain, Eth1Data, SyncCommittee, Validator};

    const OPS: [&str; 11] = ["slot", "balance", "validator", "roots", "flags", "votes", "committee", "extra", "root", "fork", "recode"];

    fn validator(r: &mut Rng) -> Validator {
        Validator {
            pubkey: std::array::from_fn(|_| r.next() as u8),
            withdrawal_credentials: [r.below(2) as u8; 32],
            effective_balance: 32_000_000_000,
            slashed: false,
            activation_eligibility_epoch: 0,
            activation_epoch: r.next(),
            exit_epoch: u64::MAX,
            withdrawable_epoch: u64::MAX,
        }
    }

    fn check(c: &Cached, p: &Plain, at: &str) {
        let wire = p.ssz_encode(true);
        assert_eq!(c.ssz_encode(true), wire, "STATE-WIRE {at}");
        let mut out = vec![7];
        assert_eq!(c.ssz_append(true, &mut out), Ok(()), "STATE-WIRE {at}");
        assert!(out[0] == 7 && out[1..] == wire.as_ref().unwrap()[..], "STATE-WIRE {at}");
        let root = p.hash_tree_root(true);
        assert_eq!(c.root(true), root, "STATE-LOOK {at}");
        assert_eq!(c.clone().hash_tree_root(true), root, "STATE-ROOT {at}");
    }

    fn run(seed: u64, steps: usize) {
        let mut r = Rng(seed);
        let ops: Vec<&str> = OPS.iter().copied().filter(|_| r.below(2) == 0).collect();
        let schema = $schema(true);
        let empty = schema.encode(&schema.default_value().unwrap()).unwrap();
        let mut live = vec![(Cached::ssz_decode(&empty, true).unwrap_or_else(|e| panic!("{e:?}")), Plain::ssz_decode(&empty, true).unwrap())];
        for step in 0..steps {
            let k = r.below(live.len());
            let op = if ops.is_empty() { "none" } else { ops[r.below(ops.len())] };
            let at = format!("seed {seed} ops {ops:?} step {step} {op} on {k}");
            let count = live.len();
            let (c, p) = &mut live[k];
            match op {
                "slot" => { let x = r.next(); c.slot = x; p.slot = x; }
                "balance" if !p.balances.is_empty() => {
                    let (i, x) = (r.below(p.balances.len()), r.next());
                    c.balances.set(i, x).unwrap();
                    p.balances[i] = x;
                }
                "validator" => for _ in 0..1 + r.below(40) {
                    let v = validator(&mut r);
                    c.validators.push(v).unwrap();
                    p.validators.push(v);
                    c.balances.push(7).unwrap();
                    p.balances.push(7);
                    c.current_epoch_participation.push(3).unwrap();
                    p.current_epoch_participation.push(3);
                },
                "roots" => {
                    let (i, x) = (r.below(64), <[u8; 32] as Sample>::random(&mut r));
                    *c.block_roots.get_mut(i).unwrap() = x;
                    p.block_roots[i] = x;
                    c.randao_mixes.set(i, x).unwrap();
                    p.randao_mixes[i] = x;
                }
                "flags" => {
                    // An epoch's turn: the current flags become the previous ones.
                    c.previous_epoch_participation = c.current_epoch_participation.clone();
                    p.previous_epoch_participation = p.current_epoch_participation.clone();
                    let zeros = vec![0; p.current_epoch_participation.len()];
                    c.current_epoch_participation.assign(&zeros).unwrap();
                    p.current_epoch_participation = zeros;
                }
                "votes" => {
                    let x = Eth1Data { deposit_root: [r.next() as u8; 32], deposit_count: r.next(), block_hash: [1; 32] };
                    if p.eth1_data_votes.len() < 32 { c.eth1_data_votes.push(x).unwrap(); p.eth1_data_votes.push(x); }
                    c.eth1_data = x;
                    p.eth1_data = x;
                }
                "committee" => {
                    let x = SyncCommittee { pubkeys: vec![[r.next() as u8; 48]; 32], aggregate_pubkey: [r.next() as u8; 48] };
                    c.current_sync_committee = c.next_sync_committee.clone();
                    p.current_sync_committee = p.next_sync_committee.clone();
                    c.next_sync_committee.set(x.clone());
                    p.next_sync_committee = x;
                }
                "extra" => {
                    let extra: fn(&mut Cached, &mut Plain, &mut Rng) = $extra;
                    extra(c, p, &mut r);
                }
                "root" => { assert_eq!(c.hash_tree_root(true), p.hash_tree_root(true), "STATE-ROOT {at}"); }
                "fork" => {
                    let copy = (c.clone(), p.clone());
                    if count < 3 { live.push(copy); } else { live[(k + 1) % count] = copy; }
                }
                "recode" => {
                    let wire = c.ssz_encode(true).unwrap();
                    *c = Cached::ssz_decode(&wire, true).unwrap_or_else(|e| panic!("STATE-DECODE {at}: {e:?}"));
                    assert!(Cached::ssz_decode(&wire[1..], true).is_err(), "STATE-REFUSE {at}");
                }
                _ => {}
            }
            for (c, p) in &live { check(c, p, &at); }
        }
    }

    #[test]
    fn state_matches_the_plain_struct() {
        for seed in 1..40 { run(seed * 0x9e37_79b9, 24); }
    }

    /// A state that breaks a limit has no encoding and no root, as the plain one.
    #[test]
    fn state_refuses_what_the_plain_struct_does() {
        let schema = $schema(true);
        let empty = schema.encode(&schema.default_value().unwrap()).unwrap();
        let mut c = Cached::ssz_decode(&empty, true).unwrap_or_else(|e| panic!("{e:?}"));
        c.slashings = Vector::from_slice(&[0u64; 63]).unwrap_or_else(|_| panic!("empty"));
        assert_eq!(c.hash_tree_root(true), Err(Error::Length));
        assert_eq!(c.ssz_encode(true), Err(Error::Length));
        assert!(Cached::ssz_decode(&empty, false).is_err());
    }
}
    };
}

states!(deneb, crate::deneb::state, |c, p, r| {
    let x = structs::deneb::HistoricalSummary { block_summary_root: [r.next() as u8; 32], state_summary_root: [2; 32] };
    c.historical_summaries.push(x).unwrap();
    p.historical_summaries.push(x);
});

states!(electra, forks::electra_beacon_state, |c, p, r| {
    let x = structs::electra::PendingDeposit { pubkey: [3; 48], withdrawal_credentials: [4; 32], amount: r.next(), signature: [5; 96], slot: r.next() };
    c.pending_deposits.push(x).unwrap();
    p.pending_deposits.push(x);
});

states!(fulu, forks::fulu_beacon_state, |c, p, r| {
    let (i, x) = (r.below(16), r.next());
    c.proposer_lookahead.set(i, x).unwrap();
    p.proposer_lookahead[i] = x;
});

states!(gloas, forks::gloas_beacon_state, |c, p, r| {
    let mut window = c.ptc_window.get().clone();
    let k = window.len() - 1;
    window.swap(0, k);
    c.ptc_window.set(window.clone());
    p.ptc_window = window;
    let x = structs::gloas::PendingConsolidation { source_index: r.next(), target_index: 1 };
    c.pending_consolidations.push(x).unwrap();
    p.pending_consolidations.push(x);
    let y = structs::gloas::BuilderPendingPayment::ssz_decode(&[r.next() as u8; 52]).unwrap();
    *c.builder_pending_payments.get_mut(3).unwrap() = y;
    p.builder_pending_payments[3] = y;
});
