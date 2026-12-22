//! Deneb, Electra, Fulu and Gloas blocks and states and Gloas's payload envelopes, in both presets, the generator's
//! example types, and some shapes of our own: the library's schema paths and native structs against libssz and the
//! model. A new reading of the same types belongs in `Case` beside `native`.

use crate::checks;
use crate::generate::Tape;
use crate::model::{self, Hasher, Root, T};
use crate::{check, describe, hex, value};
use libssz::{SszDecode, SszEncode};
use libssz_merkle::{HashTreeRoot, Sha2Hasher};
use spec_tests::types as other;
use ssz::structs::{deneb, electra, examples, fulu, gloas};
use ssz::{Error, Schema, Value, forks};
use std::sync::LazyLock;

/// What a native struct makes of some bytes: its encoding, root, and value where it gives one.
type Native = fn(&[u8], bool) -> Result<(Vec<u8>, Root, Option<Value>), Error>;
/// What a borrowed view makes of them: whether `to_struct` and `as_bytes` are the struct and the bytes, and what its getters
/// give.
type Borrowed = fn(&[u8], bool) -> Result<(bool, model::V), Error>;
/// What libssz makes of them: its encoding and root.
type Other = fn(&[u8]) -> Option<(Vec<u8>, Root)>;

struct Case {
    name: &'static str,
    minimal: bool,
    t: T,
    schema: Schema,
    native: Option<Native>,
    other: Option<Other>,
    borrowed: Option<Borrowed>,
    /// The type as libssz has it: a Gloas progressive list has no limit there, and the specification's bound here.
    unbounded: T,
}

impl Case {
    /// A mainnet state takes megabytes.
    fn heavy(&self) -> bool { self.state() && !self.minimal }
    fn state(&self) -> bool { self.name.ends_with("state") }
}

fn unbounded(t: &T) -> T {
    match t {
        T::Vector(t, n) => T::Vector(Box::new(unbounded(t)), *n),
        T::List(t, n) => T::List(Box::new(unbounded(t)), *n),
        T::Container(ts) => T::Container(ts.iter().map(unbounded).collect()),
        T::Progressive(t, slots) => {
            let inner = match unbounded(t) {
                T::List(t, _) => T::List(t, usize::MAX),
                T::ByteList(_) => T::ByteList(usize::MAX),
                T::BitList(_) => T::BitList(usize::MAX),
                t => t,
            };
            T::Progressive(Box::new(inner), slots.clone())
        }
        t => t.clone(),
    }
}

/// Shapes that no consensus or example type has: unions, bit lists and offsets inside each other.
fn shapes() -> Vec<T> {
    let list = |t: T, n| T::List(Box::new(t), n);
    let open = |t: T| T::Progressive(Box::new(t), vec![]);
    let slots = |ts: Vec<T>, slots: &[u8]| T::Progressive(Box::new(T::Container(ts)), slots.iter().map(|s| *s == 1).collect());
    let attestation = T::Container(vec![T::BitList(9), T::Container(vec![T::Uint(8), T::ByteVector(32)]), T::ByteVector(96)]);
    let options = vec![
        (1, slots(vec![T::Uint(2), T::BitList(12)], &[1, 0, 1])),
        (2, slots(vec![T::Uint(2), T::ByteList(5)], &[1, 1])),
        (127, slots(vec![T::BitList(12)], &[0, 0, 1])),
    ];
    vec![
        list(list(list(T::ByteList(3), 3), 3), 5),
        T::Container(vec![T::BitList(17), T::Bool, T::Vector(Box::new(T::BitList(8)), 2), T::BitVector(9), T::ByteList(33)]),
        list(attestation, 6),
        list(T::Compatible(options.clone()), 4),
        T::Union(vec![(0, T::None), (1, T::Union(vec![(0, T::Bool), (1, list(T::Uint(16), 3))])), (2, T::Compatible(options))]),
        slots(vec![open(T::BitList(600)), T::BitVector(3), open(list(open(list(T::Uint(2), usize::MAX)), 7))], &[0, 1, 1, 0, 0, 1]),
        open(list(T::Container(vec![T::Uint(8), T::Bool]), usize::MAX)),
        T::Vector(Box::new(T::Container(vec![T::ByteList(40), T::BitList(3)])), 3),
    ]
}

fn libssz<X: SszDecode + SszEncode + HashTreeRoot>(bytes: &[u8]) -> Option<(Vec<u8>, Root)> {
    let x = X::from_ssz_bytes(bytes).ok()?;
    Some((x.to_ssz(), x.hash_tree_root(&Sha2Hasher)))
}

