//! Every container that rattle-ssz has as a proved struct, against a derived twin of the same schema: the same bytes are
//! accepted, and give the same encoding and root, also with the proved struct as a field of a derived type. The inputs are random values, the same with their bytes changed, and
//! the consensus specs' vectors if SSZ_VECTORS names their `tests` directory. SSZ_RUNS sets how many values each type gets.

#![recursion_limit = "256"]

use alloy_primitives::U256;
extern crate rattle_ssz_client as ssz;
extern crate rattle_ssz_client as tree_hash;
use ssz_derive::{Decode, Encode, TreeHash};
use ssz::cached::Held;
use ssz::{Decode as _, DecodeError, Encode as _, Hasher, Node, TreeHashType};
use tree_hash::TreeHash as _;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[path = "support/twins.rs"]
mod twins;

/// What a proved struct makes of bytes: nothing, or their encoding and root.
type Proved = fn(&[u8]) -> Option<(Vec<u8>, [u8; 32])>;
type Case = (&'static str, fn(&str, Proved, usize) -> [usize; 2], Proved);

pub struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn below(&mut self, n: usize) -> usize { (self.next() >> 20) as usize % n.max(1) }
}

/// A random value.
pub trait Make { fn make(r: &mut Rng) -> Self; }
impl Make for u8 { fn make(r: &mut Rng) -> Self { r.next() as u8 } }
impl Make for u64 { fn make(r: &mut Rng) -> Self { if r.below(4) == 0 { 0 } else { r.next() } } }
impl Make for bool { fn make(r: &mut Rng) -> Self { r.below(2) == 1 } }
impl Make for U256 { fn make(r: &mut Rng) -> Self { U256::from_le_bytes::<32>(Make::make(r)) } }
impl<const N: usize> Make for [u8; N] { fn make(r: &mut Rng) -> Self { if r.below(8) == 0 { [0; N] } else { std::array::from_fn(|_| r.next() as u8) } } }
impl<N: typenum::Unsigned + Clone> Make for ssz::BitVector<N> {
    fn make(r: &mut Rng) -> Self { let mut x = Self::new(); for i in 0..N::to_usize() { x.set(i, r.below(2) == 1).unwrap(); } x }
}
impl<N: typenum::Unsigned + Clone> Make for ssz::BitList<N> {
    fn make(r: &mut Rng) -> Self {
        let n = r.below(N::to_usize().min(600) + 1);
        let mut x = Self::with_capacity(n).unwrap();
        for i in 0..n { x.set(i, r.below(2) == 1).unwrap(); }
        x
    }
}
impl<N: typenum::Unsigned + Clone> Make for ssz::LimitedProgressiveBitList<N> {
    fn make(r: &mut Rng) -> Self {
        let n = r.below(N::to_usize().min(1500) + 1);
        let mut x = Self::with_capacity(n).unwrap();
        for i in 0..n { x.set(i, r.below(2) == 1).unwrap(); }
        x
    }
}

/// How many items to give a list: few for large ones, and sometimes as many as fit.
fn count(r: &mut Rng, item: usize, limit: usize) -> usize {
    let most = limit.min(2000 / item.max(1) + 2);
    match r.below(4) { 0 => 0, 1 => most, _ => r.below(most + 1) }
}

