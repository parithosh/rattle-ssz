//! Times the lists and states that keep their hashes. docs/cached-lists.md says where the inputs come from.
//!
//!     cached lists               # writes at random positions in lists of mainnet's size
//!     cached records             # the same in a list of made-up validators, and the memory that it takes
//!     cached block DIR [hot]     # DIR/state.ssz, a Fulu state, and DIR/post.ssz, the state after its next block
//!     cached slots FORK FILE     # a chain of ordinary slots on a fulu or gloas state, as Silver's harness has them

use ssz::cached::{Item, List, Vector};
use ssz::structs::fulu::BeaconState as Plain;
use std::time::Instant;

const N: usize = 2_425_626;
const LIMIT: usize = 1 << 40;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() >> 24) as usize % n
    }
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_nanos() as f64 / 1e6
}

/// The median, and the fastest and the third quartile.
fn show(name: &str, mut v: Vec<f64>) {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("{:<34} {:>9.4} ms  ({:.4} to {:.4})", name, v[v.len() / 2], v[0], v[v.len() * 3 / 4]);
}

fn hex(root: &[u8; 32]) -> String {
    root.iter().map(|b| format!("{:02x}", b)).collect()
}

fn resident() -> usize {
    let s = std::fs::read_to_string("/proc/self/status").unwrap();
    for l in s.lines() {
        if l.starts_with("VmRSS") { return l.split_whitespace().nth(1).unwrap().parse().unwrap(); }
    }
    0
}

// ---- lists

#[derive(Clone, Copy, PartialEq)]
enum Way { Lend, Set, Assign }

/// Each round forks the list, writes `k` items of the fork and roots it. The old list goes once the new one is done.
fn round<T: Item + Clone, F: Fn(u64) -> T>(name: &str, base: &List<T>, k: usize, rounds: usize, way: Way, f: F) {
    let mut r = Rng(0x9e37_79b9_7f4a_7c15);
    let mut cur = base.clone();
    let (mut writes, mut both) = (Vec::new(), Vec::new());
    for _ in 0..rounds {
        let at: Vec<(usize, T)> = (0..k).map(|i| (if k == N { i } else { r.below(N) }, f(r.next()))).collect();
        let mut items = if way == Way::Assign { cur.to_vec() } else { Vec::new() };
        if way == Way::Assign { for (i, x) in at.iter() { items[*i] = x.clone(); } }
        let mut next = cur.clone();
        let t = Instant::now();
        match way {
            Way::Lend => for (i, x) in at.iter() { *next.get_mut(*i).unwrap() = x.clone(); },
            Way::Set => for (i, x) in at.iter() { next.set(*i, x.clone()).unwrap(); },
            Way::Assign => next.assign(&items).unwrap(),
        }
        writes.push(ms(t));
        next.hash_tree_root();
        both.push(ms(t));
        cur = next;
    }
    show(name, both);
    show("  of which writes", writes);
    let mut again = List::<T>::ssz_decode(&cur.ssz_encode().unwrap(), LIMIT).unwrap();
    assert_eq!(again.hash_tree_root(), cur.hash_tree_root());
    println!("  root {}", hex(&cur.hash_tree_root()));
}

fn build<T: Item>(name: &str, items: &Vec<T>) -> List<T> {
    let mut v = Vec::new();
    for _ in 0..7 {
        let t = Instant::now();
        let mut l = List::from_slice(items, LIMIT).unwrap();
        l.hash_tree_root();
        v.push(ms(t));
    }
    show(name, v);
    let mut l = List::from_slice(items, LIMIT).unwrap();
    l.hash_tree_root();
    l
}

fn lists() {
    let mut r = Rng(1);
    let balance = |x: u64| 32_000_000_000 + x % 1_000_000;
    let flags = |x: u64| (x % 8) as u8;
    let b: Vec<u64> = (0..N).map(|_| balance(r.next())).collect();
    let p: Vec<u8> = (0..N).map(|_| flags(r.next())).collect();
    let bl = build("build and root, balances", &b);
    round("1 balance", &bl, 1, 301, Way::Lend, balance);
    round("529 balances", &bl, 529, 51, Way::Lend, balance);
    round("529 balances, by set", &bl, 529, 51, Way::Set, balance);
    round("all balances", &bl, N, 9, Way::Lend, balance);
    round("all balances, by assign", &bl, N, 9, Way::Assign, balance);
    round("529 balances, by assign", &bl, 529, 9, Way::Assign, balance);
    let pl = build("build and root, participation", &p);
    round("21,322 flags", &pl, 21_322, 51, Way::Lend, flags);
    round("21,322 flags, by assign", &pl, 21_322, 9, Way::Assign, flags);
}

