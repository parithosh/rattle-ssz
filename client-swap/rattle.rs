//! SSZ through rattle-ssz, behind Lighthouse's own types and the `ssz`/`tree_hash` traits.
//!
//! A container marked `#[ssz(hook = "crate::rattle")]` hands its codec and root to `decode`, `append` and `root`
//! here, with the derived code as a closure. `RATTLE_SSZ` picks what runs: `upstream` (the derived code), `shadow`
//! (both, compared, panicking on a difference) or `swap` (ours, the default).
//!
//! A `BeaconState` is different. Its lists are ours in every mode, through the `milhouse` crate beside this one, so its
//! derived code reads, writes and hashes them. `shadow` compares that with our plain struct, which keeps nothing.

use crate::*;
use bls::{AggregateSignature, PublicKeyBytes, Signature, SignatureBytes};
use itertools::process_results;
use milhouse::{UpdateMap, Value};
use rattle_ssz::structs::{
    Bitlist, Bitvector, DepositProof, ProgressiveBytes, Transaction as NativeTransaction, U256, deneb, electra, fulu, gloas,
};
use rattle_ssz::cached::Item;
use rattle_ssz::{Error, Root, Schema};
use smallvec::SmallVec;
use ssz::{BitList, BitVector, Decode, DecodeError, ProgressiveBitList};
use ssz_types::{FixedVector, ProgressiveVariableList, VariableList};
use std::any::{Any, type_name};
use std::cell::Cell;
use std::sync::{Arc, LazyLock};
use typenum::Unsigned;

// ---- What runs

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Upstream,
    Shadow,
    Swap,
}

static MODE: LazyLock<Mode> = LazyLock::new(|| match std::env::var("RATTLE_SSZ").as_deref() {
    Ok("upstream") => Mode::Upstream,
    Ok("shadow") => Mode::Shadow,
    Ok("swap") | Err(_) => Mode::Swap,
    Ok(other) => panic!("RATTLE_SSZ={other}: expected upstream, shadow or swap"),
});

thread_local! {
    /// Inside a comparison, nested containers run the derived code only: the outer comparison covers them.
    static COMPARING: Cell<bool> = const { Cell::new(false) };
}

fn upstream_only<T>(run: impl FnOnce() -> T) -> T {
    let outer = COMPARING.replace(true);
    let out = run();
    COMPARING.set(outer);
    out
}

/// `None` when the derived code should run: that mode, a type or preset we lack, or inside a comparison.
fn active<T: Hooked>() -> Option<(Mode, bool)> {
    let mode = *MODE;
    if mode == Mode::Upstream || (T::STATE && mode == Mode::Swap) || (mode == Mode::Shadow && COMPARING.get()) {
        return None;
    }
    T::minimal().map(|minimal| (mode, minimal))
}

/// With `RATTLE_SSZ_LOG` set, append a line per comparison: what was compared, not only that nothing failed.
fn log(op: &str, ty: &str) {
    static LOG: LazyLock<Option<std::fs::File>> = LazyLock::new(|| {
        let path = std::env::var("RATTLE_SSZ_LOG").ok()?;
        std::fs::OpenOptions::new().create(true).append(true).open(path).ok()
    });
    if let Some(mut file) = LOG.as_ref() {
        let ty = ty.split('<').next().unwrap_or(ty);
        let _ = std::io::Write::write_all(&mut file, format!("{op} {ty}\n").as_bytes());
    }
}

pub fn decode<T: Hooked>(
    bytes: &[u8],
    upstream: impl FnOnce(&[u8]) -> Result<T, DecodeError>,
) -> Result<T, DecodeError> {
    let Some((mode, minimal)) = active::<T>() else {
        return upstream(bytes);
    };
    let ours = T::Native::decode(bytes, minimal)
        .map_err(|e| DecodeError::BytesInvalid(format!("rattle-ssz: {e:?}")))
        .and_then(T::from_native);
    if mode == Mode::Shadow {
        let theirs = upstream_only(|| upstream(bytes));
        let same = match (&ours, &theirs) {
            (Ok(a), Ok(b)) => a == b,
            (Err(_), Err(_)) => true,
            _ => false,
        };
        if !same {
            let path = std::env::temp_dir().join("rattle-mismatch.ssz");
            let _ = std::fs::write(&path, bytes);
            panic!(
                "decode {}: ours {:?}, theirs {:?}; input in {path:?}",
                type_name::<T>(),
                ours.as_ref().map(|_| ()),
                theirs.as_ref().map(|_| ())
            );
        }
        log(if ours.is_ok() { "decode" } else { "refuse" }, type_name::<T>());
        if T::STATE {
            return theirs;
        }
    }
    ours
}

pub fn append<T: Hooked>(value: &T, buf: &mut Vec<u8>, upstream: impl FnOnce(&mut Vec<u8>)) {
    let Some((mode, minimal)) = active::<T>() else {
        return upstream(buf);
    };
    // `ssz::Encode` cannot refuse a value; the bounds of the client's own list types keep ours from refusing.
    let ours = value.to_native().encode(minimal).expect("a bounded value encodes");
    if mode == Mode::Shadow {
        let mut theirs = vec![];
        upstream_only(|| upstream(&mut theirs));
        assert!(ours == theirs, "encode {}", type_name::<T>());
        log("encode", type_name::<T>());
    }
    if buf.is_empty() {
        *buf = ours;
    } else {
        buf.extend_from_slice(&ours);
    }
}

