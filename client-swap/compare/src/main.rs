//! Lighthouse's types through rattle-ssz against the derived code, outside Lighthouse's own tests.
//!   compare fuzz VECTORS SECONDS SEED   (RATTLE_SSZ=shadow) mutated spec vectors: both must accept or refuse alike
//!   compare hash                        nanoseconds per hash of two nodes, theirs and ours
//!   compare lists SECONDS SEED          our lists behind milhouse's interface against milhouse's own
//!   compare cost                        the price of each list operation, ours and milhouse's
//!   compare native block|state FILE     our own Fulu structs, without Lighthouse's types around them
//!   compare time TYPE FILE              (RATTLE_SSZ=upstream|swap) decode, encode and root of one input
mod lists;

use rand::{Rng, SeedableRng, rngs::StdRng};
use ssz::{Decode, Encode};
use std::hint::black_box;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tree_hash::TreeHash;
use types::*;

/// Decode, and if that works, encode and hash. Shadow mode compares inside each call.
fn check<T: Decode + Encode + TreeHash>(bytes: &[u8]) -> bool {
    let Ok(value) = T::from_ssz_bytes(bytes) else { return false };
    assert!(value.as_ssz_bytes() == bytes, "an accepted input re-encodes differently");
    value.tree_hash_root();
    true
}

/// The median of the runs of `f` that fit in a second and a half, at least five.
fn median(mut f: impl FnMut() -> Duration) -> f64 {
    let start = Instant::now();
    let mut runs = vec![];
    while runs.len() < 5 || start.elapsed() < Duration::from_millis(1500) {
        runs.push(f());
    }
    runs.sort();
    runs[runs.len() / 2].as_secs_f64() * 1e6
}

fn time<T: Decode + Encode + TreeHash>(bytes: &[u8]) {
    let value = T::from_ssz_bytes(bytes).expect("decodes");
    let decode = median(|| {
        let start = Instant::now();
        let v = black_box(T::from_ssz_bytes(black_box(bytes)));
        let took = start.elapsed();
        drop(v);
        took
    });
    let encode = median(|| {
        let start = Instant::now();
        black_box(black_box(&value).as_ssz_bytes());
        start.elapsed()
    });
    // A fresh value each time: milhouse keeps the hashes it has computed.
    let root = median(|| {
        let v = T::from_ssz_bytes(bytes).expect("decodes");
        let start = Instant::now();
        black_box(v.tree_hash_root());
        start.elapsed()
    });
    println!("{} bytes: decode {decode:.1} us, encode {encode:.1} us, root {root:.1} us", bytes.len());
}

type Run = fn(&[u8]) -> bool;
type Time = fn(&[u8]);

macro_rules! table {
    ($fork:expr, $e:ty; $($name:literal $t:ty,)*) => {
        match $fork.1 { $($name => Some((check::<$t> as Run, time::<$t> as Time)),)* _ => None }
    };
}