macro_rules! preset {
    ($t:ty) => {
        |b, m| { let x = <$t>::ssz_decode(b, m)?; Ok((x.ssz_encode(m)?, x.hash_tree_root(m)?, None)) }
    };
}
macro_rules! view {
    ($fork:ident $name:ident $view:ident, $decode:expr) => {
        Some(|b, m| {
            let v = ssz::borrowed::$fork::$view::check(b, m)?;
            let s: Result<$fork::$name, Error> = $decode(b, m);
            Ok((s.is_ok_and(|s| v.to_struct() == s) && v.as_bytes() == b, crate::borrowed::Look::look(&v, m)))
        })
    };
}
macro_rules! plain {
    ($t:ty) => {
        |b, _| { let x = <$t>::ssz_decode(b)?; Ok((x.ssz_encode()?, x.hash_tree_root()?, None)) }
    };
}
macro_rules! fixed {
    ($t:ty) => {
        |b, _| { let x = <$t>::ssz_decode(b)?; Ok((x.ssz_encode(), x.hash_tree_root(), Some(x.to_value()))) }
    };
}

static CASES: LazyLock<Vec<Case>> = LazyLock::new(|| {
    use other::minimal as min;
    let mut out = Vec::new();
    let mut add = |name, schema: fn(bool) -> Schema, native: Native, main: Option<Other>, mini: Option<Other>, borrowed: Option<Borrowed>| {
        for (minimal, other) in [(true, mini), (false, main)] {
            let schema = schema(minimal);
            let t = crate::model_type(&schema);
            out.push(Case { name, minimal, unbounded: unbounded(&t), t, schema, native: Some(native), other, borrowed });
        }
    };
    add("deneb block", ssz::deneb::block, preset!(deneb::SignedBeaconBlock),
        Some(libssz::<other::deneb::SignedBeaconBlock>), Some(libssz::<min::DenebSignedBeaconBlock>),
        view!(deneb SignedBeaconBlock SignedBeaconBlockView, deneb::SignedBeaconBlock::ssz_decode));
    add("electra block", forks::electra_signed_beacon_block, preset!(electra::SignedBeaconBlock),
        Some(libssz::<other::electra::SignedBeaconBlock>), Some(libssz::<min::ElectraSignedBeaconBlock>),
        view!(electra SignedBeaconBlock SignedBeaconBlockView, electra::SignedBeaconBlock::ssz_decode));
    add("fulu block", forks::fulu_signed_beacon_block, preset!(fulu::SignedBeaconBlock),
        Some(libssz::<other::electra::SignedBeaconBlock>), Some(libssz::<min::ElectraSignedBeaconBlock>),
        view!(fulu SignedBeaconBlock SignedBeaconBlockView, fulu::SignedBeaconBlock::ssz_decode));
    add("gloas block", forks::gloas_signed_beacon_block, preset!(gloas::SignedBeaconBlock),
        Some(libssz::<other::gloas::SignedBeaconBlock>), Some(libssz::<min::GloasSignedBeaconBlock>),
        view!(gloas SignedBeaconBlock SignedBeaconBlockView, gloas::SignedBeaconBlock::ssz_decode));
    add("gloas envelope", forks::gloas_signed_execution_payload_envelope, preset!(gloas::SignedExecutionPayloadEnvelope),
        Some(libssz::<other::gloas::SignedExecutionPayloadEnvelope>), Some(libssz::<min::GloasSignedExecutionPayloadEnvelope>),
        view!(gloas SignedExecutionPayloadEnvelope SignedExecutionPayloadEnvelopeView, gloas::SignedExecutionPayloadEnvelope::ssz_decode));
    // Parts of those, small enough for a fuzzer to reach every corner of.
    add("electra attestation", forks::electra_attestation, preset!(electra::Attestation),
        Some(libssz::<other::electra::Attestation>), Some(libssz::<min::ElectraAttestation>),
        view!(electra Attestation AttestationView, electra::Attestation::ssz_decode));
    add("electra indexed attestation", forks::electra_indexed_attestation, preset!(electra::IndexedAttestation),
        Some(libssz::<other::electra::IndexedAttestation>), Some(libssz::<min::ElectraIndexedAttestation>),
        view!(electra IndexedAttestation IndexedAttestationView, electra::IndexedAttestation::ssz_decode));
    add("fulu requests", forks::fulu_execution_requests, plain!(fulu::ExecutionRequests),
        Some(libssz::<other::electra::ExecutionRequests>), Some(libssz::<other::electra::ExecutionRequests>),
        view!(fulu ExecutionRequests ExecutionRequestsView, |b, _| fulu::ExecutionRequests::ssz_decode(b)));
    add("fulu payload", forks::fulu_execution_payload, preset!(fulu::ExecutionPayload),
        Some(libssz::<other::deneb::ExecutionPayload>), Some(libssz::<min::DenebExecutionPayload>),
        view!(fulu ExecutionPayload ExecutionPayloadView, fulu::ExecutionPayload::ssz_decode));
    add("gloas attestation", forks::gloas_attestation, preset!(gloas::Attestation),
        Some(libssz::<other::gloas::Attestation>), Some(libssz::<min::GloasAttestation>),
        view!(gloas Attestation AttestationView, gloas::Attestation::ssz_decode));
    add("gloas slashing", forks::gloas_attester_slashing, preset!(gloas::AttesterSlashing),
        Some(libssz::<other::gloas::AttesterSlashing>), Some(libssz::<other::gloas::AttesterSlashing>),
        view!(gloas AttesterSlashing AttesterSlashingView, gloas::AttesterSlashing::ssz_decode));
    add("gloas bid", forks::gloas_signed_execution_payload_bid, plain!(gloas::SignedExecutionPayloadBid),
        Some(libssz::<other::gloas::SignedExecutionPayloadBid>), Some(libssz::<other::gloas::SignedExecutionPayloadBid>),
        view!(gloas SignedExecutionPayloadBid SignedExecutionPayloadBidView, |b, _| gloas::SignedExecutionPayloadBid::ssz_decode(b)));
    add("gloas requests", forks::gloas_execution_requests, plain!(gloas::ExecutionRequests),
        Some(libssz::<other::gloas::ExecutionRequests>), Some(libssz::<other::gloas::ExecutionRequests>),
        view!(gloas ExecutionRequests ExecutionRequestsView, |b, _| gloas::ExecutionRequests::ssz_decode(b)));
    add("gloas payload", forks::gloas_execution_payload, preset!(gloas::ExecutionPayload),
        Some(libssz::<other::gloas::ExecutionPayload>), Some(libssz::<other::gloas::ExecutionPayload>),
        view!(gloas ExecutionPayload ExecutionPayloadView, gloas::ExecutionPayload::ssz_decode));
    add("gloas payload attestation", forks::gloas_payload_attestation, preset!(gloas::PayloadAttestation),
        Some(libssz::<other::gloas::PayloadAttestation>), Some(libssz::<min::GloasPayloadAttestation>),
        view!(gloas PayloadAttestation PayloadAttestationView, gloas::PayloadAttestation::ssz_decode));
    add("scene", examples::schema_Scene, preset!(examples::Scene), None, None, None);
    add("album", examples::schema_Album, preset!(examples::Album), None, None, None);
    add("tagged", examples::schema_Tagged, preset!(examples::Tagged), None, None, None);
    add("figure", examples::schema_Figure, plain!(examples::Figure), None, None, None);
    add("mixed", examples::schema_Mixed, plain!(examples::Mixed), None, None, None);
    add("maybe", examples::schema_Maybe, plain!(examples::Maybe), None, None, None);
    add("number", examples::schema_Number, plain!(examples::Number), None, None, None);
    add("shape", examples::schema_Shape, plain!(examples::Shape), None, None, None);
    add("path", examples::schema_Path, plain!(examples::Path), None, None, None);
    add("record", examples::schema_Record, plain!(examples::Record), None, None, None);
    add("reading", examples::schema_Reading, fixed!(examples::Reading), None, None, None);
    add("pixel", examples::schema_Pixel, fixed!(examples::Pixel), None, None, None);
    add("deneb state", ssz::deneb::state, preset!(deneb::BeaconState),
        Some(libssz::<other::deneb::BeaconState>), Some(libssz::<min::DenebBeaconState>),
        view!(deneb BeaconState BeaconStateView, deneb::BeaconState::ssz_decode));
    add("electra state", forks::electra_beacon_state, preset!(electra::BeaconState),
        Some(libssz::<other::electra::BeaconState>), Some(libssz::<min::ElectraBeaconState>),
        view!(electra BeaconState BeaconStateView, electra::BeaconState::ssz_decode));
    add("fulu state", forks::fulu_beacon_state, preset!(fulu::BeaconState),
        Some(libssz::<other::fulu_beacon::BeaconState>), Some(libssz::<min::FuluBeaconState>),
        view!(fulu BeaconState BeaconStateView, fulu::BeaconState::ssz_decode));
    add("gloas state", forks::gloas_beacon_state, preset!(gloas::BeaconState),
        Some(libssz::<other::gloas::BeaconState>), Some(libssz::<min::GloasBeaconState>),
        view!(gloas BeaconState BeaconStateView, gloas::BeaconState::ssz_decode));
    for t in shapes() {
        assert!(model::legal(&t));
        out.push(Case { name: "shape", minimal: false, unbounded: t.clone(), schema: crate::schema(&t), t, native: None, other: None, borrowed: None });
    }
    out
});