pub fn root<T: Hooked>(value: &T, upstream: impl FnOnce() -> Hash256) -> Hash256 {
    let Some((mode, minimal)) = active::<T>() else {
        return upstream();
    };
    let ours = Hash256::from(value.to_native().root(minimal).expect("a bounded value has a root"));
    if mode == Mode::Shadow {
        let theirs = upstream_only(upstream);
        assert!(ours == theirs, "root {}: ours {ours}, theirs {theirs}", type_name::<T>());
        log("root", type_name::<T>());
    }
    ours
}

// ---- Our structs behind one trait: they come with three sets of signatures

pub trait Native: Sized {
    fn decode(bytes: &[u8], minimal: bool) -> Result<Self, Error>;
    fn encode(&self, minimal: bool) -> Result<Vec<u8>, Error>;
    fn root(&self, minimal: bool) -> Result<Root, Error>;
}

macro_rules! native {
    ($($fork:ident)*; $shape:ident $types:tt) => { $(native!(@ $fork $shape $types);)* };
    (@ $fork:ident fixed [$($t:ident)*]) => { $(native!(= $fork::$t, _m, [], |x| Ok(x));)* };
    (@ $fork:ident plain [$($t:ident)*]) => { $(native!(= $fork::$t, _m, [], |x| x);)* };
    (@ $fork:ident preset [$($t:ident)*]) => { $(native!(= $fork::$t, m, [m], |x| x);)* };
    (= $t:ty, $m:ident, [$($arg:ident)?], |$x:ident| $wrap:expr) => {
        impl Native for $t {
            fn decode(bytes: &[u8], $m: bool) -> Result<Self, Error> {
                Self::ssz_decode(bytes $(, $arg)?)
            }
            fn encode(&self, $m: bool) -> Result<Vec<u8>, Error> {
                let $x = self.ssz_encode($($arg)?);
                $wrap
            }
            fn root(&self, $m: bool) -> Result<Root, Error> {
                let $x = self.hash_tree_root($($arg)?);
                $wrap
            }
        }
    };
}

native!(deneb electra fulu gloas; fixed [Eth1Data BeaconBlockHeader SignedBeaconBlockHeader ProposerSlashing Checkpoint
    AttestationData DepositData Deposit VoluntaryExit SignedVoluntaryExit Withdrawal BLSToExecutionChange
    SignedBLSToExecutionChange Fork Validator HistoricalSummary]);
native!(electra fulu gloas; fixed [DepositRequest WithdrawalRequest ConsolidationRequest PendingDeposit
    PendingPartialWithdrawal PendingConsolidation]);
native!(deneb; plain [ExecutionPayloadHeader IndexedAttestation AttesterSlashing Attestation]);
native!(electra fulu; plain [ExecutionPayloadHeader ExecutionRequests]);
native!(electra fulu gloas; preset [IndexedAttestation AttesterSlashing Attestation]);
native!(gloas; fixed [PayloadAttestationData Builder BuilderPendingWithdrawal BuilderPendingPayment
    BuilderDepositRequest BuilderExitRequest]);
native!(gloas; plain [ExecutionPayloadBid SignedExecutionPayloadBid ExecutionRequests]);
native!(gloas; preset [PayloadAttestation ExecutionPayloadEnvelope SignedExecutionPayloadEnvelope]);
native!(deneb electra fulu gloas; preset [SyncAggregate SyncCommittee ExecutionPayload BeaconBlockBody BeaconBlock
    SignedBeaconBlock BeaconState]);

// ---- Lighthouse's types to and from ours

/// A value of Lighthouse's as one of ours, copied. The way back can fail: a `Signature` must be a curve point.
pub trait Bridge<N>: Sized {
    fn to_native(&self) -> N;
    fn from_native(native: N) -> Result<Self, DecodeError>;
    fn slice_to_native(items: &[Self]) -> Vec<N> {
        items.iter().map(Self::to_native).collect()
    }
    fn vec_from_native(items: Vec<N>) -> Result<Vec<Self>, DecodeError> {
        items.into_iter().map(Self::from_native).collect()
    }
}

/// Bytes move whole: block access lists are long.
impl Bridge<u8> for u8 {
    fn to_native(&self) -> u8 {
        *self
    }
    fn from_native(n: u8) -> Result<Self, DecodeError> {
        Ok(n)
    }
    fn slice_to_native(items: &[u8]) -> Vec<u8> {
        items.to_vec()
    }
    fn vec_from_native(items: Vec<u8>) -> Result<Vec<u8>, DecodeError> {
        Ok(items)
    }
}

/// A container whose codec and root are ours.
pub trait Hooked: Bridge<Self::Native> + PartialEq {
    type Native: Native;
    const STATE: bool = false;
    /// Our preset flag, or `None` where we have no such type: the Gnosis preset, blinded blocks.
    fn minimal() -> Option<bool>;
}

fn preset<E: EthSpec>() -> Option<bool> {
    match E::spec_name() {
        EthSpecId::Mainnet => Some(false),
        EthSpecId::Minimal => Some(true),
        EthSpecId::Gnosis => None,
    }
}