/// A client's own collections, with the traits written by hand.
macro_rules! collection {
    ($name:ident, $fixed:expr, |$n:ident| $fits:expr, |$make:ident| $len:expr, |$items:ident, $h:ident| $node:expr) => {
        #[derive(Debug, Clone, PartialEq)]
        pub struct $name<T, const N: usize>(pub Vec<T>);

        impl<T: Make + ssz::Encode, const N: usize> Make for $name<T, N> {
            fn make($make: &mut Rng) -> Self { let n = $len; $name((0..n).map(|_| T::make($make)).collect()) }
        }
        impl<T: ssz::Encode, const N: usize> ssz::Encode for $name<T, N> {
            fn is_ssz_fixed_len() -> bool { $fixed && T::is_ssz_fixed_len() }
            fn ssz_fixed_len() -> usize { if <Self as ssz::Encode>::is_ssz_fixed_len() { N * T::ssz_fixed_len() } else { 4 } }
            fn ssz_bytes_len(&self) -> usize { self.0.ssz_bytes_len() }
            fn ssz_append(&self, buf: &mut Vec<u8>) { self.0.ssz_append(buf) }
        }
        impl<T: ssz::Decode, const N: usize> ssz::Decode for $name<T, N> {
            fn is_ssz_fixed_len() -> bool { $fixed && T::is_ssz_fixed_len() }
            fn ssz_fixed_len() -> usize { if <Self as ssz::Decode>::is_ssz_fixed_len() { N * T::ssz_fixed_len() } else { 4 } }
            fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
                let items = Vec::from_ssz_bytes(bytes)?;
                let $n = items.len();
                if $fits { Ok($name(items)) } else { Err(DecodeError::BytesInvalid(format!("{} items", items.len()))) }
            }
        }
        impl<T: tree_hash::TreeHash, const N: usize> tree_hash::TreeHash for $name<T, N> {
            fn tree_hash_type() -> TreeHashType { TreeHashType::List }
            fn tree_hash_packed_encoding(&self) -> tree_hash::PackedEncoding { unreachable!() }
            fn tree_hash_packing_factor() -> usize { unreachable!() }
            fn tree_hash_root(&self) -> tree_hash::Hash256 { tree_hash::hash_root(0, |h| self.tree_hash_node(h)) }
            fn tree_hash_node(&self, $h: &mut Hasher) -> Node { let $items = &self.0; $node }
        }
    };
}
collection!(List, false, |n| n <= N, |r| count(r, std::mem::size_of::<T>(), N), |items, h| tree_hash::list_node(items, N, h));
collection!(Vector, true, |n| n == N, |_r| N, |items, h| tree_hash::vector_node(items, N, h));
collection!(Progressive, false, |n| n <= N, |r| count(r, std::mem::size_of::<T>(), N), |items, h| tree_hash::progressive_list_node(items, h));

/// What the twin makes of the same bytes.
fn derived<T: ssz::Encode + ssz::Decode + tree_hash::TreeHash>(bytes: &[u8]) -> Option<(Vec<u8>, [u8; 32])> {
    let x = T::from_ssz_bytes(bytes).ok()?;
    let out = x.as_ssz_bytes();
    assert_eq!(x.ssz_bytes_len(), out.len(), "ssz_bytes_len");
    Some((out, x.tree_hash_root().0))
}

/// A client's type around one of ours or its twin.
#[derive(Encode, Decode, TreeHash)]
struct Around<T: ssz::Encode + ssz::Decode + tree_hash::TreeHash> { a: u16, inner: T, b: List<u8, 9> }

/// Our struct as a field, through the traits, does what the twin does.
fn as_a_field<T: ssz::Encode + ssz::Decode + tree_hash::TreeHash, P: ssz::Encode + ssz::Decode + tree_hash::TreeHash>(bytes: &[u8]) {
    assert_eq!((<T as ssz::Encode>::is_ssz_fixed_len(), <T as ssz::Encode>::ssz_fixed_len()), (<P as ssz::Encode>::is_ssz_fixed_len(), <P as ssz::Encode>::ssz_fixed_len()));
    assert_eq!((<T as ssz::Decode>::is_ssz_fixed_len(), <T as ssz::Decode>::ssz_fixed_len()), (<P as ssz::Decode>::is_ssz_fixed_len(), <P as ssz::Decode>::ssz_fixed_len()));
    let (twin, ours) = match (T::from_ssz_bytes(bytes), P::from_ssz_bytes(bytes)) {
        (Ok(t), Ok(p)) => (t, p),
        (t, p) => return assert!(t.is_err() && p.is_err()),
    };
    assert_eq!(twin.ssz_bytes_len(), ours.ssz_bytes_len());
    assert_eq!(twin.tree_hash_root(), ours.tree_hash_root());
    let (twin, ours) = (Around { a: 7, inner: twin, b: List(vec![1, 2]) }, Around { a: 7, inner: ours, b: List(vec![1, 2]) });
    let out = twin.as_ssz_bytes();
    assert!(out == ours.as_ssz_bytes());
    assert_eq!(twin.tree_hash_root(), ours.tree_hash_root());
    assert!(Around::<P>::from_ssz_bytes(&out).unwrap().as_ssz_bytes() == out);
}

