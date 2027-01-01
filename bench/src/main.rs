use ssz::{Packed, Root, Schema, Value, deneb, forks};
use ssz::expr::{deneb_block, deneb_constants};
use ssz::preset::Preset;
use ssz::structs::deneb::{BeaconState, SignedBeaconBlock};
use std::hint::black_box;
use std::time::Instant;

fn root(value: &Packed<'_>, block: bool) -> Root {
    if block {
        // The suite commits to the message, not the outer signature.
        return value.variable(0).unwrap().hash_tree_root();
    }
    value.hash_tree_root()
}

/// The typed path's root: for blocks, the message's root, as `root` does.
fn typed_root(schema: &Schema, value: &Value, block: bool) -> Root {
    if block {
        let (Schema::Container(fields), Value::Sequence(items)) = (schema, value) else { panic!("block shape") };
        return fields[0].hash_tree_root(&items[0]).unwrap();
    }
    schema.hash_tree_root(value).unwrap()
}

fn measure<T, F: FnMut() -> T>(name: &str, mut run: F) -> T {
    let mut count = 1u64;
    loop {
        let start = Instant::now();
        let mut last = black_box(run());
        for _ in 1..count {
            last = black_box(run());
        }
        let nanos = start.elapsed().as_nanos() as u64;
        if nanos >= 1_000_000_000 {
            println!("{} {} {} ns/op", name, count, nanos / count);
            return last;
        }
        count *= 2;
    }
}

/// The median of 40 calls, each timed alone. `before` runs ahead of every call, and it and the drop of a result are
/// off the clock.
fn measure_alone<T, B: FnMut(), F: FnMut() -> T>(name: &str, mut before: B, mut run: F) -> T {
    let mut times: Vec<u64> = Vec::new();
    let mut last = None;
    for call in 0..40 {
        before();
        let start = Instant::now();
        let result = black_box(run());
        times.push(start.elapsed().as_nanos() as u64);
        if call == 39 {
            last = Some(result);
        }
    }
    times.sort();
    println!("{} 40 {} ns/op", name, times[20]);
    last.unwrap()
}

// BeaconState field names, in order, from consensus-specs v1.7.0, the Gloas
// layout src/forks.rt was generated from. Electra and Fulu extend Deneb.
const DENEB_STATE: [&str; 28] = [
    "genesis_time", "genesis_validators_root", "slot", "fork", "latest_block_header", "block_roots",
    "state_roots", "historical_roots", "eth1_data", "eth1_data_votes", "eth1_deposit_index", "validators",
    "balances", "randao_mixes", "slashings", "previous_epoch_participation", "current_epoch_participation",
    "justification_bits", "previous_justified_checkpoint", "current_justified_checkpoint",
    "finalized_checkpoint", "inactivity_scores", "current_sync_committee", "next_sync_committee",
    "latest_execution_payload_header", "next_withdrawal_index", "next_withdrawal_validator_index",
    "historical_summaries",
];
const ELECTRA_ADDED: [&str; 9] = [
    "deposit_requests_start_index", "deposit_balance_to_consume", "exit_balance_to_consume",
    "earliest_exit_epoch", "consolidation_balance_to_consume", "earliest_consolidation_epoch",
    "pending_deposits", "pending_partial_withdrawals", "pending_consolidations",
];
const GLOAS_ADDED: [&str; 8] = [
    "builders", "next_withdrawal_builder_index", "execution_payload_availability", "builder_pending_payments",
    "builder_pending_withdrawals", "latest_execution_payload_bid", "payload_expected_withdrawals", "ptc_window",
];

fn state_names(fork: &str) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = DENEB_STATE.to_vec();
    if fork == "deneb" {
        return names;
    }
    names.extend_from_slice(&ELECTRA_ADDED);
    if fork == "electra" {
        return names;
    }
    names.push("proposer_lookahead");
    if fork == "fulu" {
        return names;
    }
    // Gloas replaces the payload header with the last payload's block hash.
    names[24] = "latest_block_hash";
    names.extend_from_slice(&GLOAS_ADDED);
    names
}

