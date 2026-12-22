//! Random edits to a list of ours behind milhouse's interface and to milhouse's own, with Lighthouse's item types.
//!
//! Swarm testing: each run includes each operation with even odds. After every step, on every clone:
//!   LIST-LEN  both have the same length            LIST-ITEMS  `get` and `iter` give the same items
//!   LIST-WIRE both encode alike                    LIST-LOOK   the root through `&self` is milhouse's
//!   LIST-ROOT it is still so once hashes are kept  LIST-BOUNDS both refuse alike
use milhouse::upstream;
use rand::{Rng, SeedableRng, rngs::StdRng};
use ssz::{Decode, Encode};
use std::fmt::Debug;
use std::time::{Duration, Instant};
use tree_hash::TreeHash;
use typenum::{U64, U1024, U1099511627776};
use types::{Epoch, Hash256, ParticipationFlags, Validator};

const OPS: [&str; 12] =
    ["push", "lend", "cow-into", "cow-make", "cow-read", "walk", "pop", "root", "fork", "drop", "recode", "rebase"];

trait Random: Sized {
    fn random(rng: &mut StdRng) -> Self;
}
impl Random for u64 {
    fn random(rng: &mut StdRng) -> u64 {
        if rng.random() { rng.random() } else { rng.random_range(0..3) }
    }
}
impl Random for ParticipationFlags {
    fn random(rng: &mut StdRng) -> Self {
        Self::from_ssz_bytes(&[rng.random_range(0..8)]).unwrap()
    }
}
impl Random for Hash256 {
    fn random(rng: &mut StdRng) -> Self {
        Hash256::from(rng.random::<[u8; 32]>())
    }
}
impl Random for Validator {
    fn random(rng: &mut StdRng) -> Self {
        // Few distinct values, so that neighbours often share fields, as on mainnet.
        let mut epoch = || if rng.random() { Epoch::new(u64::MAX) } else { Epoch::new(rng.random_range(0..4)) };
        let [a, b, c, d] = [epoch(), epoch(), epoch(), epoch()];
        let key = [rng.random_range(0..5u8); 48];
        Validator {
            pubkey: bls::PublicKeyBytes::deserialize(&key).unwrap(),
            withdrawal_credentials: Hash256::repeat_byte(rng.random_range(0..3)),
            effective_balance: rng.random_range(0..3) * 1_000_000_000,
            slashed: rng.random_range(0..8) == 0,
            activation_eligibility_epoch: a,
            activation_epoch: b,
            exit_epoch: c,
            withdrawable_epoch: d,
        }
    }
}