/// One changed copy of `bytes`, by the operations that this run has.
fn change(r: &mut Rng, bytes: &[u8], ops: u64) -> Vec<u8> {
    let mut b = bytes.to_vec();
    for _ in 0..1 + r.below(3) {
        let at = r.below(b.len());
        // The fixed part holds the offsets, so change that often.
        let at = if r.below(2) == 0 { at.min(r.below(600)) } else { at };
        match r.below(7) {
            0 if ops & 1 != 0 && !b.is_empty() => b[at] ^= 1 << r.below(8),
            1 if ops & 2 != 0 && !b.is_empty() => b[at] = r.next() as u8,
            2 if ops & 4 != 0 => b.insert(at, r.next() as u8),
            3 if ops & 8 != 0 && !b.is_empty() => { b.remove(at); }
            4 if ops & 16 != 0 => b.truncate(at),
            // A few zeros, or enough ones to take the last list past its limit.
            5 if ops & 32 != 0 => { let (n, x) = if r.below(2) == 0 { (1 + r.below(40), 0) } else { let most = 1 << (6 + r.below(12)); (r.below(most), 1) }; b.resize(b.len() + n, x) }
            // A word that looks like an offset, moved a little.
            6 if ops & 64 != 0 && b.len() >= 4 => {
                let at = at.min(b.len() - 4);
                let word = u32::from_le_bytes(b[at..at + 4].try_into().unwrap());
                let moved = [word.wrapping_add(1), word.wrapping_sub(1), word.wrapping_add(4), word.wrapping_sub(4), b.len() as u32, 0][r.below(6)];
                b[at..at + 4].copy_from_slice(&moved.to_le_bytes());
            }
            _ => {}
        }
    }
    b
}

/// A cached list of a derived type has the bytes and root of a plain list, after each of a few edits.
fn in_a_cached_list<T: Make + Clone + PartialEq + ssz::Encode + ssz::Decode + tree_hash::TreeHash>(r: &mut Rng) {
    const N: usize = 1 << 30;
    let n = [0, 1, 2, 3, 15, 16, 17, 40, 100][r.below(9)];
    let mut plain = List::<T, N>((0..n).map(|_| T::make(r)).collect());
    let mut cached = ssz::cached::List::<Held<T>, N>::from_ssz_bytes(&plain.as_ssz_bytes()).unwrap();
    // Each run has each operation with even odds.
    let ops = r.next() >> 9;
    for _ in 0..6 {
        match r.below(4) {
            0 if ops & 1 != 0 => { let x = T::make(r); plain.0.push(x.clone()); cached.push(Held(x)).unwrap(); }
            1 if ops & 2 != 0 && !plain.0.is_empty() => { let (i, x) = (r.below(plain.0.len()), T::make(r)); plain.0[i] = x.clone(); cached.set(i, Held(x)).unwrap(); }
            2 if ops & 4 != 0 => { cached.hash_tree_root(); }
            _ => {}
        }
        assert!(cached.as_ssz_bytes() == plain.as_ssz_bytes(), "operations {ops:03b}");
        assert_eq!(cached.tree_hash_root(), plain.tree_hash_root(), "operations {ops:03b}");
    }
}