/// The benchmark's Deneb mainnet state carried into `fork`: fields matched by
/// name keep their value, new fields take their default.
fn fork_state(fork: &str, deneb_bytes: &[u8]) -> (Schema, Vec<u8>) {
    let schema = match fork {
        "deneb" => deneb::state(false),
        "electra" => forks::electra_beacon_state(false),
        "fulu" => forks::fulu_beacon_state(false),
        "gloas" => forks::gloas_beacon_state(false),
        _ => panic!("unknown fork"),
    };
    let mut value = deneb::state(false).decode(deneb_bytes).unwrap();
    let Value::Sequence(old) = &mut value else { panic!("state shape") };
    // Gloas's state is a progressive container.
    let container = if let Schema::Progressive(inner, _) = &schema { &**inner } else { &schema };
    let Schema::Container(fields) = container else { panic!("state schema") };
    let names = state_names(fork);
    assert_eq!(names.len(), fields.len());
    let mut items = Vec::new();
    let mut defaulted = Vec::new();
    for (name, field) in names.iter().zip(fields.iter()) {
        match DENEB_STATE.iter().position(|n| n == name) {
            Some(i) => items.push(match (std::mem::replace(&mut old[i], Value::None), field) {
                // Gloas's participation flags are a list of uint8, not of bytes.
                (Value::Bytes(b), Schema::Progressive(inner, _)) if matches!(&**inner, Schema::List(..)) => {
                    Value::Sequence(b.into_iter().map(Value::Uint8).collect())
                }
                (v, _) => v,
            }),
            None => {
                items.push(field.default_value().unwrap());
                defaulted.push(*name);
            }
        }
    }
    let bytes = schema.encode(&Value::Sequence(items)).unwrap();
    println!("fork-{} defaulted {:?}", fork, defaulted);
    (schema, bytes)
}

/// The minimal Deneb block of consensus-specs before v1.6.0, which held 32 blob commitments: the schema of the
/// block-minimal fixture, built from that preset's constants. `deneb::block(true)` holds v1.7.0's 4096.
fn old_minimal_block() -> Schema {
    let mut constants = deneb_constants();
    let sizes: [(&str, u64); 14] = [
        ("MAX_VALIDATORS_PER_COMMITTEE", 2048), ("BYTES_PER_LOGS_BLOOM", 256), ("MAX_EXTRA_DATA_BYTES", 32),
        ("MAX_BYTES_PER_TRANSACTION", 1 << 30), ("MAX_TRANSACTIONS_PER_PAYLOAD", 1 << 20),
        ("MAX_WITHDRAWALS_PER_PAYLOAD", 4), ("SYNC_COMMITTEE_SIZE", 32), ("MAX_PROPOSER_SLASHINGS", 16),
        ("MAX_ATTESTER_SLASHINGS", 2), ("MAX_ATTESTATIONS", 128), ("MAX_DEPOSITS", 16), ("MAX_VOLUNTARY_EXITS", 16),
        ("MAX_BLS_TO_EXECUTION_CHANGES", 16), ("MAX_BLOB_COMMITMENTS_PER_BLOCK", 32),
    ];
    for (name, value) in sizes {
        constants.push((name.as_bytes().to_vec(), value));
    }
    deneb_block().resolve(&constants).unwrap()
}