fn invalid(e: impl std::fmt::Debug) -> DecodeError {
    DecodeError::BytesInvalid(format!("{e:?}"))
}

macro_rules! leaves {
    ($($t:ty = $n:ty: |$x:ident| $to:expr, |$y:ident| $from:expr;)*) => {$(
        impl Bridge<$n> for $t {
            fn to_native(&self) -> $n { let $x = self; $to }
            fn from_native($y: $n) -> Result<Self, DecodeError> { $from }
        }
    )*};
}

leaves! {
    u64 = u64: |x| *x, |n| Ok(n);
    bool = bool: |x| *x, |n| Ok(n);
    [u8; 4] = [u8; 4]: |x| *x, |n| Ok(n);
    Slot = u64: |x| x.as_u64(), |n| Ok(Slot::new(n));
    Epoch = u64: |x| x.as_u64(), |n| Ok(Epoch::new(n));
    ParticipationFlags = u8: |x| x.into_u8(), |n| Self::from_ssz_bytes(&[n]);
    Hash256 = [u8; 32]: |x| x.0, |n| Ok(n.into());
    ExecutionBlockHash = [u8; 32]: |x| x.0.0, |n| Ok(Self(n.into()));
    Graffiti = [u8; 32]: |x| x.0, |n| Ok(Self(n));
    Address = [u8; 20]: |x| x.into_array(), |n| Ok(n.into());
    KzgCommitment = [u8; 48]: |x| x.0, |n| Ok(Self(n));
    PublicKeyBytes = [u8; 48]: |x| x.serialize(), |n| Self::deserialize(&n).map_err(invalid);
    SignatureBytes = [u8; 96]: |x| x.serialize(), |n| Self::deserialize(&n).map_err(invalid);
    Signature = [u8; 96]: |x| x.serialize(), |n| Self::deserialize(&n).map_err(invalid);
    AggregateSignature = [u8; 96]: |x| x.serialize(), |n| Self::deserialize(&n).map_err(invalid);
    Uint256 = U256: |x| U256(x.to_le_bytes()), |n| Ok(Self::from_le_bytes(n.0));
}

impl<N: Unsigned + Clone> Bridge<Bitlist> for BitList<N> {
    fn to_native(&self) -> Bitlist {
        Bitlist::from_bytes(&self.clone().into_bytes()).expect("a bitlist has its marker bit")
    }
    fn from_native(n: Bitlist) -> Result<Self, DecodeError> {
        Self::from_bytes(SmallVec::from_slice(n.as_bytes())).map_err(invalid)
    }
}

impl Bridge<Bitlist> for ProgressiveBitList {
    fn to_native(&self) -> Bitlist {
        Bitlist::from_bytes(&self.clone().into_bytes()).expect("a bitlist has its marker bit")
    }
    fn from_native(n: Bitlist) -> Result<Self, DecodeError> {
        Self::from_bytes(SmallVec::from_slice(n.as_bytes())).map_err(invalid)
    }
}

impl<N: Unsigned + Clone> Bridge<Bitvector> for BitVector<N> {
    fn to_native(&self) -> Bitvector {
        Bitvector::from_bytes(self.as_slice(), N::to_usize()).expect("a bitvector has its length")
    }
    fn from_native(n: Bitvector) -> Result<Self, DecodeError> {
        Self::from_bytes(SmallVec::from_slice(n.as_bytes())).map_err(invalid)
    }
}

impl<N: Unsigned> Bridge<DepositProof> for FixedVector<Hash256, N> {
    fn to_native(&self) -> DepositProof {
        DepositProof::new(self.iter().map(|x| x.0).collect()).expect("a deposit proof has 33 roots")
    }
    fn from_native(n: DepositProof) -> Result<Self, DecodeError> {
        Self::new(n.roots().iter().map(|x| (*x).into()).collect()).map_err(invalid)
    }
}

impl<N: Unsigned> Bridge<[u8; 256]> for FixedVector<u8, N> {
    fn to_native(&self) -> [u8; 256] {
        self[..].try_into().expect("a bloom has 256 bytes")
    }
    fn from_native(n: [u8; 256]) -> Result<Self, DecodeError> {
        Self::new(n.to_vec()).map_err(invalid)
    }
}

impl<N: Unsigned> Bridge<NativeTransaction> for VariableList<u8, N> {
    fn to_native(&self) -> NativeTransaction {
        NativeTransaction(self.to_vec())
    }
    fn from_native(n: NativeTransaction) -> Result<Self, DecodeError> {
        Self::new(n.0).map_err(invalid)
    }
}

impl<N: Unsigned> Bridge<ProgressiveBytes> for ProgressiveVariableList<u8, N> {
    fn to_native(&self) -> ProgressiveBytes {
        ProgressiveBytes(self.to_vec())
    }
    fn from_native(n: ProgressiveBytes) -> Result<Self, DecodeError> {
        Self::new(n.0).map_err(invalid)
    }
}

