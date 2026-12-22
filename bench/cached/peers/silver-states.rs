//! Times gattaca-com/silver 81d5b27 on one SSZ object: DIR CASE ROOT [OP].
//!
//! Silver never builds a value from SSZ. For a block, `Accept` is the client's whole structural check on receipt
//! (`BeaconStateTile::check_block_size` and `decode_body`): it returns slices into the buffer and copies nothing.
//! For a state, `Load` builds the client's own columns, a pubkey index and every hash tree; hashing cannot be left out.
//!
//! Blocks:  Accept, Root (body and header root from an accepted buffer), AcceptRoot, Encode (body from borrowed fields).
//! States:  Load (validator keys already decompressed), LoadBls (decompresses them, as from a bare checkpoint),
//!          LoadRoot, LoadBlsRoot (the same, then the state root), CachedRoot (root of an unchanged loaded state),
//!          Encode, Change1 / ChangeSlot (a child fork: edits, root, commit; see `edit`), and the same with `Root`
//!          appended, which stops the clock before the commit. `Dump1` / `DumpSlot` DIR CASE ROOT OP OUT writes the
//!          state after the edits, so that other libraries can check the root.
//! `gen DIR CASE N OUT`: CASE's state with N validators that have valid, distinct BLS keys.

use std::{hint::black_box, time::Instant};

use blst::min_pk::{PublicKey, SecretKey};
use silver_beacon_state::ssz_hash::hash_tree_root_state;
use silver_beacon_state_data::{
    BeaconBlockHeader, BeaconState, BodyFork, BodyOffsets, ForkWriter, SpecConfig, StateId,
};
use silver_ssz::{
    block_body::{BeaconBlockBodyFulu, BeaconBlockBodyGloas},
    ssz_hash::{HashedBody, hash_beacon_block_header_bytes},
    ssz_view::{BeaconBlockBodyFuluView as V, SignedBeaconBlockView},
};

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

type Root = [u8; 32];

fn measure<T>(name: &str, mut run: impl FnMut() -> T) -> T {
    let mut count = 1u64;
    loop {
        let start = Instant::now();
        let mut last = black_box(run());
        for _ in 1..count {
            last = black_box(run());
        }
        if report(name, count, start.elapsed().as_nanos() as u64) {
            return last;
        }
        count *= 2;
    }
}

fn report(name: &str, count: u64, nanos: u64) -> bool {
    let done = nanos >= 1_000_000_000;
    if done {
        println!("{name} {count} {} ns/op", nanos / count);
    }
    done
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a[0] == "gen" {
        return generate(&a[1], &a[2], a[3].parse().unwrap(), &a[4]);
    }
    let input = std::fs::read(format!("{}/{}.ssz", a[0], a[1])).unwrap();
    let mut root = [0u8; 32];
    if a[2] == "any" {
        root = state_root(&mut load(&input, a[1].starts_with("gloas"), None));
    }
    for (i, b) in root.iter_mut().enumerate().filter(|_| a[2] != "any") {
        *b = u8::from_str_radix(&a[2][2 * i..2 * i + 2], 16).unwrap();
    }
    let op = a.get(3).map_or("", String::as_str);
    let gloas = a[1].starts_with("gloas");
    if a[1].contains("-block-") {
        block(&input, root, op, if gloas { BodyFork::Gloas } else { BodyFork::Fulu });
    } else {
        state(&input, root, op, gloas, a.get(4));
    }
}

// Blocks.

/// `check_block_size` and `decode_body` of Silver's beacon state tile.
fn accept(signed: &[u8], fork: BodyFork) -> Option<BodyOffsets<'_>> {
    if !SignedBeaconBlockView::check_size(signed) {
        return None;
    }
    let body = SignedBeaconBlockView::body(signed);
    if !fork.check_canonical(body) {
        return None;
    }
    BodyOffsets::validated(body, fork).ok()
}

/// The same without the per-block operation caps, for random Gloas blocks, which exceed them.
fn accept_uncapped(signed: &[u8], fork: BodyFork) -> Option<BodyOffsets<'_>> {
    if !SignedBeaconBlockView::check_size(signed) {
        return None;
    }
    let body = SignedBeaconBlockView::body(signed);
    if !fork.check_canonical(body) {
        return None;
    }
    BodyOffsets::new(body, fork).ok()
}

