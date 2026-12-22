//! Every container that rattle-ssz has as a proved struct, against a derived twin of the same schema: the same bytes are
//! accepted, and give the same encoding and root. The inputs are random values, the same with their bytes changed, and
//! the consensus specs' vectors if SSZ_VECTORS names their `tests` directory. SSZ_RUNS sets how many values each type gets.

#![recursion_limit = "256"]

use alloy_primitives::U256;
extern crate rattle_ssz_client as ssz;
extern crate rattle_ssz_client as tree_hash;
use ssz_derive::{Decode, Encode, TreeHash};
use ssz::{DecodeError, Hasher, Node, TreeHashType};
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
impl Make for ssz::ProgressiveBitList {
    fn make(r: &mut Rng) -> Self {
        let n = r.below(1500);
        let mut x = Self::with_capacity(n);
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
            5 if ops & 32 != 0 => b.extend((0..1 + r.below(40)).map(|_| 0u8)),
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

/// How many inputs both accepted, and how many both refused.
fn check<T: Make + PartialEq + std::fmt::Debug + ssz::Encode + ssz::Decode + tree_hash::TreeHash>(name: &str, proved: Proved, runs: usize) -> [usize; 2] {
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
        counts[got.is_none() as usize] += 1;
    };
    let seed = name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    for run in 0..runs {
        let mut r = Rng(seed.wrapping_add(run as u64 * 0x9e37_79b9_7f4a_7c15) | 1);
        let value = T::make(&mut r);
        let bytes = value.as_ssz_bytes();
        assert_eq!(T::from_ssz_bytes(&bytes).as_ref(), Ok(&value), "TWIN-ROUNDTRIP {name}: run {run}");
        assert!(proved(&bytes).is_some(), "TWIN-ENCODE {name}: run {run}: the proved struct refuses the derived encoding");
        same(&bytes, &format_args!("run {run}"));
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