impl<N: Unsigned> Bridge<gloas::PayloadTimelinessCommittee> for FixedVector<u64, N> {
    fn to_native(&self) -> gloas::PayloadTimelinessCommittee {
        gloas::PayloadTimelinessCommittee(self.to_vec())
    }
    fn from_native(n: gloas::PayloadTimelinessCommittee) -> Result<Self, DecodeError> {
        Self::new(n.0).map_err(invalid)
    }
}

impl<U, T: Bridge<U>> Bridge<U> for Arc<T> {
    fn to_native(&self) -> U {
        T::to_native(self)
    }
    fn from_native(n: U) -> Result<Self, DecodeError> {
        T::from_native(n).map(Arc::new)
    }
}

macro_rules! sequences {
    ($([$($bound:tt)*] $t:ty, $make:path;)*) => {$(
        impl<U, T: Bridge<U> $($bound)*, N: Unsigned> Bridge<Vec<U>> for $t {
            fn to_native(&self) -> Vec<U> {
                let mut out = Vec::with_capacity(self.len());
                out.extend(self.iter().map(|x| x.to_native()));
                out
            }
            fn from_native(n: Vec<U>) -> Result<Self, DecodeError> {
                process_results(n.into_iter().map(T::from_native), |items| $make(items))?.map_err(invalid)
            }
        }
    )*};
}

impl<U, T: Bridge<U>, N: Unsigned> Bridge<Vec<U>> for ProgressiveVariableList<T, N> {
    fn to_native(&self) -> Vec<U> {
        T::slice_to_native(self)
    }
    fn from_native(n: Vec<U>) -> Result<Self, DecodeError> {
        Self::new(T::vec_from_native(n)?).map_err(invalid)
    }
}

impl<U, T: Bridge<U> + Value, M: UpdateMap<T>> Bridge<Vec<U>> for milhouse::ProgressiveList<T, M> {
    fn to_native(&self) -> Vec<U> {
        self.iter().map(|x| x.to_native()).collect()
    }
    fn from_native(n: Vec<U>) -> Result<Self, DecodeError> {
        Self::try_from_iter(T::vec_from_native(n)?).map_err(invalid)
    }
}

fn collect<T, L: TryFrom<Vec<T>>>(items: impl Iterator<Item = T>) -> Result<L, L::Error> {
    L::try_from(items.collect())
}

sequences! {
    [] VariableList<T, N>, collect;
    [] FixedVector<T, N>, collect;
    [+ Value, M: UpdateMap<T>] milhouse::List<T, N, M>, milhouse::List::try_from_iter;
    [+ Value, M: UpdateMap<T>] milhouse::Vector<T, N, M>, milhouse::Vector::try_from_iter;
}

// A block body's payload is an associated type, full or blinded. `Hooked::minimal` admits only the full one.
fn payload_to_native<P: 'static, F: Bridge<N> + 'static, N>(payload: &P) -> N {
    let full: Option<&F> = (payload as &dyn Any).downcast_ref();
    full.expect("only full payloads are hooked").to_native()
}

fn payload_from_native<P: 'static, F: Bridge<N> + 'static, N>(native: N) -> Result<P, DecodeError> {
    let mut full = Some(F::from_native(native)?);
    let payload: Option<&mut Option<P>> = (&mut full as &mut dyn Any).downcast_mut();
    Ok(payload.and_then(Option::take).expect("only full payloads are hooked"))
}

/// `bridge!([forks] Type = OurType { fields })`: the fields have the same names on both sides.
macro_rules! bridge {
    ([$($fork:ident)*] $t:ident = $n:ident $fields:tt) => { $(bridge!(@ [] [$t] $fork::$n $fields);)* };
    ([$($fork:ident)*] $t:ident<E> = $n:ident $fields:tt) => {
        $(bridge!(@ [E: EthSpec] [$t<E>] $fork::$n $fields);)*
    };
    ([$fork:ident] $t:ident<E, P> = $n:ident $fields:tt) => {
        bridge!(@ [E: EthSpec, P: AbstractExecPayload<E>] [$t<E, P>] $fork::$n $fields);
    };
    (@ [$($g:tt)*] [$t:ty] $n:ident::$m:ident { $($f:ident)* $(; payload $full:ty)? $(; skip $($s:ident)*)? }) => {
        impl<$($g)*> Bridge<$n::$m> for $t {
            fn to_native(&self) -> $n::$m {
                $n::$m {
                    $($f: self.$f.to_native(),)*
                    $(execution_payload: payload_to_native::<_, $full, _>(&self.execution_payload),)?
                }
            }
            fn from_native(n: $n::$m) -> Result<Self, DecodeError> {
                Ok(Self {
                    $($f: Bridge::from_native(n.$f)?,)*
                    $(execution_payload: payload_from_native::<_, $full, _>(n.execution_payload)?,)?
                    $($($s: <_>::default(),)*)?
                })
            }
        }
    };
}