fn block_root(signed: &[u8], offsets: &BodyOffsets<'_>) -> Root {
    let mut header = [0u8; 112];
    header[..80].copy_from_slice(&signed[100..180]);
    header[80..].copy_from_slice(&HashedBody::of(offsets).root);
    hash_beacon_block_header_bytes(&header)
}

fn field(body: &[u8], i: usize) -> &[u8] {
    let at = |i: usize| u32::from_le_bytes(body[V::VARIABLE_OFFSETS[i]..][..4].try_into().unwrap()) as usize;
    &body[at(i)..if i < 8 { at(i + 1) } else { body.len() }]
}

fn encode_body(body: &[u8], fork: BodyFork) -> impl Fn() -> Vec<u8> + '_ {
    let f: [&[u8]; 9] = std::array::from_fn(|i| field(body, i));
    move || {
        let (randao_reveal, graffiti) = (V::randao_reveal(body), V::graffiti(body));
        let (eth1_data, sync_aggregate) = (V::eth1_data(body), V::sync_aggregate(body));
        let [proposer_slashings, attester_slashings, attestations, deposits, voluntary_exits, ..] = f;
        if fork == BodyFork::Gloas {
            let b = BeaconBlockBodyGloas {
                randao_reveal, eth1_data: Some(eth1_data), graffiti, proposer_slashings, attester_slashings,
                attestations, deposits, voluntary_exits, sync_aggregate, bls_to_execution_changes: f[5],
                signed_execution_payload_bid: f[6], payload_attestations: f[7], parent_execution_requests: f[8],
            };
            let mut out = vec![0; b.ssz_len()];
            b.encode(&mut out);
            out
        } else {
            let b = BeaconBlockBodyFulu {
                randao_reveal, eth1_data, graffiti, proposer_slashings, attester_slashings, attestations, deposits,
                voluntary_exits, sync_aggregate, execution_payload: f[5], bls_to_execution_changes: f[6],
                blob_kzg_commitments: f[7], execution_requests: f[8],
            };
            let mut out = vec![0; b.ssz_len()];
            b.encode(&mut out);
            out
        }
    }
}

fn block(message: &[u8], root: Root, op: &str, fork: BodyFork) {
    // Silver takes the signed envelope: an offset and a signature before the message.
    let mut signed = 100u32.to_le_bytes().to_vec();
    signed.extend_from_slice(&[0; 96]);
    signed.extend_from_slice(message);
    let signed = signed.as_slice();

    let capped = accept(signed, fork).is_some();
    let take = if capped { accept } else { accept_uncapped };
    let offsets = take(signed, fork).expect("Silver rejects this block");
    let body = SignedBeaconBlockView::body(signed);
    let encode = encode_body(body, fork);
    assert_eq!(block_root(signed, &offsets), root);
    assert_eq!(encode(), body);
    // The check must be able to fail: a truncated buffer and a wrong first offset.
    assert!(take(&signed[..signed.len() - 1], fork).is_none() || fork == BodyFork::Gloas);
    let mut bad = signed.to_vec();
    bad[184 + 200] ^= 1;
    assert!(take(&bad, fork).is_none());
    println!("validated {} bytes, operation caps {}", message.len(), if capped { "checked" } else { "SKIPPED" });
    match op {
        "" => {}
        "Accept" => {
            let last = measure(op, || take(black_box(signed), fork).unwrap());
            assert_eq!(block_root(signed, &last), root);
        }
        "Root" => assert_eq!(measure(op, || block_root(black_box(signed), &offsets)), root),
        "AcceptRoot" => {
            assert_eq!(measure(op, || block_root(signed, &take(black_box(signed), fork).unwrap())), root)
        }
        "Encode" => assert_eq!(measure(op, encode), body),
        _ => panic!("unknown operation"),
    }
}

// States.