/// How many inputs both accepted, and how many both refused.
fn check<T: Make + Clone + PartialEq + std::fmt::Debug + ssz::Encode + ssz::Decode + tree_hash::TreeHash, P: ssz::Encode + ssz::Decode + tree_hash::TreeHash>(name: &str, proved: Proved, runs: usize) -> [usize; 2] {
    let mut counts = [0, 0];
    let mut same = |bytes: &[u8], what: &dyn std::fmt::Display| {
        let got = catch_unwind(AssertUnwindSafe(|| derived::<T>(bytes)));
        let got = got.unwrap_or_else(|_| panic!("TWIN-PANIC {name}: {what}"));
        let want = proved(bytes);
        assert_eq!(got.is_some(), want.is_some(), "TWIN-VERDICT {name}: {what}: derived {:?}", T::from_ssz_bytes(bytes).err());
        if let (Some(g), Some(w)) = (&got, &want) {
            assert!(g.0 == w.0 && g.0 == bytes, "TWIN-BYTES {name}: {what}");
            assert_eq!(g.1, w.1, "TWIN-ROOT {name}: {what}");
        }
        catch_unwind(|| as_a_field::<T, P>(bytes)).unwrap_or_else(|_| panic!("TWIN-FIELD {name}: {what}"));
        counts[got.is_none() as usize] += 1;
    };
    let seed = name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    for run in 0..runs {
        let mut r = Rng(seed.wrapping_add((run as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)) | 1);
        let value = T::make(&mut r);
        let bytes = value.as_ssz_bytes();
        assert_eq!(T::from_ssz_bytes(&bytes).as_ref(), Ok(&value), "TWIN-ROUNDTRIP {name}: run {run}");
        assert!(proved(&bytes).is_some(), "TWIN-ENCODE {name}: run {run}: the proved struct refuses the derived encoding");
        same(&bytes, &format_args!("run {run}"));
        if <T as ssz::Encode>::is_ssz_fixed_len() && bytes.len() < 1000 {
            catch_unwind(AssertUnwindSafe(|| in_a_cached_list::<T>(&mut r))).unwrap_or_else(|_| panic!("TWIN-CACHED {name}: run {run}"));
        }
        // Each run has each operation with even odds.
        let ops = r.next() >> 7 & 127;
        for i in 0..if bytes.len() > 100_000 { 4 } else { 30 } { same(&change(&mut r, &bytes, ops), &format_args!("run {run}, change {i} with operations {ops:07b}")); }
    }
    if let Ok(vectors) = std::env::var("SSZ_VECTORS") {
        let (fork, kind) = name.rsplit_once('/').unwrap();
        let mut r = Rng(seed | 1);
        for path in serialized(std::path::Path::new(&format!("{vectors}/{fork}/ssz_static/{kind}"))) {
            let bytes = snap::raw::Decoder::new().decompress_vec(&std::fs::read(&path).unwrap()).unwrap();
            same(&bytes, &path.display());
            let ops = r.next() >> 7 & 127;
            for i in 0..if bytes.len() > 100_000 { 2 } else { 8 } { same(&change(&mut r, &bytes, ops), &format_args!("{}, change {i} with operations {ops:07b}", path.display())); }
        }
    }
    counts
}

fn serialized(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else { return vec![] };
    let mut out: Vec<_> = entries.flat_map(|e| {
        let p = e.unwrap().path();
        if p.is_dir() { serialized(&p) } else if p.ends_with("serialized.ssz_snappy") { vec![p] } else { vec![] }
    }).collect();
    out.sort();
    out
}