/// The container's codec and root are `$n`'s.
macro_rules! hooked {
    ($($t:ident = $n:ty;)*) => {$(
        impl Hooked for $t {
            type Native = $n;
            fn minimal() -> Option<bool> { Some(false) }
        }
    )*};
    (<E> $($t:ident = $n:ty $(, state $state:literal)?;)*) => {$(
        impl<E: EthSpec> Hooked for $t<E> {
            type Native = $n;
            $(const STATE: bool = $state;)?
            fn minimal() -> Option<bool> { preset::<E>() }
        }
    )*};
    (<E, any P> $($t:ident = $n:ty;)*) => {$(
        impl<E: EthSpec, P: AbstractExecPayload<E>> Hooked for $t<E, P> {
            type Native = $n;
            fn minimal() -> Option<bool> { preset::<E>() }
        }
    )*};
    (<E, P> $($t:ident = $n:ty;)*) => {$(
        impl<E: EthSpec, P: AbstractExecPayload<E>> Hooked for $t<E, P> {
            type Native = $n;
            fn minimal() -> Option<bool> {
                if P::block_type() == BlockType::Full { preset::<E>() } else { None }
            }
        }
    )*};
}

bridge!([deneb electra fulu gloas] Eth1Data = Eth1Data { deposit_root deposit_count block_hash });
bridge!([deneb electra fulu gloas] BeaconBlockHeader = BeaconBlockHeader {
    slot proposer_index parent_root state_root body_root });
bridge!([deneb electra fulu gloas] SignedBeaconBlockHeader = SignedBeaconBlockHeader { message signature });
bridge!([deneb electra fulu gloas] ProposerSlashing = ProposerSlashing { signed_header_1 signed_header_2 });
bridge!([deneb electra fulu gloas] Checkpoint = Checkpoint { epoch root });
bridge!([deneb electra fulu gloas] AttestationData = AttestationData { slot index beacon_block_root source target });
bridge!([deneb electra fulu gloas] DepositData = DepositData { pubkey withdrawal_credentials amount signature });
bridge!([deneb electra fulu gloas] Deposit = Deposit { proof data });
bridge!([deneb electra fulu gloas] VoluntaryExit = VoluntaryExit { epoch validator_index });
bridge!([deneb electra fulu gloas] SignedVoluntaryExit = SignedVoluntaryExit { message signature });
bridge!([deneb electra fulu gloas] Withdrawal = Withdrawal { index validator_index address amount });
bridge!([deneb electra fulu gloas] BlsToExecutionChange = BLSToExecutionChange {
    validator_index from_bls_pubkey to_execution_address });
bridge!([deneb electra fulu gloas] SignedBlsToExecutionChange = SignedBLSToExecutionChange { message signature });
bridge!([deneb electra fulu gloas] Fork = Fork { previous_version current_version epoch });
bridge!([deneb electra fulu gloas] Validator = Validator {
    pubkey withdrawal_credentials effective_balance slashed activation_eligibility_epoch activation_epoch exit_epoch
    withdrawable_epoch });
bridge!([deneb electra fulu gloas] HistoricalSummary = HistoricalSummary { block_summary_root state_summary_root });
bridge!([electra fulu gloas] DepositRequest = DepositRequest { pubkey withdrawal_credentials amount signature index });
bridge!([electra fulu gloas] WithdrawalRequest = WithdrawalRequest { source_address validator_pubkey amount });
bridge!([electra fulu gloas] ConsolidationRequest = ConsolidationRequest { source_address source_pubkey target_pubkey });
bridge!([electra fulu gloas] PendingDeposit = PendingDeposit { pubkey withdrawal_credentials amount signature slot });
bridge!([electra fulu gloas] PendingPartialWithdrawal = PendingPartialWithdrawal {
    validator_index amount withdrawable_epoch });
bridge!([electra fulu gloas] PendingConsolidation = PendingConsolidation { source_index target_index });
hooked! {
    Eth1Data = fulu::Eth1Data;
    BeaconBlockHeader = fulu::BeaconBlockHeader;
    SignedBeaconBlockHeader = fulu::SignedBeaconBlockHeader;
    ProposerSlashing = fulu::ProposerSlashing;
    Checkpoint = fulu::Checkpoint;
    AttestationData = fulu::AttestationData;
    DepositData = fulu::DepositData;
    Deposit = fulu::Deposit;
    VoluntaryExit = fulu::VoluntaryExit;
    SignedVoluntaryExit = fulu::SignedVoluntaryExit;
    Withdrawal = fulu::Withdrawal;
    BlsToExecutionChange = fulu::BLSToExecutionChange;
    SignedBlsToExecutionChange = fulu::SignedBLSToExecutionChange;
    Fork = fulu::Fork;
    Validator = fulu::Validator;
    HistoricalSummary = fulu::HistoricalSummary;
    DepositRequest = fulu::DepositRequest;
    WithdrawalRequest = fulu::WithdrawalRequest;
    ConsolidationRequest = fulu::ConsolidationRequest;
    PendingDeposit = fulu::PendingDeposit;
    PendingPartialWithdrawal = fulu::PendingPartialWithdrawal;
    PendingConsolidation = fulu::PendingConsolidation;
}