fn load(ssz: &[u8], gloas: bool, keys: Option<&[PublicKey]>) -> BeaconState {
    let cfg = SpecConfig::mainnet();
    if gloas {
        BeaconState::decompose_gloas(ssz, &cfg, keys).unwrap()
    } else {
        BeaconState::decompose(ssz, &cfg, keys).unwrap()
    }
}

fn state_root(bs: &mut BeaconState) -> Root {
    let id = bs.roll_fresh();
    hash_tree_root_state(&bs.read_view(id))
}

fn keys(ssz: &[u8]) -> Vec<PublicKey> {
    registry(ssz).chunks_exact(121).map(|v| PublicKey::uncompress(&v[..48]).unwrap()).collect()
}

// Fixed-part positions of the offsets shared by Fulu and Gloas (mainnet).
const VALIDATORS_AT: usize = 176 + 2 * 8192 * 32 + 4 + 72 + 4 + 8;
const BALANCES_AT: usize = VALIDATORS_AT + 4;
fn offset(ssz: &[u8], at: usize) -> usize {
    u32::from_le_bytes(ssz[at..at + 4].try_into().unwrap()) as usize
}
fn registry(ssz: &[u8]) -> &[u8] {
    &ssz[offset(ssz, VALIDATORS_AT)..offset(ssz, BALANCES_AT)]
}

