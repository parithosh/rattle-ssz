//! Times a state's root on 1, 2, 4 and 8 threads, and checks that every root is the one-thread root.
//!
//!     threads [SAMPLES] [VALIDATORS]     # prints CSV: threads,case,sample_ns
//!
//! The states are made up: distinct keys, credentials and balances, and the other fields as mainnet's mostly are.

use ssz::forks;
use ssz::structs::{fulu, gloas};
use std::hint::black_box;
use std::time::Instant;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn root(&mut self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for part in out.chunks_exact_mut(8) { part.copy_from_slice(&self.next().to_le_bytes()); }
        out
    }
}

/// A default state's bytes: every field zero or empty.
fn blank(schema: ssz::Schema) -> Vec<u8> {
    schema.encode(&schema.default_value().unwrap()).unwrap()
}

macro_rules! fill {
    ($state:ident, $module:ident, $n:ident) => {{
        let mut r = Rng(1);
        $state.validators = (0..$n).map(|i| {
            let (a, b, mut to) = (r.root(), r.root(), r.root());
            let mut key = [0u8; 48];
            key[..32].copy_from_slice(&a);
            key[32..].copy_from_slice(&b[..16]);
            to[..12].copy_from_slice(&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            $module::Validator {
                pubkey: key,
                withdrawal_credentials: to,
                effective_balance: 32_000_000_000,
                slashed: false,
                activation_eligibility_epoch: i as u64 / 1000,
                activation_epoch: i as u64 / 900,
                exit_epoch: u64::MAX,
                withdrawable_epoch: u64::MAX,
            }
        }).collect();
        $state.balances = (0..$n).map(|_| 32_000_000_000 + r.next() % 1_000_000).collect();
        $state.inactivity_scores = (0..$n).map(|_| if r.next() % 50 == 0 { r.next() % 100 } else { 0 }).collect();
        $state.previous_epoch_participation = (0..$n).map(|_| (r.next() >> 24) as u8 % 8).collect();
        $state.current_epoch_participation = (0..$n).map(|_| (r.next() >> 24) as u8 % 8).collect();
        for x in $state.randao_mixes.iter_mut() { *x = r.root(); }
        for x in $state.block_roots.iter_mut() { *x = r.root(); }
        for x in $state.state_roots.iter_mut() { *x = r.root(); }
    }};
}

macro_rules! time {
    ($state:ident, $case:expr, $samples:ident) => {{
        let expected = $state.hash_tree_root(false).unwrap();
        // The thread counts take turns, so that a change in the machine's speed falls on all of them.
        for _ in 0..$samples {
            let t = Instant::now();
            let root = black_box(&$state).hash_tree_root(false).unwrap();
            let ns = t.elapsed().as_nanos();
            assert_eq!(root, expected);
            println!("1,{} by hash_tree_root,{}", $case, ns);
            for threads in [1usize, 2, 4, 8] {
                let t = Instant::now();
                let root = black_box(&$state).hash_tree_root_threads(false, threads).unwrap();
                let ns = t.elapsed().as_nanos();
                assert_eq!(root, expected);
                println!("{},{},{}", threads, $case, ns);
            }
        }
    }};
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let samples: usize = args.get(1).map_or(21, |a| a.parse().unwrap());
    let n: usize = args.get(2).map_or(1_000_000, |a| a.parse().unwrap());
    println!("threads,case,sample_ns");
    let mut state = fulu::BeaconState::ssz_decode(&blank(forks::fulu_beacon_state(false)), false).unwrap();
    fill!(state, fulu, n);
    time!(state, format!("fulu state of {} validators", n), samples);
    let mut state = gloas::BeaconState::ssz_decode(&blank(forks::gloas_beacon_state(false)), false).unwrap();
    fill!(state, gloas, n);
    time!(state, format!("gloas state of {} validators", n), samples);
}
