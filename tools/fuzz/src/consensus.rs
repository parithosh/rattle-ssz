//! Deneb, Electra and Fulu blocks and states in both presets, and the generator's example types: the library's schema
//! paths and native structs against libssz and the model.

use crate::checks;
use crate::generate::Tape;
use crate::model::{self, Hasher, Root, T};
use crate::{check, describe, hex, value};
use libssz::{SszDecode, SszEncode};
use libssz_merkle::{HashTreeRoot, Sha2Hasher};
use spec_tests::types as other;
use ssz::structs::{deneb, electra, examples, fulu};
use ssz::{Error, Schema, Value, forks};
use std::sync::LazyLock;

/// What a native struct makes of some bytes: its encoding, root, and value where it gives one.
type Native = fn(&[u8], bool) -> Result<(Vec<u8>, Root, Option<Value>), Error>;
/// What libssz makes of them: its encoding and root.
type Other = fn(&[u8]) -> Option<(Vec<u8>, Root)>;

struct Case {
    name: &'static str,
    minimal: bool,
    t: T,
    schema: Schema,
    native: Native,
    other: Option<Other>,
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
    let mut add = |name, schema: fn(bool) -> Schema, native: Native, main: Option<Other>, mini: Option<Other>| {
        for (minimal, other) in [(true, mini), (false, main)] {
            let schema = schema(minimal);
            out.push(Case { name, minimal, t: crate::model_type(&schema), schema, native, other });
        }
    };
    // The library's minimal Deneb block holds 32 blob commitments, as its README says; libssz's holds 4096.
    add("deneb block", ssz::deneb::block, preset!(deneb::SignedBeaconBlock), Some(libssz::<other::deneb::SignedBeaconBlock>), None);
    add("electra block", forks::electra_signed_beacon_block, preset!(electra::SignedBeaconBlock),
        Some(libssz::<other::electra::SignedBeaconBlock>), Some(libssz::<min::ElectraSignedBeaconBlock>));
    add("fulu block", forks::fulu_signed_beacon_block, preset!(fulu::SignedBeaconBlock),
        Some(libssz::<other::electra::SignedBeaconBlock>), Some(libssz::<min::ElectraSignedBeaconBlock>));
    add("scene", examples::schema_Scene, preset!(examples::Scene), None, None);
    add("album", examples::schema_Album, preset!(examples::Album), None, None);
    add("tagged", examples::schema_Tagged, preset!(examples::Tagged), None, None);
    add("figure", examples::schema_Figure, plain!(examples::Figure), None, None);
    add("mixed", examples::schema_Mixed, plain!(examples::Mixed), None, None);
    add("maybe", examples::schema_Maybe, plain!(examples::Maybe), None, None);
    add("number", examples::schema_Number, plain!(examples::Number), None, None);
    add("shape", examples::schema_Shape, plain!(examples::Shape), None, None);
    add("path", examples::schema_Path, plain!(examples::Path), None, None);
    add("record", examples::schema_Record, plain!(examples::Record), None, None);
    add("reading", examples::schema_Reading, fixed!(examples::Reading), None, None);
    add("pixel", examples::schema_Pixel, fixed!(examples::Pixel), None, None);
    add("deneb state", ssz::deneb::state, preset!(deneb::BeaconState),
        Some(libssz::<other::deneb::BeaconState>), Some(libssz::<min::DenebBeaconState>));
    add("electra state", forks::electra_beacon_state, preset!(electra::BeaconState),
        Some(libssz::<other::electra::BeaconState>), Some(libssz::<min::ElectraBeaconState>));
    add("fulu state", forks::fulu_beacon_state, preset!(fulu::BeaconState),
        Some(libssz::<other::fulu_beacon::BeaconState>), Some(libssz::<min::FuluBeaconState>));
    out
});

static SHA: LazyLock<Hasher> = LazyLock::new(|| Hasher::new(model::sha));

pub fn run(data: &[u8]) {
    let mut tape = Tape::new(data);
    // The last three odd cases are mainnet states, which take megabytes: about one case in a thousand has one.
    let pick = tape.u32() as usize;
    let i = if pick % 1024 == 7 { CASES.len() - 5 + pick / 1024 % 3 * 2 } else { pick % CASES.len() };
    let mainnet_state = i + 6 >= CASES.len() && i % 2 == 1;
    let case = &CASES[if mainnet_state && pick % 1024 != 7 { i - 1 } else { i }];
    let bytes = checks::consensus_bytes(&mut tape, &case.t);
    let log = |tape: &Tape| format!("{} {} minimal={} wire={}", tape.features(), case.name, case.minimal, hex(&bytes));
    describe(|| log(&tape));
    let v = model::decode(&case.t, &bytes);
    let root = v.as_ref().map(|v| SHA.root(&SHA.tree(&case.t, v)));
    if let Some(other) = case.other {
        let theirs = other(&bytes);
        check!("REF-VERDICT", theirs.is_some() == v.is_some(), "libssz accepts: {}, model: {}", theirs.is_some(), v.is_some());
        if let Some((b, r)) = theirs {
            check!("REF-BYTES", b == bytes, "libssz re-encodes {}", hex(&b));
            check!("REF-ROOT", Some(r) == root, "libssz's root {}, the model's {root:?}", hex(&r));
        }
    }
    let native = (case.native)(&bytes, case.minimal);
    check!("NATIVE-VERDICT", native.is_ok() == v.is_some(), "native {:?}, reference accepts: {}", native.as_ref().err(), v.is_some());
    if let Ok((b, r, x)) = &native {
        check!("NATIVE-BYTES", *b == bytes, "native re-encodes {}", hex(b));
        check!("NATIVE-ROOT", Some(*r) == root, "native root {} not {root:?}", hex(r));
        check!("NATIVE-VALUE", x.is_none() || *x == v.as_ref().map(value), "native to_value differs");
    }
    checks::compare(&mut tape, &case.t, &case.schema, &bytes, v.as_ref().map(value), root);
}