static SHA: LazyLock<Hasher> = LazyLock::new(|| Hasher::new(model::sha));

/// Generated values of the types above, changed or not.
pub fn run(data: &[u8]) {
    let mut tape = Tape::new(data);
    // About one case in a thousand is a mainnet state.
    let pick = tape.u32() as usize;
    let heavy = pick % 1024 == 7;
    let cases: Vec<&Case> = CASES.iter().filter(|c| c.heavy() == heavy).collect();
    let case = cases[pick / 1024 % cases.len()];
    let bytes = checks::consensus_bytes(&mut tape, &case.t);
    compare(&mut tape, case, &bytes);
}

fn light() -> impl Iterator<Item = &'static Case> { CASES.iter().filter(|c| !c.state()) }

/// The input as it is: a byte that picks the type, and the wire. Nothing is random, so a fuzzer that solves for offsets,
/// selectors and bit list ends sees them where they are. States are left out: the smallest takes 10 KB.
pub fn wire(data: &[u8]) {
    let Some((pick, bytes)) = data.split_first() else { return };
    let case = light().nth(*pick as usize % light().count()).unwrap();
    compare(&mut Tape::plain(), case, bytes);
}

/// Inputs for `wire`: some valid values of each type.
pub fn seeds() -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for (i, case) in light().enumerate() {
        for k in 0..12u8 {
            let choices = [0, 0, 0, 0, k, i as u8];
            let mut tape = Tape::new(&choices);
            let v = tape.value(&case.t, &mut (3 * k as usize));
            out.push([vec![i as u8], model::encode(&case.t, &v).unwrap()].concat());
        }
    }
    out
}

