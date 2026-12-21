use ssz::{Packed, Root, Schema, Value, deneb, forks};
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

// BeaconState field names, in order, from consensus-specs v1.6.1, the Gloas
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
const GLOAS_ADDED: [&str; 5] = [
    "execution_payload_availability", "builder_pending_payments", "builder_pending_withdrawals",
    "latest_block_hash", "latest_withdrawals_root",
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
    // Gloas replaces the payload header with the payload bid.
    names[24] = "latest_execution_payload_bid";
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
    let Schema::Container(fields) = &schema else { panic!("state schema") };
    let names = state_names(fork);
    assert_eq!(names.len(), fields.len());
    let mut items = Vec::new();
    let mut defaulted = Vec::new();
    for (name, field) in names.iter().zip(fields.iter()) {
        match DENEB_STATE.iter().position(|n| n == name) {
            Some(i) => items.push(std::mem::replace(&mut old[i], Value::None)),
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
    let (schema, block, input) = match case.as_str() {
        "block-mainnet" | "block-minimal" | "state-mainnet" | "state-minimal" => {
            let input = std::fs::read(format!("{}/{}.ssz", dir, case)).unwrap();
            let (schema, block) = match case.as_str() {
                "block-mainnet" => (deneb::block(false), true),
                "block-minimal" => (deneb::block(true), true),
                "state-mainnet" => (deneb::state(false), false),
                _ => (deneb::state(true), false),
            };
            (schema, block, input)
        }
        // Held-out inputs: consensus-specs' Electra mainnet ssz_static random cases, never seen while tuning.
        c if c.starts_with("electra-block-") || c.starts_with("electra-state-") => {
            let input = std::fs::read(format!("{}/{}.ssz", dir, case)).unwrap();
            let schema = if c.starts_with("electra-block-") { forks::electra_beacon_block(false) } else { forks::electra_beacon_state(false) };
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
    let packed = schema.unpack(&input).unwrap();
    assert_eq!(packed.encode(), input);
    assert_eq!(root(&packed, block), expected);
    let value = schema.decode(&input).unwrap();
    assert_eq!(schema.encode(&value).unwrap(), input);
    assert_eq!(typed_root(&schema, &value, block), expected);
    println!("{} validated {} bytes", case, input.len());
    let minimal = case.ends_with("-minimal");
    let deneb_case = matches!(case.as_str(), "block-mainnet" | "block-minimal" | "state-mainnet" | "state-minimal");
    if deneb_case {
        // The native structs agree with the fixture: they read it, write it back and root it.
        if block {
            let b = SignedBeaconBlock::ssz_decode(&input, minimal).unwrap();
            assert_eq!(b.ssz_encode(minimal).unwrap(), input);
            assert_eq!(b.message.hash_tree_root(minimal).unwrap(), expected);
        } else {
            let s = BeaconState::ssz_decode(&input, minimal).unwrap();
            assert_eq!(s.ssz_encode(minimal).unwrap(), input);
            assert_eq!(s.hash_tree_root(minimal).unwrap(), expected);
        }
        println!("{} structs validated", case);
    }
    // SSZ_STRUCTS=1 runs the native structs under the suite's names, so ab.py can pair them with a competitor.
    let structs = std::env::var("SSZ_STRUCTS").is_ok();
    let operation = args.next().map(|o| match (structs, o.as_str()) {
        (true, "Unmarshal") => "StructUnmarshal".to_string(),
        (true, "Marshal") => "StructMarshal".to_string(),
        (true, "HashTreeRoot") => "StructHashTreeRoot".to_string(),
        _ => o,
    });
    if let Some(operation) = operation {
        match operation.as_str() {
            "StructUnmarshal" if block => {
                let result = measure("Unmarshal", || SignedBeaconBlock::ssz_decode(black_box(&input), minimal).unwrap());
                assert_eq!(result.message.hash_tree_root(minimal).unwrap(), expected);
            }
            "StructUnmarshal" => {
                let result = measure("Unmarshal", || BeaconState::ssz_decode(black_box(&input), minimal).unwrap());
                assert_eq!(result.hash_tree_root(minimal).unwrap(), expected);
            }
            "StructMarshal" if block => {
                let b = SignedBeaconBlock::ssz_decode(&input, minimal).unwrap();
                let result = measure("Marshal", || black_box(&b).ssz_encode(minimal).unwrap());
                assert_eq!(result, input);
            }
            "StructMarshal" => {
                let s = BeaconState::ssz_decode(&input, minimal).unwrap();
                let result = measure("Marshal", || black_box(&s).ssz_encode(minimal).unwrap());
                assert_eq!(result, input);
            }
            "StructHashTreeRoot" if block => {
                let b = SignedBeaconBlock::ssz_decode(&input, minimal).unwrap();
                let result = measure("HashTreeRoot", || black_box(&b).message.hash_tree_root(minimal).unwrap());
                assert_eq!(result, expected);
            }
            "StructHashTreeRoot" => {
                let s = BeaconState::ssz_decode(&input, minimal).unwrap();
                let result = measure("HashTreeRoot", || black_box(&s).hash_tree_root(minimal).unwrap());
                assert_eq!(result, expected);
            }
            "Unmarshal" => {
                let result = measure(&operation, || schema.unpack(black_box(&input)).unwrap());
                assert_eq!(root(&result, block), expected);
            }
            "Marshal" => {
                let result = measure(&operation, || black_box(&packed).encode());
                assert_eq!(result, input);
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