fn records() {
    let mut r = Rng(1);
    let make = |x: u64| {
        let mut key = [0u8; 48];
        let mut to = [0u8; 32];
        for (i, b) in key.iter_mut().enumerate() { *b = (x.rotate_left(i as u32 * 7) >> (i % 8)) as u8; }
        for (i, b) in to.iter_mut().enumerate().skip(12) { *b = (x.rotate_right(i as u32 * 5) >> (i % 8)) as u8; }
        to[0] = 1;
        ssz::structs::fulu::Validator {
            pubkey: key, withdrawal_credentials: to, effective_balance: 32_000_000_000 + x % 32 * 1_000_000_000, slashed: false,
            activation_eligibility_epoch: x % 300_000, activation_epoch: x % 300_000 + 5, exit_epoch: u64::MAX, withdrawable_epoch: u64::MAX,
        }
    };
    let v: Vec<_> = (0..N).map(|_| make(r.next())).collect();
    let before = resident();
    let mut l = List::from_slice(&v, LIMIT).unwrap();
    l.hash_tree_root();
    println!("the list and its hashes: {:.1} MB resident", (resident() - before) as f64 / 1e3);
    drop(l);
    let base = build("build and root, validators", &v);
    round("1 validator", &base, 1, 301, Way::Lend, make);
    round("1,000 validators", &base, 1_000, 51, Way::Lend, make);
    round("75,000 validators", &base, 75_000, 9, Way::Lend, make);
    round("all validators", &base, N, 5, Way::Lend, make);
    round("75,000 validators, by assign", &base, 75_000, 5, Way::Assign, make);
}

// ---- a real block

/// The writes that make `a` into `b`.
fn diff<T: PartialEq + Clone>(name: &str, a: &Vec<T>, b: &Vec<T>) -> Vec<(usize, T)> {
    let mut d = Vec::new();
    for i in 0..b.len() {
        if i >= a.len() || a[i] != b[i] { d.push((i, b[i].clone())); }
    }
    if d.len() > 0 { println!("  {}: {} of {}", name, d.len(), b.len()); }
    assert!(b.len() >= a.len(), "a list that this diff can't shorten");
    d
}

fn apply<T: Item + Clone>(t: &mut List<T>, d: &Vec<(usize, T)>) {
    for (i, x) in d.iter() {
        if *i < t.len() { *t.get_mut(*i).unwrap() = x.clone(); } else { t.push(x.clone()).unwrap(); }
    }
}

fn apply_vector<T: Item + Clone>(t: &mut Vector<T>, d: &Vec<(usize, T)>) {
    for (i, x) in d.iter() { *t.get_mut(*i).unwrap() = x.clone(); }
}

/// 75,000 validators at scattered places, each a write of the effective balance, and the root. The lists' other hashes
/// are kept. peers/lighthouse.rs writes the same.
fn scattered(state: &ssz::cached::fulu::BeaconState) {
    let n = state.validators.len();
    let (mut writes, mut roots, mut both) = (Vec::new(), Vec::new(), Vec::new());
    let mut root = [0; 32];
    for _ in 0..15 {
        let mut d = state.clone();
        let t = Instant::now();
        for i in 0..75_000usize { d.validators.get_mut(i * 2_654_435_761 % n).unwrap().effective_balance += 1_000_000_000; }
        writes.push(ms(t));
        let u = Instant::now();
        root = d.hash_tree_root(false).unwrap();
        roots.push(ms(u));
        both.push(ms(t));
    }
    show("75,000 validators' writes", writes);
    show("the root after them", roots);
    show("both", both);
    println!("  root {}", hex(&root));
}