#[test]
fn derived_twins_agree_with_the_proved_structs() {
    let runs = std::env::var("SSZ_RUNS").map_or(12usize, |s| s.parse().unwrap());
    let only = std::env::var("SSZ_ONLY").unwrap_or_default();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let totals = std::sync::Mutex::new([0, 0]);
    let failed = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
            // A block's arrays are large, and are built on the stack.
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, || loop {
                let Some((name, check, proved)) = twins::CASES.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) else { return };
                if !name.contains(&only) { continue; }
                let state = name.ends_with("BeaconState");
                match catch_unwind(|| check(name, *proved, if state { runs.div_ceil(6) } else { runs })) {
                    Ok(n) => { let mut t = totals.lock().unwrap(); t[0] += n[0]; t[1] += n[1]; }
                    Err(_) => failed.lock().unwrap().push(*name),
                }
            }).unwrap();
        }
    });
    let failed = failed.into_inner().unwrap();
    assert!(failed.is_empty(), "{} containers differ: {failed:?}", failed.len());
    let [accepted, refused] = totals.into_inner().unwrap();
    println!("{} containers: {accepted} inputs accepted by both, {refused} refused by both", twins::CASES.len());
    assert!(!only.is_empty() || refused > accepted / 10, "too few inputs were refused to say much");
}

/// The same fields in rattle-ssz's cached lists and in plain ones.
#[derive(Clone, Encode, Decode, TreeHash)]
struct Cached {
    numbers: ssz::cached::List<u64, 5000>,
    roots: ssz::cached::Vector<[u8; 32], 5>,
    bytes: ssz::cached::ProgressiveList<u8, 3000>,
    validators: ssz::cached::List<rattle_ssz::structs::deneb::Validator, 1099511627776>,
}
#[derive(Debug, Clone, PartialEq, Encode, Decode, TreeHash)]
struct Plain {
    numbers: List<u64, 5000>,
    roots: Vector<[u8; 32], 5>,
    bytes: Progressive<u8, 3000>,
    validators: List<twins::deneb_mainnet::Validator, 1099511627776>,
}
impl Make for Plain {
    fn make(r: &mut Rng) -> Self { Plain { numbers: Make::make(r), roots: Make::make(r), bytes: Make::make(r), validators: Make::make(r) } }
}