fn random(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *seed;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// `one`: one validator's balance. Otherwise what an ordinary slot with a block writes: the slot, the latest header,
/// one block root, one state root, one randao mix, 528 balances (a sync committee and 16 withdrawals) and the
/// participation of one slot's attesters (1/32 of the validators), all at random indices.
fn edit(fork: &mut ForkWriter<'_>, n: u64, i: u64, one: bool) {
    let mut seed = i.wrapping_mul(0x1234_5678_9abc_def1);
    let mut r = || random(&mut seed);
    let view = &mut fork.view;
    if one {
        view.balances.set((r() % n) as u32, r() >> 20);
        return;
    }
    let mut word = || -> Root { std::array::from_fn(|_| r() as u8) };
    let (block_root, state_root, reveal, parent_root, body_root) = (word(), word(), word(), word(), word());
    let slot = view.slot.state_mut();
    let bucket = (slot.slot % 8192) as u32;
    slot.slot += 1;
    slot.latest_block_header =
        BeaconBlockHeader { slot: slot.slot, proposer_index: i % n, parent_root, state_root: [0; 32], body_root };
    let epoch = slot.slot / 32;
    view.block_roots.set(bucket, block_root);
    view.state_roots.set(bucket, state_root);
    view.randao_mixes.mix_in_reveal(epoch, &reveal);
    for _ in 0..528 {
        view.balances.set((r() % n) as u32, r() >> 20);
    }
    for _ in 0..n / 32 {
        view.current_participation.set((r() % n) as u32, (1 + r() % 7) as u8);
    }
}

/// Each step is a child fork of the last one, committed; every 64 steps the newest becomes the finalized base,
/// outside the clock. `clock_commit`: whether the clock includes the commit.
struct Chain {
    bs: BeaconState,
    head: StateId,
    n: u64,
    steps: u64,
}

impl Chain {
    fn new(mut bs: BeaconState) -> Self {
        let head = bs.roll_fresh();
        let n = bs.validators.finalized().validator_count() as u64;
        Self { bs, head, n, steps: 0 }
    }

    fn step(&mut self, one: bool, clock_commit: bool) -> (Root, u64) {
        let start = Instant::now();
        let mut fork = self.bs.fork_writer(self.head);
        edit(&mut fork, self.n, self.steps, one);
        let root = black_box(hash_tree_root_state(&fork.read()));
        let without_commit = start.elapsed();
        self.head = fork.commit();
        let nanos = if clock_commit { start.elapsed() } else { without_commit }.as_nanos() as u64;
        self.steps += 1;
        if self.steps % 64 == 0 {
            self.finalize();
        }
        (root, nanos)
    }

    fn finalize(&mut self) {
        let winner = self.head;
        self.bs.finalize(winner, [&mut self.head]);
    }
}

fn state(ssz: &[u8], root: Root, op: &str, gloas: bool, out: Option<&String>) {
    let keys = keys(ssz);
    let mut bs = load(ssz, gloas, Some(&keys));
    assert_eq!(state_root(&mut bs), root);
    let encode = |bs: &BeaconState| {
        let mut out = Vec::new();
        bs.encode_ssz(&mut out).unwrap();
        out
    };
    assert_eq!(encode(&bs), ssz);
    println!("validated {} bytes, {} validators", ssz.len(), keys.len());
    if op.is_empty() {
        return;
    }
    let check = |mut bs: BeaconState| assert_eq!(state_root(&mut bs), root);
    match op {
        "Load" | "LoadBls" | "LoadRoot" | "LoadBlsRoot" => {
            drop(bs);
            let known = (!op.contains("Bls")).then_some(keys.as_slice());
            if op.ends_with("Root") {
                assert_eq!(measure(op, || state_root(&mut load(black_box(ssz), gloas, known))), root);
            } else {
                check(measure(op, || load(black_box(ssz), gloas, known)));
            }
        }
        "Encode" => assert_eq!(measure(op, || encode(black_box(&bs))), ssz),
        "CachedRoot" => {
            let id = bs.roll_fresh();
            assert_eq!(measure(op, || hash_tree_root_state(&black_box(&bs).read_view(id))), root);
        }
        "Dump1" | "DumpSlot" => {
            let mut chain = Chain::new(bs);
            let mut last = root;
            for _ in 0..100 {
                let next = chain.step(op == "Dump1", true).0;
                assert_ne!(next, last);
                last = next;
            }
            chain.finalize();
            let bytes = encode(&chain.bs);
            check_fresh(&bytes, gloas, last);
            std::fs::write(out.unwrap(), &bytes).unwrap();
            println!("{}", last.iter().map(|b| format!("{b:02x}")).collect::<String>());
        }
        // CASE OP=Block POST: the edits of a real block, from the state before it to the state after it. Between two
        // timed steps an untimed one goes back, so that each starts from its parent's tree as in a chain.
        "Block" => {
            let post = std::fs::read(out.unwrap()).unwrap();
            let fwd = Diff::new(ssz, &post);
            let back = Diff::new(&post, ssz);
            println!("{} balances, {} flags, {} roots differ", fwd.balances.len(), fwd.flags.len(), fwd.block_roots.len() + fwd.state_roots.len() + fwd.randao.len());
            let mut post_state = load(&post, gloas, Some(&self::keys(&post)));
            let want = state_root(&mut post_state);
            let mut slots = [slot_state(&mut post_state), slot_state(&mut bs)];
            drop(post_state);
            let mut head = bs.roll_fresh();
            let (mut w, mut r, mut c, mut same) = (vec![], vec![], vec![], vec![]);
            for i in 0..62 {
                let there = i % 2 == 0;
                let d = if there { &fwd } else { &back };
                let start = Instant::now();
                let mut fork = bs.fork_writer(head);
                d.apply(&mut fork);
                fork.view.slot.state_mut().clone_from(&slots[i % 2]);
                let writes = start.elapsed();
                let got = black_box(hash_tree_root_state(&fork.read()));
                let rooted = start.elapsed();
                let next = fork.commit();
                let all = start.elapsed();
                assert_eq!(got, if there { want } else { root });
                head = next;
                bs.finalize(next, [&mut head]);
                if there { w.push(writes); r.push(rooted); c.push(all); }
                let start = Instant::now();
                black_box(hash_tree_root_state(&bs.read_view(head)));
                same.push(start.elapsed());
            }
            let _ = &mut slots;
            for (name, mut v) in [("writes", w), ("writes and root", r), ("writes, root and commit", c), ("unchanged root", same)] {
                v.sort();
                println!("{name}: median {:?} ({:?} to {:?})", v[v.len() / 2], v[0], v[v.len() * 3 / 4]);
            }
        }
        "Change1" | "ChangeSlot" | "Change1Root" | "ChangeSlotRoot" => {
            let (one, clock_commit) = (op.starts_with("Change1"), !op.ends_with("Root"));
            let mut chain = Chain::new(bs);
            let mut count = 1u64;
            let last = loop {
                let (mut nanos, mut last) = (0, root);
                for _ in 0..count {
                    let (r, t) = chain.step(one, clock_commit);
                    (last, nanos) = (r, nanos + t);
                }
                if report(op, count, nanos) {
                    break last;
                }
                count *= 2;
            };
            // The cached root equals the root of the same state encoded and loaded again.
            chain.finalize();
            check_fresh(&encode(&chain.bs), gloas, last);
        }
        _ => panic!("unknown operation"),
    }
}

fn slot_state(bs: &mut BeaconState) -> silver_beacon_state_data::SlotState {
    let id = bs.roll_fresh();
    let mut fork = bs.fork_writer(id);
    fork.view.slot.state_mut().clone()
}

/// What differs between two Fulu states with the same registry, in the lists that a block changes.
struct Diff {
    balances: Vec<(u32, u64)>,
    flags: Vec<(u32, u8)>,
    previous: Vec<(u32, u8)>,
    /// Whether to clear the eth1 votes first, and those to add.
    votes: (bool, Vec<silver_beacon_state_data::Eth1Data>),
    block_roots: Vec<(u32, Root)>,
    state_roots: Vec<(u32, Root)>,
    randao: Vec<(u32, Root)>,
}

impl Diff {
    fn new(a: &[u8], b: &[u8]) -> Self {
        fn changed<const N: usize>(a: &[u8], b: &[u8]) -> Vec<(u32, [u8; N])> {
            assert_eq!(a.len(), b.len());
            (0..).zip(a.chunks_exact(N).zip(b.chunks_exact(N))).filter(|(_, (x, y))| x != y).map(|(i, (_, y))| (i, y.try_into().unwrap())).collect()
        }
        let part = BALANCES_AT + 4 + 65536 * 32 + 8192 * 8;
        let list = |s: &[u8], at: usize, end: usize| s[offset(s, at)..offset(s, end)].to_vec();
        let same = |at: usize, end: usize| assert_eq!(list(a, at, end), list(b, at, end), "a list that this diff leaves out");
        same(VALIDATORS_AT, BALANCES_AT);
        let (old, new) = (list(a, 176 + 524288 + 4 + 72, VALIDATORS_AT), list(b, 176 + 524288 + 4 + 72, VALIDATORS_AT));
        let extends = new.starts_with(&old);
        let votes = new[if extends { old.len() } else { 0 }..].chunks_exact(72).map(|v| silver_beacon_state_data::Eth1Data {
            deposit_root: v[..32].try_into().unwrap(), deposit_count: u64::from_le_bytes(v[32..40].try_into().unwrap()), block_hash: v[40..].try_into().unwrap() }).collect();
        let votes = (!extends, votes);
        Self {
            balances: changed::<8>(&list(a, BALANCES_AT, part), &list(b, BALANCES_AT, part)).into_iter().map(|(i, x)| (i, u64::from_le_bytes(x))).collect(),
            flags: changed::<1>(&list(a, part + 4, part + 8 + 1 + 3 * 40), &list(b, part + 4, part + 8 + 1 + 3 * 40)).into_iter().map(|(i, x)| (i, x[0])).collect(),
            previous: changed::<1>(&list(a, part, part + 4), &list(b, part, part + 4)).into_iter().map(|(i, x)| (i, x[0])).collect(),
            votes,
            block_roots: changed::<32>(&a[176..176 + 262144], &b[176..176 + 262144]),
            state_roots: changed::<32>(&a[176 + 262144..176 + 524288], &b[176 + 262144..176 + 524288]),
            randao: changed::<32>(&a[BALANCES_AT + 4..BALANCES_AT + 4 + 65536 * 32], &b[BALANCES_AT + 4..BALANCES_AT + 4 + 65536 * 32]),
        }
    }

    fn apply(&self, fork: &mut ForkWriter<'_>) {
        let view = &mut fork.view;
        if self.votes.0 { view.eth1.clear(); }
        for v in &self.votes.1 { view.eth1.push(*v); }
        for &(i, x) in &self.block_roots { view.block_roots.set(i, x); }
        for &(i, x) in &self.state_roots { view.state_roots.set(i, x); }
        for &(i, x) in &self.randao { view.randao_mixes.set(i, x); }
        for &(i, x) in &self.balances { view.balances.set(i, x); }
        for &(i, x) in &self.previous { view.previous_participation.set(i, x); }
        for &(i, x) in &self.flags { view.current_participation.set(i, x); }
    }
}

fn check_fresh(bytes: &[u8], gloas: bool, root: Root) {
    assert_eq!(state_root(&mut load(bytes, gloas, Some(&keys(bytes)))), root);
}

// A larger state with keys Silver accepts.

fn generate(dir: &str, case: &str, n: usize, out: &str) {
    let ssz = std::fs::read(format!("{dir}/{case}.ssz")).unwrap();
    // Offset positions of the lists that grow with the registry, in serialized order, with their element size.
    let participation = BALANCES_AT + 4 + 65536 * 32 + 8192 * 8;
    let inactivity = participation + 8 + 1 + 3 * 40;
    let lists = [(VALIDATORS_AT, 121), (BALANCES_AT, 8), (participation, 1), (participation + 4, 1), (inactivity, 8)];
    let old = registry(&ssz).len() / 121;
    let template = &registry(&ssz)[..121];
    let mut seed = 7;
    let mut bodies: Vec<Vec<u8>> = vec![Vec::new(); 5];
    for i in 0..n {
        let mut ikm = [0u8; 32];
        ikm[..8].copy_from_slice(&(i as u64 + 1).to_le_bytes());
        let mut v = template.to_vec();
        v[..48].copy_from_slice(&SecretKey::key_gen(&ikm, &[]).unwrap().sk_to_pk().compress());
        v[48] = 1;
        v[60..80].iter_mut().for_each(|b| *b = random(&mut seed) as u8);
        v[89..97].copy_from_slice(&(i as u64 / 64).to_le_bytes());
        v[97..105].copy_from_slice(&(i as u64 / 64 + 5).to_le_bytes());
        bodies[0].extend_from_slice(&v);
        bodies[1].extend_from_slice(&(32_000_000_000 + random(&mut seed) % 1_000_000_000).to_le_bytes());
        bodies[2].push(7);
        bodies[3].push((random(&mut seed) % 8) as u8);
        bodies[4].extend_from_slice(&0u64.to_le_bytes());
    }
    // Rebuild back to front so earlier positions stay valid, then move every later offset.
    let mut result = ssz.clone();
    let starts: Vec<usize> = lists.iter().map(|l| offset(&ssz, l.0)).collect();
    for k in (0..5).rev() {
        result.splice(starts[k]..starts[k] + old * lists[k].1, bodies[k].iter().copied());
    }
    let gloas = case.starts_with("gloas");
    let committees = inactivity + 4 + 2 * 513 * 48;
    let tail = committees + if gloas { 32 } else { 4 } + 16;
    let queues = tail + 4 + 6 * 8;
    let mut positions = vec![participation - 8192 * 8 - 65536 * 32 - 4 - 4];
    positions.extend(lists.iter().map(|l| l.0).skip(1));
    if !gloas {
        positions.push(committees);
    }
    positions.extend([tail, queues, queues + 4, queues + 8]);
    if gloas {
        let builders = queues + 12 + 64 * 8;
        let withdrawals = builders + 4 + 8 + 1024 + 64 * 52;
        positions.extend([builders, withdrawals, withdrawals + 4, withdrawals + 8]);
    }
    for p in positions {
        let at = offset(&ssz, p);
        let grown: usize = (0..5).filter(|&k| starts[k] < at).map(|k| (n - old) * lists[k].1).sum();
        result[p..p + 4].copy_from_slice(&((at + grown) as u32).to_le_bytes());
    }
    let mut bs = load(&result, gloas, None);
    let mut encoded = Vec::new();
    bs.encode_ssz(&mut encoded).unwrap();
    assert_eq!(encoded, result);
    let root = state_root(&mut bs);
    std::fs::write(out, &result).unwrap();
    println!("{} {} validators {}", result.len(), n, root.iter().map(|b| format!("{b:02x}")).collect::<String>());
}