/// One run on a pair of types with one interface; `$grow` is whether they push and pop.
macro_rules! run {
    ($name:literal, $ours:ty, $theirs:ty, $item:ty, $grow:tt, $rng:expr, $max:expr) => {{
        let rng: &mut StdRng = $rng;
        let on: Vec<bool> = OPS.iter().map(|_| rng.random()).collect();
        let n = if $grow { rng.random_range(0..$max) } else { $max };
        let start: Vec<$item> = (0..n).map(|_| <$item as Random>::random(rng)).collect();
        let mut pairs = vec![(<$ours>::new(start.clone()).unwrap(), <$theirs>::new(start).unwrap())];
        let mut trace: Vec<&str> = vec![];
        for _ in 0..rng.random_range(1..25) {
            let k = rng.random_range(0..OPS.len());
            if !on[k] { continue; }
            trace.push(OPS[k]);
            let p = rng.random_range(0..pairs.len());
            let count = pairs.len();
            let base = pairs[rng.random_range(0..count)].clone();
            let (a, b) = &mut pairs[p];
            // One past the end now and then.
            let at = rng.random_range(0..a.len() + 1);
            let x = <$item as Random>::random(rng);
            macro_rules! both { ($l:ident => $e:expr) => {{
                let (r, s) = ({ let $l = &mut *a; $e }, { let $l = &mut *b; $e });
                assert!(r == s, "LIST-BOUNDS {} {trace:?}", $name);
            }}}
            match OPS[k] {
                "push" => { run!(@ $grow, both!(l => l.push(x.clone()).is_ok())) }
                "pop" => { run!(@ $grow, both!(l => l.pop_front(at.min(l.len()).min(40)).is_ok())) }
                "lend" => both!(l => l.get_mut(at).map(|y| *y = x.clone()).is_some()),
                "cow-into" => both!(l => l.get_cow(at).map(|c| *c.into_mut().unwrap() = x.clone()).is_some()),
                "cow-make" => both!(l => l.get_cow(at).map(|mut c| { *c.make_mut().unwrap() = x.clone(); (*c).clone() })),
                "cow-read" => both!(l => l.get_cow(at).map(|c| (*c).clone())),
                "walk" => {
                    let every = rng.random_range(1..40);
                    let from = at.min(a.len());
                    both!(l => {
                        let mut seen = vec![];
                        let mut walk = l.iter_cow_from(from).unwrap();
                        while let Some((i, mut c)) = walk.next_cow() {
                            seen.push((i, (*c).clone()));
                            if i % every == 0 { *c.make_mut().unwrap() = x.clone(); }
                        }
                        seen
                    })
                }
                "root" => { a.apply_updates().unwrap(); b.apply_updates().unwrap(); }
                "fork" => { let c = pairs[p].clone(); pairs.push(c); }
                "drop" => if count > 1 { pairs.swap_remove(p); },
                "recode" => {
                    *a = <$ours>::from_ssz_bytes(&a.as_ssz_bytes()).unwrap();
                    *b = <$theirs>::from_ssz_bytes(&b.as_ssz_bytes()).unwrap();
                }
                _ => { a.rebase_on(&base.0).unwrap(); b.apply_updates().unwrap(); }
            }
            for (a, b) in &pairs {
                assert_eq!(a.len(), b.len(), "LIST-LEN {} {trace:?}", $name);
                if let Some(i) = (0..a.len()).find(|i| a.get(*i) != b.get(*i)) {
                    panic!("LIST-ITEMS {} {trace:?}: item {i} of {}: ours {:?}, milhouse's {:?}", $name, a.len(), a.get(i), b.get(i));
                }
                assert!(a.iter().eq(b.iter()), "LIST-ITEMS iter {} {trace:?}", $name);
                for _ in 0..4 {
                    let i = rng.random_range(0..a.len() + 2);
                    assert!(a.get(i) == b.get(i), "LIST-ITEMS {} {trace:?}", $name);
                }
                assert!(a.as_ssz_bytes() == b.as_ssz_bytes(), "LIST-WIRE {} {trace:?}", $name);
                let mut b = b.clone();
                b.apply_updates().unwrap();
                assert_eq!(a.tree_hash_root(), b.tree_hash_root(), "LIST-LOOK {} {trace:?}", $name);
                let mut a = a.clone();
                a.apply_updates().unwrap();
                assert_eq!(a.tree_hash_root(), b.tree_hash_root(), "LIST-ROOT {} {trace:?}", $name);
            }
        }
        trace.len()
    }};
    (@ true, $e:expr) => { $e };
    (@ false, $e:expr) => { () };
}

pub fn fuzz(seconds: u64, seed: u64) {
    let mut rng = StdRng::seed_from_u64(seed);
    let start = Instant::now();
    let (mut runs, mut steps) = (0, 0);
    type V = Validator;
    type P = ParticipationFlags;
    type Big = U1099511627776;
    while start.elapsed() < Duration::from_secs(seconds) {
        let r = &mut rng;
        steps += run!("List<Validator>", milhouse::List<V, Big>, upstream::List<V, Big>, V, true, r, 90);
        steps += run!("List<u64>", milhouse::List<u64, Big>, upstream::List<u64, Big>, u64, true, r, 700);
        steps += run!("List<u64, 64>, often full", milhouse::List<u64, U64>, upstream::List<u64, U64>, u64, true, r, 65);
        steps += run!("List<ParticipationFlags>", milhouse::List<P, Big>, upstream::List<P, Big>, P, true, r, 5000);
        steps += run!("Vector<Hash256>", milhouse::Vector<Hash256, U64>, upstream::Vector<Hash256, U64>, Hash256, false, r, 64);
        steps += run!("Vector<u64>", milhouse::Vector<u64, U1024>, upstream::Vector<u64, U1024>, u64, false, r, 1024);
        steps += run!("ProgressiveList<u64>", milhouse::ProgressiveList<u64>, upstream::ProgressiveList<u64>, u64, true, r, 700);
        steps += run!("ProgressiveList<Validator>", milhouse::ProgressiveList<V>, upstream::ProgressiveList<V>, V, true, r, 90);
        runs += 8;
    }
    println!("seed {seed}: {runs} runs, {steps} operations, all alike");
}

