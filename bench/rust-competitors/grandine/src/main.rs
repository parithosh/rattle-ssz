use ssz::{SszHash, SszReadDefault, SszWrite};
use types::deneb::{beacon_state::BeaconState, containers::SignedBeaconBlock};
use std::num::NonZeroU64;
use types::config::Config;
use types::phase0::primitives::Gwei;
use types::preset::{Mainnet, Minimal, Preset, PresetName};

/// Grandine's minimal preset with the fixture's MAX_BLOB_COMMITMENTS_PER_BLOCK of
/// 32 in place of Grandine's 4096. The limit changes the root of
/// `blob_kzg_commitments`, not its encoding.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Debug)]
struct FixtureMinimal;

macro_rules! from_minimal {
    (types: $($name:ident),+; consts: $($constant:ident: $ty:ty),+;) => {
        $(type $name = <Minimal as Preset>::$name;)+
        $(const $constant: $ty = <Minimal as Preset>::$constant;)+
    };
}

impl Preset for FixtureMinimal {
    type MaxBlobCommitmentsPerBlock = typenum::U32;
    from_minimal! {
        types:
        EpochsPerEth1VotingPeriod, EpochsPerHistoricalRoot, EpochsPerHistoricalVector,
        EpochsPerSlashingsVector, HistoricalRootsLimit, MaxAttestations,
        MaxAttesterSlashings, MaxCommitteesPerSlot, MaxDeposits, MaxProposerSlashings,
        MaxValidatorsPerCommittee, MaxVoluntaryExits, MinSeedLookahead, SlotsPerEpoch,
        ValidatorRegistryLimit, SyncCommitteeSize, BytesPerLogsBloom,
        MaxBytesPerTransaction, MaxExtraDataBytes, MaxTransactionsPerPayload,
        MaxBlsToExecutionChanges, MaxWithdrawalsPerPayload, FieldElementsPerBlob,
        KzgCommitmentInclusionProofDepth, MaxAttestationsElectra,
        MaxAttesterSlashingsElectra, MaxConsolidationRequestsPerPayload,
        MaxDepositRequestsPerPayload, MaxWithdrawalRequestsPerPayload,
        PendingDepositsLimit, PendingConsolidationsLimit,
        PendingPartialWithdrawalsLimit, FieldElementsPerCell,
        KzgCommitmentsInclusionProofDepth, FieldElementsPerExtBlob, NumberOfColumns,
        PtcSize, MaxPayloadAttestation, BuilderRegistryLimit,
        BuilderPendingWithdrawalsLimit, MaxAttestersPerSlot, CellsPerExtBlob,
        MaxCellProofsPerBlock;
        consts:
        NAME: PresetName, BASE_REWARD_FACTOR: u64, EFFECTIVE_BALANCE_INCREMENT:
        NonZeroU64, HYSTERESIS_DOWNWARD_MULTIPLIER: u64, HYSTERESIS_QUOTIENT:
        NonZeroU64, HYSTERESIS_UPWARD_MULTIPLIER: u64, INACTIVITY_PENALTY_QUOTIENT:
        NonZeroU64, MAX_EFFECTIVE_BALANCE: Gwei, MAX_SEED_LOOKAHEAD: u64,
        MIN_ATTESTATION_INCLUSION_DELAY: NonZeroU64, MIN_DEPOSIT_AMOUNT: Gwei,
        MIN_EPOCHS_TO_INACTIVITY_PENALTY: u64, MIN_SLASHING_PENALTY_QUOTIENT:
        NonZeroU64, PROPORTIONAL_SLASHING_MULTIPLIER: u64, PROPOSER_REWARD_QUOTIENT:
        NonZeroU64, SHUFFLE_ROUND_COUNT: u8, TARGET_COMMITTEE_SIZE: NonZeroU64,
        WHISTLEBLOWER_REWARD_QUOTIENT: NonZeroU64, EPOCHS_PER_SYNC_COMMITTEE_PERIOD:
        NonZeroU64, INACTIVITY_PENALTY_QUOTIENT_ALTAIR: NonZeroU64,
        MIN_SLASHING_PENALTY_QUOTIENT_ALTAIR: NonZeroU64,
        MIN_SYNC_COMMITTEE_PARTICIPANTS: usize, PROPORTIONAL_SLASHING_MULTIPLIER_ALTAIR:
        u64, INACTIVITY_PENALTY_QUOTIENT_BELLATRIX: NonZeroU64,
        MIN_SLASHING_PENALTY_QUOTIENT_BELLATRIX: NonZeroU64,
        PROPORTIONAL_SLASHING_MULTIPLIER_BELLATRIX: u64,
        MAX_VALIDATORS_PER_WITHDRAWALS_SWEEP: u64, MAX_EFFECTIVE_BALANCE_ELECTRA: Gwei,
        MAX_PENDING_PARTIALS_PER_WITHDRAWALS_SWEEP: u64, MAX_PENDING_DEPOSITS_PER_EPOCH:
        u64, MIN_ACTIVATION_BALANCE: Gwei, MIN_SLASHING_PENALTY_QUOTIENT_ELECTRA:
        NonZeroU64, WHISTLEBLOWER_REWARD_QUOTIENT_ELECTRA: NonZeroU64,
        MAX_BUILDERS_PER_WITHDRAWALS_SWEEP: u64;
    }

    fn default_config() -> Config {
        Minimal::default_config()
    }
}

fn block<P: Preset>(args: &harness::Args) {
    harness::run(
        args,
        harness::library(
            |bytes| SignedBeaconBlock::<P>::from_ssz_default(bytes).unwrap(),
            |block| block.to_ssz().unwrap(),
            // The suite commits to the message, not the outer signature.
            |block| block.message.hash_tree_root().0,
            // `message` is an `Hc`, which memoises its root.
            true,
        ),
    );
}

fn state<P: Preset>(args: &harness::Args) {
    harness::run(
        args,
        harness::library(
            |bytes| BeaconState::<P>::from_ssz_default(bytes).unwrap(),
            |state| state.to_ssz().unwrap(),
            |state| state.hash_tree_root().0,
            // Persistent lists memoise node hashes and validators are `Hc`s.
            true,
        ),
    );
}

fn main() {
    let args = harness::args();
    match args.case.as_str() {
        "block-mainnet" => block::<Mainnet>(&args),
        "block-minimal" => block::<FixtureMinimal>(&args),
        "state-mainnet" => state::<Mainnet>(&args),
        "state-minimal" => state::<Minimal>(&args),
        _ => panic!("unknown case"),
    }
}