/// Swarm fuzz of the Fulu block view against `Schema::decode` and the struct decode: each mutation kind is
/// in a run's set with probability 1/2, and every mismatch is logged with the set.
fn view_fuzz(schema: &Schema, input: &[u8], runs: u64) {
    use ssz::borrowed::fulu::BeaconBlockView;
    use ssz::structs::fulu;
    let mut seed = 0x9e3779b97f4a7c15u64;
    let mut next = move || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed };
    let kinds = ["flip", "offset", "truncate", "extend", "nudge", "zero", "two", "swap"];
    let (mut fails, mut struct_kind_diff, mut accepted) = (0u64, 0u64, 0u64);
    for run in 0..runs {
        let set: Vec<&str> = kinds.iter().copied().filter(|_| next() & 1 == 1).collect();
        let mut b = input.to_vec();
        let steps = 1 + next() % 3;
        for _ in 0..steps {
            for &k in &set {
                if b.len() < 8 { break; }
                let at = (next() as usize) % (b.len() - 4);
                match k {
                    "flip" => b[at] ^= 1 << (next() % 8),
                    "offset" => { let v = (next() % (b.len() as u64 + 16)) as u32; b[at..at + 4].copy_from_slice(&v.to_le_bytes()); }
                    "truncate" => { let n = b.len() - (next() as usize % 64).min(b.len() - 1); b.truncate(n); }
                    "extend" => { for _ in 0..(1 + next() % 8) { b.push(next() as u8); } }
                    "nudge" => { let v = u32::from_le_bytes(b[at..at + 4].try_into().unwrap()).wrapping_add((next() % 9) as u32).wrapping_sub(4); b[at..at + 4].copy_from_slice(&v.to_le_bytes()); }
                    "zero" => { let n = (next() % 16) as usize; let end = (at + n).min(b.len()); for x in &mut b[at..end] { *x = 0; } }
                    "two" => b[at] = 2,
                    _ => { let o = (next() as usize) % (b.len() - 4); let (x, y) = (b[at..at + 4].to_vec(), b[o..o + 4].to_vec()); b[at..at + 4].copy_from_slice(&y); b[o..o + 4].copy_from_slice(&x); }
                }
            }
        }
        let v = BeaconBlockView::check(&b, false);
        let d = schema.decode(&b);
        let st = fulu::BeaconBlock::ssz_decode(&b, false);
        let vk = format!("{:?}", v.as_ref().err());
        let dk = format!("{:?}", d.as_ref().err());
        if vk != dk || v.is_ok() != st.is_ok() {
            fails += 1;
            if fails <= 10 { println!("MISMATCH run {run} set {set:?}: view {vk} decode {dk} struct {:?}", st.as_ref().err()); }
        }
        if format!("{:?}", st.as_ref().err()) != dk { struct_kind_diff += 1; }
        if let (Ok(v), Ok(s)) = (&v, &st) {
            accepted += 1;
            if v.to_struct() != *s || v.slot() != s.slot || v.body().execution_payload().transactions().len() != s.body.execution_payload.transactions.len() {
                fails += 1;
                println!("FIELD MISMATCH run {run} set {set:?}");
            }
        }
    }
    println!("ViewFuzz {runs} runs, {accepted} accepted, {fails} mismatches, {struct_kind_diff} where the struct decode's error differs from decode's");
}

