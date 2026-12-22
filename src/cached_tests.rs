//! Random runs of the cached lists against a plain `Vec` and the generic codec. Each run leaves out about half of the
//! operations, and a failure names the seed, the operations in play and the invariant that broke.

use super::*;
use cached::{Item, List, Vector};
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

const OPS: [&str; 6] = ["set", "push", "root", "fork", "drop", "recode"];

/// The operations of a run, each with even odds.
fn pick_ops(r: &mut Rng) -> Vec<&'static str> {
    OPS.iter().copied().filter(|_| r.below(2) == 0).collect()
}

fn check_list<T: Sample>(p: &Pair<List<T>, T>, limit: usize, at: &str) {
    let schema = Schema::List(Box::new(T::schema()), limit);
    let value = sequence(&p.plain);
    assert_eq!((p.cached.len(), p.cached.limit()), (p.plain.len(), limit), "LIST-LEN {at}");
    assert!((0..=p.plain.len()).all(|i| p.cached.get(i) == p.plain.get(i)), "LIST-ITEMS {at}");
    assert_eq!(p.cached.ssz_encode(), schema.encode(&value), "LIST-WIRE {at}");
    // A clone's root, so that the list itself stays as stale as it was.
    assert_eq!(Ok(p.cached.clone().hash_tree_root()), schema.hash_tree_root(&value), "LIST-ROOT {at}");
}

fn list_run<T: Sample>(seed: u64, limit: usize, start: usize, steps: usize) {
    let mut r = Rng(seed);
    let ops = pick_ops(&mut r);
    let plain = items::<T>(&mut r, start.min(limit));
    let cached = List::from_slice(&plain, limit).unwrap_or_else(|_| panic!("too long"));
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
                let x = T::random(&mut r);
                match (p.cached.get_mut(i), p.plain.get_mut(i)) {
                    (Some(a), Some(b)) => {
                        assert_eq!(a, b, "LIST-LENT {at}");
                        *a = x.clone();
                        *b = x;
                    }
                    (None, None) => {}
                    _ => panic!("LIST-BOUNDS {at}"),
                }
            }
            "push" => {
                let x = T::random(&mut r);
                let fits = p.plain.len() < limit;
                assert_eq!(p.cached.push(x.clone()).is_ok(), fits, "LIST-FULL {at}");
                if fits { p.plain.push(x); }
            }
            "root" => { p.cached.hash_tree_root(); }
            "fork" if count < 4 => {
                let copy = Pair { cached: p.cached.clone(), plain: p.plain.clone() };
                live.push(copy);
            }
            "drop" if count > 1 => { live.swap_remove(k); }
            "recode" => {
                let wire = p.cached.ssz_encode().unwrap();
                p.cached = List::ssz_decode(&wire, limit).unwrap_or_else(|e| panic!("LIST-DECODE {at}: {e:?}"));
            }
            _ => {}
        }
        // Every copy, so that a write that reached another one shows.
        for p in &live { check_list(p, limit, &at); }
    }
}

/// Sizes on both sides of a leaf (`leaf` items) and of a power of two, under limits that are and aren't one.
fn list_runs<T: Sample>(leaf: usize) {
    let mut seed = 1;
    for limit in [1, leaf, leaf + 1, 5 * leaf, 8 * leaf, 1 << 40] {
        for start in [0, 1, leaf - 2, 2 * leaf - 2, 3 * leaf + 1, 4 * leaf - 2] {
            for _ in 0..3 {
                list_run::<T>(seed * 0x9e37_79b9, limit, start, 16);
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

fn check_vector<T: Sample>(p: &Pair<Vector<T>, T>, at: &str) {
    let schema = Schema::Vector(Box::new(T::schema()), p.plain.len());
    let value = sequence(&p.plain);
    assert_eq!(p.cached.len(), p.plain.len(), "VECTOR-LEN {at}");
    assert!((0..=p.plain.len()).all(|i| p.cached.get(i) == p.plain.get(i)), "VECTOR-ITEMS {at}");
    assert_eq!(p.cached.ssz_encode(), schema.encode(&value), "VECTOR-WIRE {at}");
    assert_eq!(Ok(p.cached.clone().hash_tree_root()), schema.hash_tree_root(&value), "VECTOR-ROOT {at}");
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
                    "set" => {
                        let i = r.below(count);
                        let x = T::random(&mut r);
                        *p.cached.get_mut(i).unwrap() = x.clone();
                        p.plain[i] = x;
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
        assert_eq!(Vector::<u64>::ssz_decode(&bytes, 5).is_ok(), vector(Schema::Uint64, 5), "u64 vector {n}");
        assert_eq!(Vector::<u64>::ssz_decode(&bytes, 0).is_ok(), vector(Schema::Uint64, 0), "no items {n}");
    }
}