/// The type of a vector directory `fork/Name`.
fn lookup<E: EthSpec>(fork: &str, name: &str) -> Option<(Run, Time)> {
    let shared = table!((fork, name), E;
        "Eth1Data" Eth1Data, "BeaconBlockHeader" BeaconBlockHeader,
        "SignedBeaconBlockHeader" SignedBeaconBlockHeader, "ProposerSlashing" ProposerSlashing,
        "Checkpoint" Checkpoint, "AttestationData" AttestationData, "DepositData" DepositData, "Deposit" Deposit,
        "VoluntaryExit" VoluntaryExit, "SignedVoluntaryExit" SignedVoluntaryExit, "Withdrawal" Withdrawal,
        "BLSToExecutionChange" BlsToExecutionChange, "SignedBLSToExecutionChange" SignedBlsToExecutionChange,
        "Fork" Fork, "Validator" Validator, "HistoricalSummary" state::HistoricalSummary,
        "DepositRequest" DepositRequest, "WithdrawalRequest" WithdrawalRequest,
        "ConsolidationRequest" ConsolidationRequest, "PendingDeposit" PendingDeposit,
        "PendingPartialWithdrawal" PendingPartialWithdrawal, "PendingConsolidation" PendingConsolidation,
        "SyncAggregate" SyncAggregate<E>, "SyncCommittee" SyncCommittee<E>,);
    shared.or_else(|| match fork {
        "deneb" => table!((fork, name), E;
            "Attestation" AttestationBase<E>, "IndexedAttestation" IndexedAttestationBase<E>,
            "AttesterSlashing" AttesterSlashingBase<E>, "ExecutionPayload" ExecutionPayloadDeneb<E>,
            "ExecutionPayloadHeader" ExecutionPayloadHeaderDeneb<E>, "BeaconBlockBody" BeaconBlockBodyDeneb<E>,
            "BeaconBlock" BeaconBlockDeneb<E>, "SignedBeaconBlock" SignedBeaconBlockDeneb<E>,
            "BeaconState" BeaconStateDeneb<E>,),
        "electra" => table!((fork, name), E;
            "Attestation" AttestationElectra<E>, "IndexedAttestation" IndexedAttestationElectra<E>,
            "AttesterSlashing" AttesterSlashingElectra<E>, "ExecutionRequests" ExecutionRequestsElectra<E>,
            "ExecutionPayload" ExecutionPayloadElectra<E>, "ExecutionPayloadHeader" ExecutionPayloadHeaderElectra<E>,
            "BeaconBlockBody" BeaconBlockBodyElectra<E>, "BeaconBlock" BeaconBlockElectra<E>,
            "SignedBeaconBlock" SignedBeaconBlockElectra<E>, "BeaconState" BeaconStateElectra<E>,),
        "fulu" => table!((fork, name), E;
            "Attestation" AttestationElectra<E>, "IndexedAttestation" IndexedAttestationElectra<E>,
            "AttesterSlashing" AttesterSlashingElectra<E>, "ExecutionRequests" ExecutionRequestsElectra<E>,
            "ExecutionPayload" ExecutionPayloadFulu<E>, "ExecutionPayloadHeader" ExecutionPayloadHeaderFulu<E>,
            "BeaconBlockBody" BeaconBlockBodyFulu<E>, "BeaconBlock" BeaconBlockFulu<E>,
            "SignedBeaconBlock" SignedBeaconBlockFulu<E>, "BeaconState" BeaconStateFulu<E>,),
        "gloas" => table!((fork, name), E;
            "Attestation" AttestationGloas<E>, "IndexedAttestation" IndexedAttestationGloas<E>,
            "AttesterSlashing" AttesterSlashingGloas<E>, "ExecutionRequests" ExecutionRequestsGloas<E>,
            "ExecutionPayload" ExecutionPayloadGloas<E>, "ExecutionPayloadBid" ExecutionPayloadBidGloas<E>,
            "SignedExecutionPayloadBid" SignedExecutionPayloadBidGloas<E>,
            "ExecutionPayloadEnvelope" ExecutionPayloadEnvelope<E>,
            "SignedExecutionPayloadEnvelope" SignedExecutionPayloadEnvelope<E>,
            "PayloadAttestation" PayloadAttestation<E>, "PayloadAttestationData" PayloadAttestationData,
            "Builder" Builder, "BuilderPendingPayment" BuilderPendingPayment,
            "BuilderPendingWithdrawal" BuilderPendingWithdrawal, "BuilderDepositRequest" BuilderDepositRequest,
            "BuilderExitRequest" BuilderExitRequest, "BeaconBlockBody" BeaconBlockBodyGloas<E>,
            "BeaconBlock" BeaconBlockGloas<E>, "SignedBeaconBlock" SignedBeaconBlockGloas<E>,
            "BeaconState" BeaconStateGloas<E>,),
        _ => None,
    })
}

fn runner(preset: &str, fork: &str, name: &str) -> Option<(Run, Time)> {
    match preset {
        "mainnet" => lookup::<MainnetEthSpec>(fork, name),
        _ => lookup::<MinimalEthSpec>(fork, name),
    }
}

fn read(path: &Path) -> Vec<u8> {
    let raw = std::fs::read(path).expect("input");
    if path.extension().is_some_and(|e| e == "ssz_snappy") {
        snap::raw::Decoder::new().decompress_vec(&raw).expect("snappy")
    } else {
        raw
    }
}

struct Case {
    label: String,
    path: PathBuf,
    run: Run,
}