/// The mainnet and the minimal fixture in turn, in one loop: one iteration does both. The structs hold no block of the
/// minimal fixture, whose blob limit is older than theirs.
fn two_presets(dir: &str, block: bool, op: &str) {
    let name = if block { "block" } else { "state" };
    let read = |p: &str| std::fs::read(format!("{}/{}-{}.ssz", dir, name, p)).unwrap();
    let (a, b) = (read("mainnet"), read("minimal"));
    let (sa, sb) = if block { (deneb::block(false), old_minimal_block()) } else { (deneb::state(false), deneb::state(true)) };
    let (pa, pb) = (sa.unpack(&a).unwrap(), sb.unpack(&b).unwrap());
    let roots = (root(&pa, block), root(&pb, block));
    let hex = |r: &Root| r.iter().map(|b| format!("{:02x}", b)).collect::<String>();
    for (p, r) in [("mainnet", &roots.0), ("minimal", &roots.1)] {
        assert!(std::fs::read_to_string(format!("{}/{}-{}-meta.json", dir, name, p)).unwrap().contains(&hex(r)));
    }
    let structs = std::env::var("SSZ_STRUCTS").is_ok();
    println!("two-{}s validated {} bytes", name, a.len() + b.len());
    if structs {
        assert!(!block);
        let both = || (BeaconState::ssz_decode(black_box(&a), false).unwrap(), BeaconState::ssz_decode(black_box(&b), true).unwrap());
        let v = both();
        match op {
            "Unmarshal" => assert_eq!(measure(op, both), v),
            "Marshal" => assert_eq!(measure(op, || (black_box(&v.0).ssz_encode(false).unwrap(), black_box(&v.1).ssz_encode(true).unwrap())), (a, b)),
            "HashTreeRoot" => assert_eq!(measure(op, || (black_box(&v.0).hash_tree_root(false).unwrap(), black_box(&v.1).hash_tree_root(true).unwrap())), roots),
            _ => panic!("unknown operation"),
        }
        return;
    }
    match op {
        "Unmarshal" => {
            let r = measure(op, || (sa.unpack(black_box(&a)).unwrap(), sb.unpack(black_box(&b)).unwrap()));
            assert_eq!((root(&r.0, block), root(&r.1, block)), roots);
        }
        "Marshal" => assert_eq!(measure(op, || (black_box(&pa).encode(), black_box(&pb).encode())), (a, b)),
        "HashTreeRoot" => assert_eq!(measure(op, || (root(black_box(&pa), block), root(black_box(&pb), block))), roots),
        // From a table of constants to the schema: what a new preset costs once.
        "PresetSchema" => {
            let mut table = deneb_constants();
            let text = std::fs::read(std::env::var("PRESET").unwrap()).unwrap();
            assert_eq!(ssz::expr::load_preset(&text, &mut table), 0);
            let shape = if block { deneb_block() } else { ssz::expr::deneb_state() };
            let schema = measure(op, || shape.resolve(black_box(&table)).unwrap());
            assert_eq!(root(&schema.unpack(&b).unwrap(), block), roots.1);
        }
        _ => panic!("unknown operation"),
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap();
    let case = args.next().unwrap();
    let hex = args.next().unwrap();
    let mut expected = [0u8; 32];
    assert_eq!(hex.len(), 64);
    for i in 0..32 {
        expected[i] = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap();
    }
    if let "two-blocks" | "two-states" = case.as_str() {
        return two_presets(&dir, case == "two-blocks", &args.next().unwrap());
    }
    let (schema, block, input) = match case.as_str() {
        "block-mainnet" | "block-minimal" | "state-mainnet" | "state-minimal" => {
            let input = std::fs::read(format!("{}/{}.ssz", dir, case)).unwrap();
            let (schema, block) = match case.as_str() {
                "block-mainnet" => (deneb::block(false), true),
                "block-minimal" => (old_minimal_block(), true),
                "state-mainnet" => (deneb::state(false), false),
                _ => (deneb::state(true), false),
            };
            (schema, block, input)
        }
        // Held-out inputs: consensus-specs' Electra mainnet ssz_static random cases, never seen while tuning.
        // Fulu and Gloas: the same suite's random cases for the later forks.
        c if ["electra-", "fulu-", "gloas-"].iter().any(|f| c.starts_with(f)) && (c.contains("-block-") || c.contains("-state-")) => {
            let input = std::fs::read(format!("{}/{}.ssz", dir, case)).unwrap();
            let schema = match (c.split('-').next().unwrap(), c.contains("-block-")) {
                ("electra", true) => forks::electra_beacon_block(false),
                ("electra", false) => forks::electra_beacon_state(false),
                ("fulu", true) => forks::fulu_beacon_block(false),
                ("fulu", false) => forks::fulu_beacon_state(false),
                ("gloas", true) => forks::gloas_beacon_block(false),
                _ => forks::gloas_beacon_state(false),
            };
            (schema, false, input)
        }
        // fork-<name>: the Deneb mainnet state carried into that fork. Only
        // fork-deneb has the fixture's root; the others check the packed root
        // against the recursive one.
        _ => {
            let fork = case.strip_prefix("fork-").expect("unknown case");
            let deneb_bytes = std::fs::read(format!("{}/state-mainnet.ssz", dir)).unwrap();
            let (schema, bytes) = fork_state(fork, &deneb_bytes);
            if fork != "deneb" {
                expected = schema.hash_tree_root(&schema.decode(&bytes).unwrap()).unwrap();
            }
            (schema, false, bytes)
        }
    };
    // SSZ_DUMP=path writes the input, such as a fork-<name> state, for another library to read.
    if let Ok(path) = std::env::var("SSZ_DUMP") {
        std::fs::write(path, &input).unwrap();
    }
    let packed = schema.unpack(&input).unwrap();
    assert_eq!(packed.encode(), input);
    assert_eq!(root(&packed, block), expected);
    let value = schema.decode(&input).unwrap();
    assert_eq!(schema.encode(&value).unwrap(), input);
    assert_eq!(typed_root(&schema, &value, block), expected);
    println!("{} validated {} bytes", case, input.len());
    let minimal = case.ends_with("-minimal");
    // SSZ_STRUCTS=1 runs the native structs under the suite's names, so ab.py can pair them with a competitor.
    let structs = std::env::var("SSZ_STRUCTS").is_ok();
    // SSZ_WITH=1 runs their methods that take a `Preset`: the known one, or block-minimal's own.
    let with = std::env::var("SSZ_WITH").is_ok();
    let preset = if case == "block-minimal" { Preset::load(b"MAX_BLOB_COMMITMENTS_PER_BLOCK: 32", &Preset::MINIMAL).unwrap() } else { *Preset::known(minimal) };
    let preset = black_box(preset);
    let operation = args.next().map(|o| match (structs, o.as_str()) {
        (true, "Unmarshal") => "StructUnmarshal".to_string(),
        (true, "UnmarshalReader") => "StructUnmarshalReader".to_string(),
        (true, "MarshalWriter") => "StructMarshalWriter".to_string(),
        (true, "Marshal") => "StructMarshal".to_string(),
        (true, "HashTreeRoot") => "StructHashTreeRoot".to_string(),
        // Decode and encode, each call alone: with no root, or right after the root of another copy.
        (true, "UnmarshalNoRoot" | "UnmarshalAfterRoot" | "MarshalNoRoot" | "MarshalAfterRoot") => format!("Struct{}", o),
        _ => o,
    });
    // Decode a fresh copy and root it, as a client does between two calls.
    macro_rules! root_copy {
        ($t:ty, $root_of:expr) => {{
            let copy = <$t>::ssz_decode(black_box(&input), minimal).unwrap();
            black_box($root_of(&copy));
        }};
    }
    // The native structs agree with the fixture: they read it, write it back and root it; then the struct operation.
    // $f: the view's field list. Received bytes to root, two ways: checked in place and hashed from the bytes where
    // they lie (ViewRoot), or decoded into the struct and hashed (DecodeRoot).
    macro_rules! structs_case {
        ($t:ty, $f:ty, $root:expr, $with:expr) => {{
            if with {
                let root_of = $with;
                let v = <$t>::ssz_decode_with(&input, &preset).unwrap();
                assert_eq!(v.ssz_encode_with(&preset).unwrap(), input);
                assert_eq!(root_of(&v), expected);
                match operation.as_deref() {
                    Some("StructUnmarshal") => {
                        let r = measure("Unmarshal", || <$t>::ssz_decode_with(black_box(&input), &preset).unwrap());
                        assert_eq!(root_of(&r), expected);
                    }
                    Some("StructMarshal") => {
                        let r = measure("Marshal", || black_box(&v).ssz_encode_with(&preset).unwrap());
                        assert_eq!(r, input);
                    }
                    Some("StructHashTreeRoot") => {
                        let r = measure("HashTreeRoot", || root_of(black_box(&v)));
                        assert_eq!(r, expected);
                    }
                    o => panic!("no {:?} with a preset", o),
                }
                return;
            }
            let root_of = $root;
            let v = <$t>::ssz_decode(&input, minimal).unwrap();
            assert_eq!(v.ssz_encode(minimal).unwrap(), input);
            assert_eq!(root_of(&v), expected);
            println!("{} structs validated", case);
            match operation.as_deref() {
                Some("StructUnmarshal") => {
                    let r = measure("Unmarshal", || <$t>::ssz_decode(black_box(&input), minimal).unwrap());
                    assert_eq!(root_of(&r), expected);
                }
                Some("StructMarshal") => {
                    let r = measure("Marshal", || black_box(&v).ssz_encode(minimal).unwrap());
                    assert_eq!(r, input);
                }
                // To a buffer that every write reuses, and from a source of known length, as in dynamic-ssz's main.go.
                Some("StructMarshalWriter") => {
                    let mut all: Vec<u8> = Vec::with_capacity(input.len());
                    let sent = measure("MarshalWriter", || {
                        all.clear();
                        black_box(&v).ssz_write_to(minimal, &mut all).unwrap();
                        black_box(&all).len()
                    });
                    assert_eq!(sent, input.len());
                    assert_eq!(all, input);
                }
                Some("StructUnmarshalReader") => {
                    let r = measure("UnmarshalReader", || <$t>::ssz_read_from(&mut black_box(&input[..]), input.len(), minimal).unwrap());
                    assert_eq!(r, v);
                }
                Some("ViewCheck") => {
                    let r = measure("ViewCheck", || ssz::borrowed::View::<$f>::check(black_box(&input), minimal).is_ok());
                    assert!(r);
                }
                Some("DecodeRoot") => {
                    let r = measure("DecodeRoot", || root_of(&<$t>::ssz_decode(black_box(&input), minimal).unwrap()));
                    assert_eq!(r, expected);
                }
                Some("ViewRoot") => {
                    let r = measure("ViewRoot", || ssz::borrowed::View::<$f>::check(black_box(&input), minimal).unwrap().hash_tree_root());
                    assert_eq!(r, expected);
                }
                Some("StructHashTreeRoot") => {
                    let r = measure("HashTreeRoot", || root_of(black_box(&v)));
                    assert_eq!(r, expected);
                }
                Some(o @ ("StructUnmarshalNoRoot" | "StructUnmarshalAfterRoot")) => {
                    let after = o == "StructUnmarshalAfterRoot";
                    let r = measure_alone(&o[6..], || if after { root_copy!($t, root_of) }, || <$t>::ssz_decode(black_box(&input), minimal).unwrap());
                    assert_eq!(r.ssz_encode(minimal).unwrap(), input);
                    assert_eq!(root_of(&r), expected);
                }
                Some(o @ ("StructMarshalNoRoot" | "StructMarshalAfterRoot")) => {
                    let after = o == "StructMarshalAfterRoot";
                    let r = measure_alone(&o[6..], || if after { root_copy!($t, root_of) }, || black_box(&v).ssz_encode(minimal).unwrap());
                    assert_eq!(r, input);
                }
                _ => {}
            }
        }};
    }
    use ssz::structs::{electra, fulu, gloas};
    if case.starts_with("fulu-block") {
        let v = ssz::borrowed::fulu::BeaconBlockView::check(&input, minimal).unwrap();
        let s = fulu::BeaconBlock::ssz_decode(&input, minimal).unwrap();
        assert_eq!(v.to_struct(), s);
        assert_eq!(v.slot(), s.slot);
        let p = v.body().execution_payload();
        assert_eq!(p.transactions().len(), s.body.execution_payload.transactions.len());
        for (i, t) in s.body.execution_payload.transactions.iter().enumerate() { assert_eq!(p.transactions().get(i).unwrap().as_bytes(), &t.0[..]); }
        assert_eq!(p.withdrawals().len(), s.body.execution_payload.withdrawals.len());
        assert_eq!(v.body().attestations().len(), s.body.attestations.len());
        println!("{} views validated", case);
    }
    let fork = case.strip_prefix("fork-").unwrap_or(case.split('-').next().unwrap());
    let kind = if case.starts_with("block-") || case.starts_with("state-") { "deneb" } else { fork };
    match (kind, case.contains("block-")) {
        // The native struct is v1.7.0's block, whose tree is deeper: this fixture runs on its run-time schema only.
        ("deneb", true) if minimal && !with => assert!(
            !operation.as_deref().is_some_and(|o| o.starts_with("Struct")),
            "block-minimal has the blob limit of an older preset, which the native structs don't hold"
        ),
        ("deneb", true) => structs_case!(SignedBeaconBlock, ssz::borrowed::deneb::SignedBeaconBlockFields, |b: &SignedBeaconBlock| b.message.hash_tree_root(minimal).unwrap(), |b: &SignedBeaconBlock| b.message.hash_tree_root_with(&preset).unwrap()),
        ("deneb", false) => structs_case!(BeaconState, ssz::borrowed::deneb::BeaconStateFields, |s: &BeaconState| s.hash_tree_root(minimal).unwrap(), |s: &BeaconState| s.hash_tree_root_with(&preset).unwrap()),
        ("electra", true) => structs_case!(electra::BeaconBlock, ssz::borrowed::electra::BeaconBlockFields, |b: &electra::BeaconBlock| b.hash_tree_root(minimal).unwrap(), |b: &electra::BeaconBlock| b.hash_tree_root_with(&preset).unwrap()),
        ("electra", false) => structs_case!(electra::BeaconState, ssz::borrowed::electra::BeaconStateFields, |s: &electra::BeaconState| s.hash_tree_root(minimal).unwrap(), |s: &electra::BeaconState| s.hash_tree_root_with(&preset).unwrap()),
        ("fulu", true) => structs_case!(fulu::BeaconBlock, ssz::borrowed::fulu::BeaconBlockFields, |b: &fulu::BeaconBlock| b.hash_tree_root(minimal).unwrap(), |b: &fulu::BeaconBlock| b.hash_tree_root_with(&preset).unwrap()),
        ("fulu", false) => structs_case!(fulu::BeaconState, ssz::borrowed::fulu::BeaconStateFields, |s: &fulu::BeaconState| s.hash_tree_root(minimal).unwrap(), |s: &fulu::BeaconState| s.hash_tree_root_with(&preset).unwrap()),
        ("gloas", true) => structs_case!(gloas::BeaconBlock, ssz::borrowed::gloas::BeaconBlockFields, |b: &gloas::BeaconBlock| b.hash_tree_root(minimal).unwrap(), |b: &gloas::BeaconBlock| b.hash_tree_root_with(&preset).unwrap()),
        ("gloas", false) => structs_case!(gloas::BeaconState, ssz::borrowed::gloas::BeaconStateFields, |s: &gloas::BeaconState| s.hash_tree_root(minimal).unwrap(), |s: &gloas::BeaconState| s.hash_tree_root_with(&preset).unwrap()),
        _ => {}
    }
    if let Some(operation) = operation {
        match operation.as_str() {
            "StructUnmarshal" | "StructMarshal" | "StructMarshalWriter" | "StructUnmarshalReader" | "StructHashTreeRoot" | "ViewCheck" | "ViewRoot" | "DecodeRoot" => {}
            "ViewFuzz" => view_fuzz(&schema, &input, 200_000),
            "StructUnmarshalNoRoot" | "StructUnmarshalAfterRoot" | "StructMarshalNoRoot" | "StructMarshalAfterRoot" => {}
            // Where a Deneb state's encode goes: its biggest lists, item by item, and one copy of the whole.
            "StructParts" => {
                use ssz::structs::Fixed;
                let s = BeaconState::ssz_decode(&input, minimal).unwrap();
                measure("Validators", || { let mut o = Vec::with_capacity(input.len()); for v in black_box(&s.validators) { v.write(&mut o); } o });
                measure("Balances", || { let mut o = Vec::with_capacity(input.len()); for v in black_box(&s.balances) { v.write(&mut o); } o });
                measure("Copy", || { let mut o: Vec<u8> = Vec::with_capacity(input.len()); o.extend_from_slice(black_box(&input)); o });
                measure("Encode", || black_box(&s).ssz_encode(minimal).unwrap());
            }
            "Unmarshal" => {
                let result = measure(&operation, || schema.unpack(black_box(&input)).unwrap());
                assert_eq!(root(&result, block), expected);
            }
            // How a client reads many values of one schema: it prepares the schema once, outside the loop.
            "PreparedUnmarshal" => {
                let prepared = schema.prepare().unwrap();
                let result = measure(&operation, || prepared.unpack(black_box(&input)).unwrap());
                assert_eq!(root(&result, block), expected);
            }
            "Marshal" => {
                let result = measure(&operation, || black_box(&packed).encode());
                assert_eq!(result, input);
            }
            // A packed record to a buffer that every write reuses, and from a source of known length.
            "MarshalWriter" => {
                let mut all: Vec<u8> = Vec::with_capacity(input.len());
                let sent = measure(&operation, || {
                    all.clear();
                    black_box(&packed).write_to(&mut all);
                    black_box(&all).len()
                });
                assert!(sent == input.len() && all == input);
            }
            "UnmarshalReader" => {
                let prepared = schema.prepare().unwrap();
                let result = measure(&operation, || prepared.unpack_from(&mut black_box(&input[..]), input.len()).unwrap());
                assert_eq!(root(&result, block), expected);
            }
            "HashTreeRoot" => {
                let result = measure(&operation, || root(black_box(&packed), block));
                assert_eq!(result, expected);
            }
            // The typed path: native `Value`s instead of the packed record.
            "TypedUnmarshal" => {
                let result = measure(&operation, || schema.decode(black_box(&input)).unwrap());
                assert_eq!(result, value);
            }
            "TypedMarshal" => {
                let result = measure(&operation, || schema.encode(black_box(&value)).unwrap());
                assert_eq!(result, input);
            }
            "TypedHashTreeRoot" => {
                let result = measure(&operation, || typed_root(&schema, black_box(&value), block));
                assert_eq!(result, expected);
            }
            // To a sink and from a source that take 2 KiB at a time, as dynamic-ssz's buffers do.
            "TypedMarshalWriter" => {
                let mut all = Vec::new();
                let mut encoder = schema.value_encoder(&value).unwrap();
                while encoder.write(&mut all, 2048) > 0 {}
                assert_eq!(all, input);
                let sent = measure(&operation, || {
                    let mut encoder = schema.value_encoder(black_box(&value)).unwrap();
                    let mut sink = Vec::with_capacity(2048);
                    let mut sent = 0;
                    loop {
                        sink.clear();
                        let n = encoder.write(&mut sink, 2048);
                        if n == 0 { return sent; }
                        sent += black_box(&sink).len();
                    }
                });
                assert_eq!(sent, input.len());
            }
            "TypedUnmarshalReader" => {
                let result = measure(&operation, || {
                    let mut decoder = schema.stream_decoder();
                    for chunk in black_box(&input).chunks(2048) { decoder.feed(chunk).unwrap(); }
                    decoder.finish().unwrap()
                });
                assert_eq!(result, value);
            }
            // The whole tree, and proofs from it of the generalized indices in INDICES.
            "Tree" | "Prove" | "ProveMany" | "Verify" | "VerifyMany" => {
                let indices: Vec<u64> = std::env::var("INDICES").unwrap().split(',').map(|i| i.parse().unwrap()).collect();
                let (schema, value) = match (&schema, &value) {
                    (Schema::Container(fields), Value::Sequence(items)) if block => (&fields[0], &items[0]),
                    _ => (&schema, &value),
                };
                let tree = schema.tree(value).unwrap();
                assert_eq!(tree.root(), expected);
                let one = tree.prove(indices[0]).unwrap();
                let many = tree.prove_many(&indices).unwrap();
                assert!(one.verify(indices[0], expected) && many.verify(&indices, expected));
                println!("proof {} siblings, multiproof {} helpers", one.siblings.len(), many.helpers.len());
                match operation.as_str() {
                    "Tree" => assert_eq!(measure(&operation, || schema.tree(black_box(value)).unwrap()).root(), expected),
                    "Prove" => assert!(measure(&operation, || tree.prove(black_box(indices[0])).unwrap()).verify(indices[0], expected)),
                    "ProveMany" => assert!(measure(&operation, || tree.prove_many(black_box(&indices)).unwrap()).verify(&indices, expected)),
                    "Verify" => assert!(measure(&operation, || black_box(&one).verify(indices[0], expected))),
                    _ => assert!(measure(&operation, || black_box(&many).verify(&indices, expected))),
                }
            }
            "Expand" => {
                let result = measure(&operation, || black_box(&packed).expand());
                assert_eq!(result, value);
            }
            // One block's life on a node: validate it, root it, write it back out, in one loop.
            "RoundTrip" => {
                let result = measure(&operation, || {
                    let p = schema.unpack(black_box(&input)).unwrap();
                    let r = root(&p, block);
                    (r, p.encode())
                });
                assert_eq!(result.0, expected);
                assert_eq!(result.1, input);
            }
            _ => panic!("unknown operation"),
        }
    }
}
