use libssz::{SszDecode, SszEncode};
use libssz_merkle::{HashTreeRoot, Sha2Hasher};
use libssz_derive::{HashTreeRoot, SszDecode, SszEncode};
use libssz_types::SszList;
use spec_tests::types::capella::SignedBLSToExecutionChange;
use spec_tests::types::minimal::{
    Attestation, AttesterSlashing, DenebExecutionPayload, SyncAggregate,
    MAX_ATTESTATIONS, MAX_ATTESTER_SLASHINGS, MAX_BLS_TO_EXECUTION_CHANGES, MAX_DEPOSITS,
    MAX_PROPOSER_SLASHINGS, MAX_VOLUNTARY_EXITS,
};
use spec_tests::types::phase0::{Deposit, Eth1Data, ProposerSlashing, SignedVoluntaryExit};
use spec_tests::types::{deneb, electra, minimal};

// libssz's minimal Deneb block with the fixture's MAX_BLOB_COMMITMENTS_PER_BLOCK
// of 32 in place of libssz's 4096; otherwise `minimal::DenebSignedBeaconBlock`
// field for field. The limit changes the root of `blob_kzg_commitments`, not its
// encoding.

#[derive(SszEncode, SszDecode, HashTreeRoot)]
struct MinimalBeaconBlockBody {
    randao_reveal: [u8; 96],
    eth1_data: Eth1Data,
    graffiti: [u8; 32],
    proposer_slashings: SszList<ProposerSlashing, MAX_PROPOSER_SLASHINGS>,
    attester_slashings: SszList<AttesterSlashing, MAX_ATTESTER_SLASHINGS>,
    attestations: SszList<Attestation, MAX_ATTESTATIONS>,
    deposits: SszList<Deposit, MAX_DEPOSITS>,
    voluntary_exits: SszList<SignedVoluntaryExit, MAX_VOLUNTARY_EXITS>,
    sync_aggregate: SyncAggregate,
    execution_payload: DenebExecutionPayload,
    bls_to_execution_changes: SszList<SignedBLSToExecutionChange, MAX_BLS_TO_EXECUTION_CHANGES>,
    blob_kzg_commitments: SszList<[u8; 48], 32>,
}

#[derive(SszEncode, SszDecode, HashTreeRoot)]
struct MinimalBeaconBlock {
    slot: u64,
    proposer_index: u64,
    parent_root: [u8; 32],
    state_root: [u8; 32],
    body: MinimalBeaconBlockBody,
}

#[derive(SszEncode, SszDecode, HashTreeRoot)]
struct MinimalSignedBeaconBlock {
    message: MinimalBeaconBlock,
    signature: [u8; 96],
}

fn decode<T: SszDecode>(bytes: &[u8]) -> T {
    T::from_ssz_bytes(bytes).unwrap()
}

fn encode<T: SszEncode>(value: &T) -> Vec<u8> {
    value.to_ssz()
}

fn root<T: HashTreeRoot>(value: &T) -> [u8; 32] {
    value.hash_tree_root(&Sha2Hasher)
}

fn main() {
    let args = harness::args();
    // libssz values are plain structs and vectors with no hash cache.
    match args.case.as_str() {
        "block-mainnet" => harness::run(
            &args,
            harness::library(decode::<deneb::SignedBeaconBlock>, encode, |b| root(&b.message), false),
        ),
        "block-minimal" => harness::run(
            &args,
            harness::library(decode::<MinimalSignedBeaconBlock>, encode, |b| root(&b.message), false),
        ),
        "state-mainnet" => {
            harness::run(&args, harness::library(decode::<deneb::BeaconState>, encode, root, false))
        }
        "state-minimal" => {
            harness::run(&args, harness::library(decode::<minimal::DenebBeaconState>, encode, root, false))
        }
        c if c.starts_with("electra-block-") => {
            harness::run(&args, harness::library(decode::<electra::BeaconBlock>, encode, root, false))
        }
        c if c.starts_with("electra-state-") => {
            harness::run(&args, harness::library(decode::<electra::BeaconState>, encode, root, false))
        }
        _ => panic!("unknown case"),
    }
}