fn block(dir: &str, hot: bool) {
    use ssz::cached::fulu::BeaconState as Cached;
    let pre = std::fs::read(format!("{}/state.ssz", dir)).unwrap();
    let post = std::fs::read(format!("{}/post.ssz", dir)).unwrap();
    let before = resident();
    let mut c = Cached::ssz_decode(&pre, false).unwrap();
    c.hash_tree_root(false).unwrap();
    let grown = resident() - before;
    println!("the state and its hashes: {} kB resident, {} bytes a validator", grown, grown * 1024 / c.validators.len());
    // More states, each with as many random writes as the block below, and all of them held. Nothing has been freed
    // yet, so that resident memory shows what they take.
    let before = resident();
    let (mut r, mut chain, mut head) = (Rng(3), Vec::new(), c.clone());
    for _ in 0..32 {
        let n = c.validators.len();
        for _ in 0..529 { *head.balances.get_mut(r.below(n)).unwrap() = r.next(); }
        for _ in 0..21_322 { *head.current_epoch_participation.get_mut(r.below(n)).unwrap() = r.next() as u8 & 7; }
        head.hash_tree_root(false).unwrap();
        chain.push(head.clone());
    }
    println!("each further state, a block later: {} kB", (resident() - before) / 32);
    drop(chain);
    drop(head);
    let (mut decode, mut first) = (Vec::new(), Vec::new());
    for _ in 0..3 {
        let t = Instant::now();
        let mut d = Cached::ssz_decode(&pre, false).unwrap();
        decode.push(ms(t));
        let t = Instant::now();
        d.hash_tree_root(false).unwrap();
        first.push(ms(t));
    }
    show("decode", decode);
    show("first root", first);
    let a = Plain::ssz_decode(&pre, false).unwrap();
    let b = Plain::ssz_decode(&post, false).unwrap();
    let want = b.hash_tree_root(false).unwrap();
    assert_eq!(c.root(false).unwrap(), a.hash_tree_root(false).unwrap());
    println!("slot {} to {}, root {} to {}", a.slot, b.slot, hex(&c.root(false).unwrap()), hex(&want));
    println!("the block changes:");
    let block_roots = diff("block roots", &a.block_roots, &b.block_roots);
    let state_roots = diff("state roots", &a.state_roots, &b.state_roots);
    let validators = diff("validators", &a.validators, &b.validators);
    let balances = diff("balances", &a.balances, &b.balances);
    let randao = diff("randao mixes", &a.randao_mixes, &b.randao_mixes);
    let previous = diff("previous participation", &a.previous_epoch_participation, &b.previous_epoch_participation);
    let current = diff("current participation", &a.current_epoch_participation, &b.current_epoch_participation);
    let inactivity = diff("inactivity scores", &a.inactivity_scores, &b.inactivity_scores);
    let votes = diff("eth1 votes", &a.eth1_data_votes, &b.eth1_data_votes);
    let deposits = diff("pending deposits", &a.pending_deposits, &b.pending_deposits);
    let withdrawals = diff("pending withdrawals", &a.pending_partial_withdrawals, &b.pending_partial_withdrawals);
    let consolidations = diff("pending consolidations", &a.pending_consolidations, &b.pending_consolidations);
    let mut same = Vec::new();
    for _ in 0..501 { let t = Instant::now(); c.hash_tree_root(false).unwrap(); same.push(ms(t)); }
    show("root, nothing changed", same);
    let (mut clones, mut held) = (Vec::new(), Vec::new());
    for _ in 0..501 { let t = Instant::now(); held.push(c.clone()); clones.push(ms(t)); }
    show("clone", clones);
    drop(held);
    let mut one = Vec::new();
    for i in 0..301 {
        let mut d = c.clone();
        let t = Instant::now();
        *d.balances.get_mut(i * 7919).unwrap() += 1;
        d.hash_tree_root(false).unwrap();
        one.push(ms(t));
    }
    show("one balance and the root", one);
    let (mut writes, mut roots, mut both) = (Vec::new(), Vec::new(), Vec::new());
    // First with the whole state encoded and compared after each block, which leaves the caches cold, then without.
    for round in 0..(if hot { 2031 } else { 31 }) {
        let t = Instant::now();
        let mut d = c.clone();
        apply_vector(&mut d.block_roots, &block_roots);
        apply_vector(&mut d.state_roots, &state_roots);
        apply(&mut d.validators, &validators);
        apply(&mut d.balances, &balances);
        apply_vector(&mut d.randao_mixes, &randao);
        apply(&mut d.previous_epoch_participation, &previous);
        apply(&mut d.current_epoch_participation, &current);
        apply(&mut d.inactivity_scores, &inactivity);
        apply(&mut d.eth1_data_votes, &votes);
        apply(&mut d.pending_deposits, &deposits);
        apply(&mut d.pending_partial_withdrawals, &withdrawals);
        apply(&mut d.pending_consolidations, &consolidations);
        d.slot = b.slot;
        d.latest_block_header = b.latest_block_header;
        d.eth1_data = b.eth1_data;
        d.eth1_deposit_index = b.eth1_deposit_index;
        d.latest_execution_payload_header.set(b.latest_execution_payload_header.clone());
        d.next_withdrawal_index = b.next_withdrawal_index;
        d.next_withdrawal_validator_index = b.next_withdrawal_validator_index;
        d.deposit_requests_start_index = b.deposit_requests_start_index;
        d.deposit_balance_to_consume = b.deposit_balance_to_consume;
        d.exit_balance_to_consume = b.exit_balance_to_consume;
        d.earliest_exit_epoch = b.earliest_exit_epoch;
        d.consolidation_balance_to_consume = b.consolidation_balance_to_consume;
        d.earliest_consolidation_epoch = b.earliest_consolidation_epoch;
        writes.push(ms(t));
        let u = Instant::now();
        let h = d.hash_tree_root(false).unwrap();
        roots.push(ms(u));
        both.push(ms(t));
        assert_eq!(h, want);
        if round < 31 { assert!(d.ssz_encode(false).unwrap() == post); }
        if round == 30 {
            show("the block's writes", std::mem::take(&mut writes));
            show("the root after them", std::mem::take(&mut roots));
            show("both, with the clone", std::mem::take(&mut both));
        }
    }
    scattered(&c);
    if !hot { return; }
    println!("again, with warm caches:");
    show("the block's writes", writes);
    show("the root after them", roots);
    show("both, with the clone", both);
}