bridge!([deneb electra fulu gloas] SyncAggregate<E> = SyncAggregate { sync_committee_bits sync_committee_signature });
bridge!([deneb electra fulu gloas] SyncCommittee<E> = SyncCommittee { pubkeys aggregate_pubkey });
bridge!([deneb] AttestationBase<E> = Attestation { aggregation_bits data signature });
bridge!([deneb] IndexedAttestationBase<E> = IndexedAttestation { attesting_indices data signature });
bridge!([deneb] AttesterSlashingBase<E> = AttesterSlashing { attestation_1 attestation_2 });
bridge!([electra fulu] AttestationElectra<E> = Attestation { aggregation_bits data signature committee_bits });
bridge!([electra fulu] IndexedAttestationElectra<E> = IndexedAttestation { attesting_indices data signature });
bridge!([electra fulu] AttesterSlashingElectra<E> = AttesterSlashing { attestation_1 attestation_2 });
bridge!([electra fulu] ExecutionRequestsElectra<E> = ExecutionRequests { deposits withdrawals consolidations });
hooked! { <E>
    SyncAggregate = fulu::SyncAggregate;
    SyncCommittee = fulu::SyncCommittee;
    AttestationBase = deneb::Attestation;
    IndexedAttestationBase = deneb::IndexedAttestation;
    AttesterSlashingBase = deneb::AttesterSlashing;
    AttestationElectra = fulu::Attestation;
    IndexedAttestationElectra = fulu::IndexedAttestation;
    AttesterSlashingElectra = fulu::AttesterSlashing;
    ExecutionRequestsElectra = fulu::ExecutionRequests;
}

macro_rules! fork {
    ($fork:ident $Payload:ident $Header:ident $Full:ident $Body:ident $Block:ident $Signed:ident $State:ident
        body [$($body:ident)*] state [$($state:ident)*]) => {
        bridge!([$fork] $Payload<E> = ExecutionPayload {
            parent_hash fee_recipient state_root receipts_root logs_bloom prev_randao block_number gas_limit gas_used
            timestamp extra_data base_fee_per_gas block_hash transactions withdrawals blob_gas_used excess_blob_gas });
        bridge!([$fork] $Header<E> = ExecutionPayloadHeader {
            parent_hash fee_recipient state_root receipts_root logs_bloom prev_randao block_number gas_limit gas_used
            timestamp extra_data base_fee_per_gas block_hash transactions_root withdrawals_root blob_gas_used
            excess_blob_gas });
        impl<E: EthSpec> Bridge<$fork::ExecutionPayload> for $Full<E> {
            fn to_native(&self) -> $fork::ExecutionPayload {
                self.execution_payload.to_native()
            }
            fn from_native(n: $fork::ExecutionPayload) -> Result<Self, DecodeError> {
                Ok(Self { execution_payload: Bridge::from_native(n)? })
            }
        }
        bridge!([$fork] $Body<E, P> = BeaconBlockBody {
            randao_reveal eth1_data graffiti proposer_slashings attester_slashings attestations deposits
            voluntary_exits sync_aggregate bls_to_execution_changes blob_kzg_commitments $($body)*; payload $Full<E> });
        bridge!([$fork] $Block<E, P> = BeaconBlock { slot proposer_index parent_root state_root body });
        bridge!([$fork] $Signed<E, P> = SignedBeaconBlock { message signature });
        bridge!([$fork] $State<E> = BeaconState {
            genesis_time genesis_validators_root slot fork latest_block_header block_roots state_roots
            historical_roots eth1_data eth1_data_votes eth1_deposit_index validators balances randao_mixes slashings
            previous_epoch_participation current_epoch_participation justification_bits previous_justified_checkpoint
            current_justified_checkpoint finalized_checkpoint inactivity_scores current_sync_committee
            next_sync_committee latest_execution_payload_header next_withdrawal_index next_withdrawal_validator_index
            historical_summaries $($state)*; skip total_active_balance committee_caches progressive_balances_cache
            pubkey_cache exit_cache slashings_cache epoch_cache });
        hooked! { <E>
            $Payload = $fork::ExecutionPayload;
            $Header = $fork::ExecutionPayloadHeader;
            $State = $fork::BeaconState, state true;
        }
        hooked! { <E, P>
            $Body = $fork::BeaconBlockBody;
            $Block = $fork::BeaconBlock;
            $Signed = $fork::SignedBeaconBlock;
        }
    };
}

fork!(deneb ExecutionPayloadDeneb ExecutionPayloadHeaderDeneb FullPayloadDeneb BeaconBlockBodyDeneb BeaconBlockDeneb
    SignedBeaconBlockDeneb BeaconStateDeneb body [] state []);
fork!(electra ExecutionPayloadElectra ExecutionPayloadHeaderElectra FullPayloadElectra BeaconBlockBodyElectra
    BeaconBlockElectra SignedBeaconBlockElectra BeaconStateElectra body [execution_requests]
    state [deposit_requests_start_index deposit_balance_to_consume exit_balance_to_consume earliest_exit_epoch
        consolidation_balance_to_consume earliest_consolidation_epoch pending_deposits pending_partial_withdrawals
        pending_consolidations]);
fork!(fulu ExecutionPayloadFulu ExecutionPayloadHeaderFulu FullPayloadFulu BeaconBlockBodyFulu BeaconBlockFulu
    SignedBeaconBlockFulu BeaconStateFulu body [execution_requests]
    state [deposit_requests_start_index deposit_balance_to_consume exit_balance_to_consume earliest_exit_epoch
        consolidation_balance_to_consume earliest_consolidation_epoch pending_deposits pending_partial_withdrawals
        pending_consolidations proposer_lookahead]);

