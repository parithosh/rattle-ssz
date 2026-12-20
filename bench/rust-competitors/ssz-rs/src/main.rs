use ethereum_consensus::deneb::{mainnet, minimal, spec};
use ssz_rs::{HashTreeRoot, SimpleSerialize};

/// ethereum-consensus's minimal block with the fixture's
/// MAX_BLOB_COMMITMENTS_PER_BLOCK of 32 in place of its 16, which is too small
/// to decode the fixture's 32 commitments.
type MinimalSignedBeaconBlock = spec::SignedBeaconBlock<
    { minimal::MAX_PROPOSER_SLASHINGS },
    { minimal::MAX_VALIDATORS_PER_COMMITTEE },
    { minimal::MAX_ATTESTER_SLASHINGS },
    { minimal::MAX_ATTESTATIONS },
    { minimal::MAX_DEPOSITS },
    { minimal::MAX_VOLUNTARY_EXITS },
    { minimal::SYNC_COMMITTEE_SIZE },
    { minimal::BYTES_PER_LOGS_BLOOM },
    { minimal::MAX_EXTRA_DATA_BYTES },
    { minimal::MAX_BYTES_PER_TRANSACTION },
    { minimal::MAX_TRANSACTIONS_PER_PAYLOAD },
    { minimal::MAX_WITHDRAWALS_PER_PAYLOAD },
    { minimal::MAX_BLS_TO_EXECUTION_CHANGES },
    32,
>;

fn encode<T: SimpleSerialize>(value: &T) -> Vec<u8> {
    ssz_rs::serialize(value).unwrap()
}

fn decode<T: SimpleSerialize>(bytes: &[u8]) -> T {
    ssz_rs::deserialize(bytes).unwrap()
}

fn root<T: HashTreeRoot>(value: &T) -> [u8; 32] {
    value.hash_tree_root().unwrap().0
}

fn main() {
    let args = harness::args();
    // ssz_rs keeps no hash cache in its values, so roots never carry over.
    match args.case.as_str() {
        "block-mainnet" => harness::run(
            &args,
            harness::library(decode::<mainnet::SignedBeaconBlock>, encode, |b| root(&b.message), false),
        ),
        "block-minimal" => harness::run(
            &args,
            harness::library(decode::<MinimalSignedBeaconBlock>, encode, |b| root(&b.message), false),
        ),
        "state-mainnet" => {
            harness::run(&args, harness::library(decode::<mainnet::BeaconState>, encode, root, false))
        }
        "state-minimal" => {
            harness::run(&args, harness::library(decode::<minimal::BeaconState>, encode, root, false))
        }
        _ => panic!("unknown case"),
    }
}