/// Nanoseconds per item, ours behind milhouse's interface and milhouse's own, on lists as long as mainnet's.
pub fn cost() {
    const N: usize = 2_425_561;
    type Big = U1099511627776;
    let validator = |i: usize| Validator {
        pubkey: bls::PublicKeyBytes::deserialize(&[(i % 251) as u8; 48]).unwrap(),
        withdrawal_credentials: Hash256::repeat_byte((i % 13) as u8),
        effective_balance: 32_000_000_000,
        slashed: false,
        activation_eligibility_epoch: Epoch::new(i as u64 / 900),
        activation_epoch: Epoch::new(i as u64 / 900),
        exit_epoch: Epoch::new(u64::MAX),
        withdrawable_epoch: Epoch::new(u64::MAX),
    };
    let median = |f: &mut dyn FnMut() -> Duration, n: usize| {
        let mut v: Vec<_> = (0..5).map(|_| f()).collect();
        v.sort();
        v[2].as_nanos() as f64 / n as f64
    };
    macro_rules! cost {
        ($name:literal, $list:ident, $item:ty, $make:expr, $change:expr) => {{
            let mut list = $list::<$item, Big>::new((0..N).map($make).collect()).unwrap();
            list.apply_updates().unwrap();
            list.tree_hash_root();
            let change: fn(&mut $item) = $change;
            let timed = |f: &mut dyn FnMut()| { let t = Instant::now(); f(); t.elapsed() };
            println!("{}", $name);
            println!("  iter, each item: {:.1} ns", median(&mut || timed(&mut || assert!(list.iter().map(|x| std::hint::black_box(x)).count() == N)), N));
            println!("  get, each of 75,000 spread: {:.1} ns", median(&mut || timed(&mut || for i in 0..75_000 { std::hint::black_box(list.get(i * 32)); }), 75_000));
            println!("  get_mut, each of 75,000 spread: {:.1} ns", median(&mut || {
                let mut l = list.clone();
                timed(&mut || for i in 0..75_000 { change(l.get_mut(i * 32).unwrap()); })
            }, 75_000));
            println!("  apply_updates and root after them: {:.2} ms", median(&mut || {
                let mut l = list.clone();
                for i in 0..75_000 { change(l.get_mut(i * 32).unwrap()); }
                timed(&mut || { l.apply_updates().unwrap(); std::hint::black_box(l.tree_hash_root()); })
            }, 1) / 1e6);
            println!("  iter_cow, writing every item: {:.1} ns", median(&mut || {
                let mut l = list.clone();
                timed(&mut || {
                    let mut walk = l.iter_cow();
                    while let Some((_, mut x)) = walk.next_cow() { change(x.make_mut().unwrap()); }
                })
            }, N));
        }};
    }
    use milhouse::List as Ours;
    use upstream::List as Theirs;
    type P = ParticipationFlags;
    let flag = |i: usize| P::from_ssz_bytes(&[(i % 7) as u8]).unwrap();
    cost!("flags, ours", Ours, P, flag, |x| { let _ = x.add_flag(0); let _ = x.add_flag(1); });
    cost!("flags, milhouse", Theirs, P, flag, |x| { let _ = x.add_flag(0); let _ = x.add_flag(1); });
    cost!("balances, ours", Ours, u64, |i| i as u64 * 1_000_003, |x| *x += 1);
    cost!("balances, milhouse", Theirs, u64, |i| i as u64 * 1_000_003, |x| *x += 1);
    cost!("validators, ours", Ours, Validator, validator, |x| x.effective_balance += 1);
    cost!("validators, milhouse", Theirs, Validator, validator, |x| x.effective_balance += 1);
}