// Gloas: progressive lists and containers, and a block that holds a bid where the payload was. The payload comes in an
// envelope of its own.
bridge!([gloas] PayloadAttestationData = PayloadAttestationData {
    beacon_block_root slot payload_present blob_data_available });
bridge!([gloas] Builder = Builder {
    pubkey version execution_address balance deposit_epoch withdrawable_epoch });
bridge!([gloas] BuilderPendingWithdrawal = BuilderPendingWithdrawal { fee_recipient amount builder_index });
bridge!([gloas] BuilderPendingPayment = BuilderPendingPayment { weight withdrawal proposer_index });
bridge!([gloas] BuilderDepositRequest = BuilderDepositRequest { pubkey withdrawal_credentials amount signature });
bridge!([gloas] BuilderExitRequest = BuilderExitRequest { source_address pubkey });
hooked! {
    PayloadAttestationData = gloas::PayloadAttestationData;
    Builder = gloas::Builder;
    BuilderPendingWithdrawal = gloas::BuilderPendingWithdrawal;
    BuilderPendingPayment = gloas::BuilderPendingPayment;
    BuilderDepositRequest = gloas::BuilderDepositRequest;
    BuilderExitRequest = gloas::BuilderExitRequest;
}

bridge!([gloas] AttestationGloas<E> = Attestation { aggregation_bits data signature committee_bits });
bridge!([gloas] IndexedAttestationGloas<E> = IndexedAttestation { attesting_indices data signature });
bridge!([gloas] AttesterSlashingGloas<E> = AttesterSlashing { attestation_1 attestation_2 });
bridge!([gloas] PayloadAttestation<E> = PayloadAttestation { aggregation_bits data signature });
bridge!([gloas] ExecutionRequestsGloas<E> = ExecutionRequests {
    deposits withdrawals consolidations builder_deposits builder_exits });
bridge!([gloas] ExecutionPayloadBidGloas<E> = ExecutionPayloadBid {
    parent_block_hash parent_block_root block_hash prev_randao fee_recipient gas_limit builder_index slot value
    execution_payment blob_kzg_commitments execution_requests_root });
bridge!([gloas] SignedExecutionPayloadBidGloas<E> = SignedExecutionPayloadBid { message signature });
bridge!([gloas] ExecutionPayloadGloas<E> = ExecutionPayload {
    parent_hash fee_recipient state_root receipts_root logs_bloom prev_randao block_number gas_limit gas_used
    timestamp extra_data base_fee_per_gas block_hash transactions withdrawals blob_gas_used excess_blob_gas
    block_access_list slot_number });
bridge!([gloas] ExecutionPayloadEnvelope<E> = ExecutionPayloadEnvelope {
    payload execution_requests builder_index beacon_block_root parent_beacon_block_root });
bridge!([gloas] SignedExecutionPayloadEnvelope<E> = SignedExecutionPayloadEnvelope { message signature });
bridge!([gloas] BeaconStateGloas<E> = BeaconState {
    genesis_time genesis_validators_root slot fork latest_block_header block_roots state_roots historical_roots
    eth1_data eth1_data_votes eth1_deposit_index validators balances randao_mixes slashings
    previous_epoch_participation current_epoch_participation justification_bits previous_justified_checkpoint
    current_justified_checkpoint finalized_checkpoint inactivity_scores current_sync_committee next_sync_committee
    latest_block_hash next_withdrawal_index next_withdrawal_validator_index historical_summaries
    deposit_requests_start_index deposit_balance_to_consume exit_balance_to_consume earliest_exit_epoch
    consolidation_balance_to_consume earliest_consolidation_epoch pending_deposits pending_partial_withdrawals
    pending_consolidations proposer_lookahead builders next_withdrawal_builder_index execution_payload_availability
    builder_pending_payments builder_pending_withdrawals latest_execution_payload_bid payload_expected_withdrawals
    ptc_window; skip total_active_balance committee_caches progressive_balances_cache pubkey_cache exit_cache
    slashings_cache epoch_cache });
hooked! { <E>
    AttestationGloas = gloas::Attestation;
    IndexedAttestationGloas = gloas::IndexedAttestation;
    AttesterSlashingGloas = gloas::AttesterSlashing;
    PayloadAttestation = gloas::PayloadAttestation;
    ExecutionRequestsGloas = gloas::ExecutionRequests;
    ExecutionPayloadBidGloas = gloas::ExecutionPayloadBid;
    SignedExecutionPayloadBidGloas = gloas::SignedExecutionPayloadBid;
    ExecutionPayloadGloas = gloas::ExecutionPayload;
    ExecutionPayloadEnvelope = gloas::ExecutionPayloadEnvelope;
    SignedExecutionPayloadEnvelope = gloas::SignedExecutionPayloadEnvelope;
    BeaconStateGloas = gloas::BeaconState, state true;
}

bridge!([gloas] BeaconBlockBodyGloas<E, P> = BeaconBlockBody {
    randao_reveal eth1_data graffiti proposer_slashings attester_slashings attestations deposits voluntary_exits
    sync_aggregate bls_to_execution_changes signed_execution_payload_bid payload_attestations
    parent_execution_requests; skip _phantom });