fn compare(tape: &mut Tape, case: &Case, bytes: &[u8]) {
    describe(|| format!("{} {} {:?} minimal={} wire={}", tape.features(), case.name, if case.name == "shape" { Some(&case.t) } else { None },
        case.minimal, hex(bytes)));
    let v = model::decode(&case.t, bytes);
    let root = v.as_ref().map(|v| SHA.root(&SHA.tree(&case.t, v)));
    if let Some(other) = case.other {
        // Past our limit, only the verdict and the bytes are there to compare.
        let wide = v.is_some() || model::decode(&case.unbounded, bytes).is_some();
        let theirs = other(bytes);
        check!(REF_VERDICT, theirs.is_some() == wide, "libssz accepts: {}, model: {wide}", theirs.is_some());
        if let Some((b, r)) = theirs {
            check!(REF_BYTES, b == bytes, "libssz re-encodes {}", hex(&b));
            check!(REF_ROOT, v.is_none() || Some(r) == root, "libssz's root {}, the model's {root:?}", hex(&r));
        }
    }
    if let Some(native) = case.native {
        let native = native(bytes, case.minimal);
        check!(NATIVE_VERDICT, native.is_ok() == v.is_some(), "native {:?}, reference accepts: {}", native.as_ref().err(), v.is_some());
        if let Ok((b, r, x)) = &native {
            check!(NATIVE_BYTES, *b == bytes, "native re-encodes {}", hex(b));
            check!(NATIVE_ROOT, Some(*r) == root, "native root {} not {root:?}", hex(r));
            check!(NATIVE_VALUE, x.is_none() || *x == v.as_ref().map(value), "native to_value differs");
        }
    }
    if let Some(borrowed) = case.borrowed {
        let view = borrowed(bytes, case.minimal);
        // The same error as `decode`, too.
        let error = case.schema.decode(bytes).err();
        check!(BORROW_VERDICT, view.is_ok() == v.is_some(), "the view {:?}, reference accepts: {}", view.as_ref().err(), v.is_some());
        check!(BORROW_ERROR, view.as_ref().err() == error.as_ref(), "the view {:?}, decode {error:?}", view.as_ref().err());
        if let Ok((same, x)) = &view {
            check!(BORROW_STRUCT, *same, "to_struct or as_bytes differs");
            check!(BORROW_VALUE, Some(x) == v.as_ref(), "the getters give {x:?}, not {v:?}");
        }
    }
    checks::compare(tape, &case.t, &case.schema, bytes, v.as_ref().map(value), root);
}