#[test]
fn cached_lists_are_fields() {
    for run in 0..200u64 {
        let mut r = Rng(run.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let mut plain = Plain::make(&mut r);
        let mut cached = Cached::from_ssz_bytes(&plain.as_ssz_bytes()).unwrap();
        // Each run has each operation with even odds.
        let ops = r.next() >> 55;
        for step in 0..30 {
            match r.below(10) {
                0 if ops & 1 != 0 => { let x = r.next(); if plain.numbers.0.len() < 5000 { plain.numbers.0.push(x); cached.numbers.push(x).unwrap(); } else { assert!(cached.numbers.push(x).is_err()); } }
                1 if ops & 2 != 0 => { let (i, x) = (r.below(6), Make::make(&mut r)); assert_eq!(cached.roots.set(i, x).is_ok(), i < 5); if i < 5 { plain.roots.0[i] = x; } }
                2 if ops & 4 != 0 => { plain.bytes = Make::make(&mut r); cached.bytes.assign(&plain.bytes.0).unwrap(); }
                3 if ops & 8 != 0 && !plain.validators.0.is_empty() => { let i = r.below(plain.validators.0.len()); plain.validators.0[i].f2 = 9; cached.validators.get_mut(i).unwrap().effective_balance = 9; }
                4 if ops & 16 != 0 => { cached.numbers.hash_tree_root(); cached.validators.hash_tree_root(); }
                5 if ops & 32 != 0 => { cached.bytes.hash_tree_root(); cached.roots.hash_tree_root(); }
                6 if ops & 64 != 0 => { let mut copy = cached.clone(); let _ = copy.numbers.set(0, 1); let _ = copy.bytes.push(1); }
                7 if ops & 128 != 0 => { let n = r.below(plain.numbers.0.len() + 2); let ok = n <= plain.numbers.0.len(); assert_eq!(cached.numbers.pop_front(n).is_ok(), ok); if ok { plain.numbers.0.drain(..n); } }
                8 if ops & 256 != 0 => { let n = r.below(plain.bytes.0.len() + 2); let ok = n <= plain.bytes.0.len(); assert_eq!(cached.bytes.pop_front(n).is_ok(), ok); if ok { plain.bytes.0.drain(..n); } }
                _ => {}
            }
            let out = plain.as_ssz_bytes();
            assert!(cached.as_ssz_bytes() == out && cached.ssz_bytes_len() == out.len(), "CACHED-BYTES run {run}, step {step}, operations {ops:b}");
            assert!(cached.numbers.iter().eq(&plain.numbers.0) && cached.bytes.iter().eq(&plain.bytes.0));
            assert_eq!(cached.tree_hash_root(), plain.tree_hash_root(), "CACHED-ROOT run {run}, step {step}, operations {ops:b}");
        }
    }
    let full = List::<u64, 5001>(vec![1; 5001]).as_ssz_bytes();
    assert!(ssz::cached::List::<u64, 5000>::from_ssz_bytes(&full).is_err());
    assert!(ssz::cached::Vector::<u64, 5000>::from_ssz_bytes(&full).is_err());
    assert!(ssz::cached::Vector::<u64, 5>::from_slice(&[1; 4]).is_err());
}

#[test]
fn a_value_over_its_limit_has_no_encoding() {
    let mut block = rattle_ssz::structs::deneb::IndexedAttestation::ssz_decode(&twins::deneb_mainnet::IndexedAttestation::make(&mut Rng(1)).as_ssz_bytes()).unwrap();
    block.attesting_indices = vec![0; 2049];
    assert!(catch_unwind(AssertUnwindSafe(|| ssz::Encode::as_ssz_bytes(&block))).is_err());
    assert!(catch_unwind(AssertUnwindSafe(|| tree_hash::TreeHash::tree_hash_root(&block))).is_err());
}

/// A client's own item, by name.
#[derive(Clone, PartialEq, Encode, Decode, TreeHash)]
struct Record { a: u64, b: [u8; 48], c: bool, d: u16 }
ssz::list_item!(Record);

#[test]
fn a_clients_type_is_an_item() {
    use ssz::cached::Item;
    assert_eq!(Record::parts().unwrap().len(), 4);
    let mut r = Rng(5);
    let items: Vec<Record> = (0..100).map(|_| Record { a: Make::make(&mut r), b: Make::make(&mut r), c: Make::make(&mut r), d: 7 }).collect();
    let mut list = ssz::cached::List::<Record, 128>::from_slice(&items).unwrap();
    let plain = |items: &[Record]| List::<Record, 128>(items.to_vec()).tree_hash_root();
    assert_eq!(list.hash_tree_root(), plain(&items));
    let mut changed = items.clone();
    changed[77].b[3] ^= 1;
    list.get_mut(77).unwrap().b[3] ^= 1;
    assert_eq!(list.tree_hash_root(), plain(&changed));
    assert_ne!(plain(&items), plain(&changed));
}

/// A schema that disagrees with the encoding is noticed.
#[test]
fn a_wrong_schema_panics() {
    #[derive(Clone, PartialEq, Encode, Decode)]
    struct Wrong { a: u64, b: u16 }
    impl tree_hash::TreeHash for Wrong {
        fn tree_hash_type() -> TreeHashType { TreeHashType::Container }
        fn tree_hash_packed_encoding(&self) -> tree_hash::PackedEncoding { unreachable!() }
        fn tree_hash_packing_factor() -> usize { unreachable!() }
        fn tree_hash_root(&self) -> tree_hash::Hash256 { Default::default() }
        fn tree_hash_schema() -> Option<ssz::Schema> { Some(ssz::Schema::Container(vec![ssz::Schema::Uint64, ssz::Schema::Uint64])) }
    }
    assert!(catch_unwind(|| <Held<Wrong> as ssz::cached::Item>::parts()).is_err());
}