bridge!([gloas] BeaconBlockGloas<E, P> = BeaconBlock { slot proposer_index parent_root state_root body });
bridge!([gloas] SignedBeaconBlockGloas<E, P> = SignedBeaconBlock { message signature });
// Full and blinded blocks are the same here, so the database's blinded ones go through us too.
hooked! { <E, any P>
    BeaconBlockBodyGloas = gloas::BeaconBlockBody;
    BeaconBlockGloas = gloas::BeaconBlock;
    SignedBeaconBlockGloas = gloas::SignedBeaconBlock;
}

// ---- What the state's lists hold

/// Items of the state's lists that go through our own structs.
macro_rules! items {
    ($($t:ident = $n:ty;)*) => {$(
        impl Value for $t {
            fn read(bytes: &[u8]) -> Result<Self, Error> {
                <$n as Item>::read(bytes).and_then(|n| Self::from_native(n).map_err(|_| Error::Type))
            }
            fn put(&self, out: &mut [u8]) {
                Item::put(&Bridge::<$n>::to_native(self), out)
            }
            fn root(&self) -> Root {
                Item::root(&Bridge::<$n>::to_native(self))
            }
            fn parts() -> Option<Vec<Schema>> {
                <$n as Item>::parts()
            }
        }
    )*};
}

items! {
    Eth1Data = fulu::Eth1Data;
    HistoricalSummary = fulu::HistoricalSummary;
    PendingDeposit = fulu::PendingDeposit;
    PendingPartialWithdrawal = fulu::PendingPartialWithdrawal;
    PendingConsolidation = fulu::PendingConsolidation;
    Builder = gloas::Builder;
    BuilderPendingPayment = gloas::BuilderPendingPayment;
    BuilderPendingWithdrawal = gloas::BuilderPendingWithdrawal;
    Withdrawal = gloas::Withdrawal;
}

impl Value for ParticipationFlags {
    fn raw(items: &[Self]) -> Option<&[u8]> {
        Some(bytemuck::cast_slice(items))
    }
}

/// Lighthouse's own validator as an item of our lists, as docs/cached-lists.md asks: no struct of ours in between.
impl Item for Validator {
    fn width() -> usize {
        121
    }

    fn basic() -> bool {
        false
    }

    fn read(bytes: &[u8]) -> Result<Self, Error> {
        let (pubkey, rest) = bytes.split_first_chunk::<48>().ok_or(Error::Length)?;
        let (credentials, rest) = rest.split_first_chunk::<32>().ok_or(Error::Length)?;
        let (balance, rest) = rest.split_first_chunk::<8>().ok_or(Error::Length)?;
        let (slashed, rest) = rest.split_first().ok_or(Error::Length)?;
        let (epochs, []) = rest.as_chunks::<8>() else {
            return Err(Error::Length);
        };
        let [eligible, active, exit, withdrawable] = epochs else {
            return Err(Error::Length);
        };
        let epoch = |bytes: &[u8; 8]| Epoch::new(u64::from_le_bytes(*bytes));
        Ok(Validator {
            pubkey: PublicKeyBytes::deserialize(pubkey).map_err(|_| Error::Type)?,
            withdrawal_credentials: Hash256::from(*credentials),
            effective_balance: u64::from_le_bytes(*balance),
            slashed: match slashed {
                0 => false,
                1 => true,
                _ => return Err(Error::Boolean),
            },
            activation_eligibility_epoch: epoch(eligible),
            activation_epoch: epoch(active),
            exit_epoch: epoch(exit),
            withdrawable_epoch: epoch(withdrawable),
        })
    }

    fn put(&self, out: &mut [u8]) {
        let mut rest = out;
        let mut field = |bytes: &[u8]| {
            let (here, more) = std::mem::take(&mut rest).split_at_mut(bytes.len());
            here.copy_from_slice(bytes);
            rest = more;
        };
        field(self.pubkey.as_serialized());
        field(self.withdrawal_credentials.as_slice());
        field(&self.effective_balance.to_le_bytes());
        field(&[self.slashed as u8]);
        field(&self.activation_eligibility_epoch.as_u64().to_le_bytes());
        field(&self.activation_epoch.as_u64().to_le_bytes());
        field(&self.exit_epoch.as_u64().to_le_bytes());
        field(&self.withdrawable_epoch.as_u64().to_le_bytes());
    }

    fn root(&self) -> Root {
        // Lists take the roots of validators from `parts` and `put`.
        Item::root(&Bridge::<fulu::Validator>::to_native(self))
    }

    fn parts() -> Option<Vec<Schema>> {
        let mut parts = vec![Schema::ByteVector(48), Schema::ByteVector(32), Schema::Uint64, Schema::Bool];
        parts.extend((0..4).map(|_| Schema::Uint64));
        Some(parts)
    }

    fn copies(items: &[Self]) -> Vec<Self> {
        items.to_vec()
    }

    fn same(&self, other: &Self) -> bool {
        self == other
    }

    fn valid(&self) {}
}

impl Value for Validator {
    fn read(bytes: &[u8]) -> Result<Self, Error> {
        <Self as Item>::read(bytes)
    }
    fn put(&self, out: &mut [u8]) {
        Item::put(self, out)
    }
    fn root(&self) -> Root {
        Item::root(self)
    }
    fn parts() -> Option<Vec<Schema>> {
        <Self as Item>::parts()
    }
}