// ---- ordinary slots, as docs/bench-final/silver on branch bench-final has them

fn random(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *seed;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

macro_rules! slots {
    ($name:ident, $fork:ident) => {
        fn $name(file: &str) {
            use ssz::cached::$fork::BeaconState;
            use ssz::structs::$fork::BeaconBlockHeader;
            let input = std::fs::read(file).unwrap();
            let mut base = BeaconState::ssz_decode(&input, false).unwrap();
            let n = base.balances.len();
            println!("{} validators, root {}", n, hex(&base.hash_tree_root(false).unwrap()));
            let mut same = Vec::new();
            for _ in 0..20001 { let t = Instant::now(); base.hash_tree_root(false).unwrap(); same.push(ms(t)); }
            show("CachedRoot", same);
            for one in [true, false] {
                let mut head = base.clone();
                let mut took = Vec::new();
                for i in 0..(if one { 20001u64 } else { 3001u64 }) {
                    let t = Instant::now();
                    let mut next = head.clone();
                    let mut seed = i.wrapping_mul(0x1234_5678_9abc_def1);
                    if one {
                        *next.balances.get_mut((random(&mut seed) % n as u64) as usize).unwrap() = random(&mut seed) >> 20;
                    } else {
                        let mut words = [[0u8; 32]; 5];
                        for w in 0..5 { for b in 0..32 { words[w][b] = random(&mut seed) as u8; } }
                        let bucket = (next.slot % 8192) as usize;
                        next.slot += 1;
                        next.latest_block_header = BeaconBlockHeader { slot: next.slot, proposer_index: i % n as u64, parent_root: words[3], state_root: [0; 32], body_root: words[4] };
                        *next.block_roots.get_mut(bucket).unwrap() = words[0];
                        *next.state_roots.get_mut(bucket).unwrap() = words[1];
                        let mix = next.randao_mixes.get_mut((next.slot / 32 % 65536) as usize).unwrap();
                        for b in 0..32 { mix[b] ^= words[2][b]; }
                        for _ in 0..528 { *next.balances.get_mut((random(&mut seed) % n as u64) as usize).unwrap() = random(&mut seed) >> 20; }
                        for _ in 0..n / 32 {
                            let at = (random(&mut seed) % n as u64) as usize;
                            *next.current_epoch_participation.get_mut(at).unwrap() = (1 + random(&mut seed) % 7) as u8;
                        }
                    }
                    next.hash_tree_root(false).unwrap();
                    took.push(ms(t));
                    head = next;
                }
                show(if one { "Change1" } else { "ChangeSlot" }, took);
                let mut again = BeaconState::ssz_decode(&head.ssz_encode(false).unwrap(), false).unwrap();
                assert_eq!(again.hash_tree_root(false).unwrap(), head.hash_tree_root(false).unwrap());
                println!("  root {}", hex(&head.hash_tree_root(false).unwrap()));
            }
        }
    };
}

slots!(slots_fulu, fulu);
slots!(slots_gloas, gloas);

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args[0].as_str() {
        "lists" => lists(),
        "records" => records(),
        "block" => block(&args[1], args.len() > 2),
        "slots" => if args[1] == "gloas" { slots_gloas(&args[2]) } else { slots_fulu(&args[2]) },
        _ => panic!("lists, block DIR or slots FORK FILE"),
    }
}
