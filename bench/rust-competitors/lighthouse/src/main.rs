use ssz::{Decode, Encode};
use tree_hash::TreeHash;
use types::{
    BeaconStateDeneb, ChainSpec, EthSpec, EthSpecId, MainnetEthSpec, MinimalEthSpec,
    SignedBeaconBlockDeneb,
};

/// Lighthouse's minimal spec with the fixture's MAX_BLOB_COMMITMENTS_PER_BLOCK of
/// 32 in place of Lighthouse's 4096. The limit changes the root of
/// `blob_kzg_commitments`, not its encoding.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct FixtureMinimal;

macro_rules! from_minimal {
    ($($name:ident),+) => { $(type $name = <MinimalEthSpec as EthSpec>::$name;)+ };
}

impl EthSpec for FixtureMinimal {
    type MaxBlobCommitmentsPerBlock = typenum::U32;
    from_minimal!(
        MaxCommitteesPerSlot, MaxValidatorsPerSlot, SlotsPerEpoch, EpochsPerEth1VotingPeriod,
        SlotsPerHistoricalRoot, EpochsPerHistoricalVector, EpochsPerSlashingsVector,
        SyncCommitteeSize, SyncSubcommitteeSize, MaxPendingAttestations,
        SlotsPerEth1VotingPeriod, MaxWithdrawalsPerPayload, FieldElementsPerBlob, BytesPerBlob,
        KzgCommitmentInclusionProofDepth, PendingPartialWithdrawalsLimit,
        PendingConsolidationsLimit, FieldElementsPerCell, FieldElementsPerExtBlob,
        MaxCellsPerBlock, BytesPerCell, KzgCommitmentsInclusionProofDepth, CellsPerExtBlob,
        NumberOfColumns, ProposerLookaheadSlots, BuilderPendingPaymentsLimit, PTCSize,
        PtcWindowLength, MaxBuildersPerWithdrawalsSweep, JustificationBitsLength,
        SubnetBitfieldLength, SyncCommitteeSubnetCount, MaxValidatorsPerCommittee,
        GenesisEpoch, HistoricalRootsLimit, ValidatorRegistryLimit, MaxProposerSlashings,
        MaxAttesterSlashings, MaxAttestations, MaxDeposits, MaxVoluntaryExits,
        MaxBytesPerTransaction, MaxTransactionsPerPayload, BytesPerLogsBloom,
        GasLimitDenominator, MinGasLimit, MaxExtraDataBytes, MaxBlsToExecutionChanges,
        BytesPerFieldElement, PendingDepositsLimit, MaxPendingDepositsPerEpoch,
        MaxConsolidationRequestsPerPayload, MaxAttesterSlashingsElectra,
        MaxAttestationsElectra, MaxDepositRequestsPerPayload, MaxWithdrawalRequestsPerPayload,
        MaxPayloadAttestations, MaxBuilderDepositRequestsPerPayload,
        MaxBuilderExitRequestsPerPayload, InclusionListCommitteeSize
    );

    fn default_spec() -> ChainSpec {
        MinimalEthSpec::default_spec()
    }
    fn spec_name() -> EthSpecId {
        MinimalEthSpec::spec_name()
    }
    fn max_signed_aggregate_and_proof_size() -> usize {
        MinimalEthSpec::max_signed_aggregate_and_proof_size()
    }
    fn max_attester_slashing_size() -> usize {
        MinimalEthSpec::max_attester_slashing_size()
    }
    fn max_signed_execution_payload_bid_size() -> usize {
        MinimalEthSpec::max_signed_execution_payload_bid_size()
    }
    fn max_signed_execution_payload_bid_size_heze() -> usize {
        MinimalEthSpec::max_signed_execution_payload_bid_size_heze()
    }
    fn max_signed_inclusion_list_size() -> usize {
        MinimalEthSpec::max_signed_inclusion_list_size()
    }
}

fn block<E: EthSpec>(args: &harness::Args) {
    harness::run(
        args,
        harness::library(
            |bytes| SignedBeaconBlockDeneb::<E>::from_ssz_bytes(bytes).unwrap(),
            |block| block.as_ssz_bytes(),
            // The suite commits to the message, not the outer signature.
            |block| block.message.tree_hash_root().0,
            false,
        ),
    );
}

fn state<E: EthSpec>(args: &harness::Args) {
    harness::run(
        args,
        harness::library(
            |bytes| BeaconStateDeneb::<E>::from_ssz_bytes(bytes).unwrap(),
            |state| state.as_ssz_bytes(),
            |state| state.tree_hash_root().0,
            // milhouse lists memoise every node's hash inside the tree.
            true,
        ),
    );
}

fn main() {
    let args = harness::args();
    match args.case.as_str() {
        "block-mainnet" => block::<MainnetEthSpec>(&args),
        "block-minimal" => block::<FixtureMinimal>(&args),
        "state-mainnet" => state::<MainnetEthSpec>(&args),
        "state-minimal" => state::<MinimalEthSpec>(&args),
        _ => panic!("unknown case"),
    }
}