fn cases(root: &Path) -> Vec<Case> {
    let mut out = vec![];
    let dirs = |p: &Path| -> Vec<PathBuf> {
        let mut v: Vec<_> = std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect();
        v.sort();
        v
    };
    for preset in ["mainnet", "minimal"] {
        for fork in ["deneb", "electra", "fulu", "gloas"] {
            for ty in dirs(&root.join(preset).join(fork).join("ssz_static")) {
                let name = ty.file_name().unwrap().to_string_lossy().into_owned();
                let Some((run, _)) = runner(preset, fork, &name) else { continue };
                for suite in dirs(&ty) {
                    for case in dirs(&suite) {
                        let label = format!("{preset}/{fork}/{name}");
                        out.push(Case { label, path: case.join("serialized.ssz_snappy"), run });
                    }
                }
            }
        }
    }
    out
}

const FEATURES: [&str; 9] = ["flip", "byte", "offset", "truncate", "extend", "insert", "delete", "splice", "tail"];

fn mutate(rng: &mut StdRng, bytes: &mut Vec<u8>, other: &[u8], on: &[bool]) {
    for _ in 0..rng.random_range(1..4) {
        let Some(k) = (0..FEATURES.len()).filter(|k| on[*k]).nth(rng.random_range(0..FEATURES.len())) else { continue };
        // Half of the positions are in the first 600 bytes, where the offsets are.
        let near = if rng.random() { bytes.len().min(600) } else { bytes.len() };
        let at = if near == 0 { 0 } else { rng.random_range(0..near) };
        let n = rng.random_range(1..9).min(bytes.len() - at);
        match FEATURES[k] {
            _ if bytes.is_empty() => bytes.push(rng.random()),
            "flip" => bytes[at] ^= 1 << rng.random_range(0..8),
            "byte" => bytes[at] = [0, 1, 2, 0x7f, 0x80, 0xff][rng.random_range(0..6)],
            "offset" if at + 4 <= bytes.len() => {
                let old = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
                let new = match rng.random_range(0..5) {
                    0 => old.wrapping_add(1),
                    1 => old.wrapping_sub(1),
                    2 => old.wrapping_add(4),
                    3 => old.wrapping_sub(4),
                    _ => bytes.len() as u32,
                };
                bytes[at..at + 4].copy_from_slice(&new.to_le_bytes());
            }
            "offset" => {}
            "truncate" => bytes.truncate(bytes.len() - n),
            "extend" => bytes.extend((0..n).map(|_| if rng.random() { 0 } else { rng.random() })),
            "insert" => drop(bytes.splice(at..at, (0..n).map(|_| rng.random()).collect::<Vec<u8>>())),
            "delete" => drop(bytes.drain(at..at + n)),
            "splice" if !other.is_empty() => {
                let from = rng.random_range(0..other.len());
                let n = rng.random_range(1..200).min(other.len() - from).min(bytes.len() - at);
                bytes[at..at + n].copy_from_slice(&other[from..from + n]);
            }
            "splice" => {}
            // The last byte holds a bit list's marker, when one ends the value.
            _ => *bytes.last_mut().unwrap() = [0, 1, 0x80, 0xff][rng.random_range(0..4)],
        }
    }
}

fn fuzz(root: &Path, seconds: u64, seed: u64) {
    let cases = cases(root);
    let mut rng = StdRng::seed_from_u64(seed);
    let mut valid = 0;
    for case in &cases {
        assert!((case.run)(&read(&case.path)), "{} refused", case.path.display());
        valid += 1;
    }
    println!("{valid} unmodified vectors agree");
    let mut seen: std::collections::BTreeMap<&str, (u64, u64)> = Default::default();
    let start = Instant::now();
    while start.elapsed().as_secs() < seconds {
        let case = &cases[rng.random_range(0..cases.len())];
        let base = read(&case.path);
        let other = read(&cases[rng.random_range(0..cases.len())].path);
        for _ in 0..if base.len() > 100_000 { 4 } else { 100 } {
            // Swarm testing: each test draws from its own half of the features.
            let on: Vec<bool> = FEATURES.iter().map(|_| rng.random()).collect();
            let mut bytes = base.clone();
            mutate(&mut rng, &mut bytes, &other, &on);
            let ok = catch_unwind(AssertUnwindSafe(|| (case.run)(&bytes))).unwrap_or_else(|_| {
                std::fs::write("/tmp/fuzz-failure.ssz", &bytes).unwrap();
                let on: Vec<_> = FEATURES.iter().zip(&on).filter(|x| *x.1).map(|x| x.0).collect();
                panic!("{} from {}, seed {seed}, features {on:?}: /tmp/fuzz-failure.ssz", case.label, case.path.display())
            });
            let count = seen.entry(&case.label).or_default();
            if ok { count.0 += 1 } else { count.1 += 1 }
        }
    }
    for (label, (accepted, refused)) in &seen {
        println!("{label}: {accepted} accepted, {refused} refused");
    }
    let (a, r) = seen.values().fold((0, 0), |t, c| (t.0 + c.0, t.1 + c.1));
    println!("seed {seed}: {} mutated inputs over {} types agree: {a} accepted by both, {r} refused by both", a + r, seen.len());
}

/// Lighthouse hashes one pair at a time; ours has that, and a path that hashes a tree's pairs in batches.
fn hash() {
    use rattle_ssz::hashing::{PairHash, Sha256};
    const N: usize = 1 << 16;
    let bytes: Vec<u8> = (0..N * 32).map(|i| (i * 7 + i / 251) as u8).collect();
    let nodes: Vec<[u8; 32]> = bytes.chunks(32).map(|c| c.try_into().unwrap()).collect();
    let each = |f: &dyn Fn(&[u8; 32], &[u8; 32]) -> [u8; 32]| {
        median(|| {
            let start = Instant::now();
            nodes.chunks(2).for_each(|p| drop(black_box(f(&p[0], &p[1]))));
            start.elapsed()
        }) * 1e3 / (N / 2) as f64
    };
    println!("ethereum_hashing, one pair: {:.0} ns", each(&|a, b| ethereum_hashing::hash32_concat(a, b)));
    println!("rattle-ssz, one pair: {:.0} ns", each(&|a, b| Sha256.pair(*a, *b)));
    let schema = rattle_ssz::Schema::Vector(Box::new(rattle_ssz::Schema::ByteVector(32)), N);
    let packed = schema.unpack(&bytes).unwrap();
    let batched = median(|| {
        let start = Instant::now();
        black_box(packed.hash_tree_root());
        start.elapsed()
    });
    println!("rattle-ssz, a tree in batches: {:.0} ns", batched * 1e3 / (N - 1) as f64);
}

/// Decode, encode and root of one of our structs.
macro_rules! native {
    ($t:ty, $bytes:expr) => {{
        let bytes: &[u8] = $bytes;
        let value = <$t>::ssz_decode(bytes, false).unwrap();
        let time = |f: &dyn Fn()| median(|| { let start = Instant::now(); f(); start.elapsed() });
        let decode = median(|| {
            let start = Instant::now();
            let v = black_box(<$t>::ssz_decode(black_box(bytes), false));
            let took = start.elapsed();
            drop(v);
            took
        });
        let encode = time(&|| drop(black_box(value.ssz_encode(false))));
        let root = time(&|| drop(black_box(value.hash_tree_root(false))));
        println!("{} bytes: decode {decode:.1} us, encode {encode:.1} us, root {root:.1} us", bytes.len());
    }};
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["fuzz", root, seconds, seed] => fuzz(Path::new(root), seconds.parse().unwrap(), seed.parse().unwrap()),
        ["lists", seconds, seed] => lists::fuzz(seconds.parse().unwrap(), seed.parse().unwrap()),
        ["cost"] => lists::cost(),
        ["hash"] => hash(),
        ["native", "block", file] => native!(rattle_ssz::structs::fulu::SignedBeaconBlock, &read(Path::new(file))),
        ["native", _, file] => native!(rattle_ssz::structs::fulu::BeaconState, &read(Path::new(file))),
        ["time", ty, file] => {
            let mut parts = ty.split('/');
            let mut next = || parts.next().expect("preset/fork/Type");
            let (_, time) = runner(next(), next(), next()).expect("a type we cover");
            time(&read(Path::new(file)));
        }
        _ => panic!("compare fuzz VECTORS SECONDS SEED | compare lists SECONDS SEED | compare cost | compare hash | compare native block|state FILE | compare time preset/fork/Type FILE"),
    }
}
