use super::*;
use crate::borrowed::Decoded;
use crate::structs::{deneb as sd, electra as se, fulu as sf, gloas as sg};

/// A valid value with every part set from `seed`, lists holding up to `many` items.
fn sample(schema: &Schema, seed: &mut u64, many: usize) -> Value {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let s = *seed >> 33;
    match schema {
        Schema::Bool => Value::Bool(s % 2 == 1),
        Schema::Uint8 => Value::Uint8(s as u8),
        Schema::Uint16 => Value::Uint16(s as u16),
        Schema::Uint32 => Value::Uint32(s as u32),
        Schema::Uint64 => Value::Uint64(s),
        Schema::Uint128 => Value::Uint128(s as u128),
        Schema::Uint256 => Value::Uint256([s as u8; 32]),
        Schema::ByteVector(n) => Value::Bytes((0..*n).map(|i| (s as usize + i) as u8).collect()),
        Schema::ByteList(n) => Value::Bytes((0..(*n).min(s as usize % 40)).map(|i| (s as usize + i) as u8).collect()),
        Schema::BitVector(n) => Value::Bits((0..*n).map(|i| (s as usize + i) % 3 == 0).collect()),
        Schema::BitList(n) => Value::Bits((0..(*n).min(s as usize % 20)).map(|i| (s as usize + i) % 2 == 0).collect()),
        Schema::Vector(item, n) => Value::Sequence((0..*n).map(|_| sample(item, seed, many)).collect()),
        Schema::List(item, n) => Value::Sequence((0..(*n).min(s as usize % (many + 1))).map(|_| sample(item, seed, many)).collect()),
        Schema::Container(fields) => Value::Sequence(fields.iter().map(|f| sample(f, seed, many)).collect()),
        Schema::Progressive(inner, _) => sample(inner, seed, many),
        _ => panic!("sample: unsupported schema"),
    }
}

const KINDS: [&str; 8] = ["flip", "offset", "truncate", "extend", "nudge", "zero", "two", "swap"];

/// Bytes mutated by a swarm: each kind of mutation is in the run's set with probability 1/2.
fn mutate(input: &[u8], seed: &mut u64) -> (Vec<u8>, Vec<&'static str>) {
    let mut next = || { *seed ^= *seed << 13; *seed ^= *seed >> 7; *seed ^= *seed << 17; *seed };
    let set: Vec<&str> = KINDS.iter().copied().filter(|_| next() & 1 == 1).collect();
    let mut b = input.to_vec();
    for _ in 0..1 + next() % 3 {
        for &k in &set {
            if b.len() < 8 { break; }
            let at = (next() as usize) % (b.len() - 4);
            match k {
                "flip" => b[at] ^= 1 << (next() % 8),
                "offset" => { let v = (next() % (b.len() as u64 + 16)) as u32; b[at..at + 4].copy_from_slice(&v.to_le_bytes()); }
                "truncate" => { let n = b.len() - (next() as usize % 64).min(b.len() - 1); b.truncate(n); }
                "extend" => { for _ in 0..1 + next() % 8 { b.push(next() as u8); } }
                "nudge" => {
                    let v = u32::from_le_bytes(b[at..at + 4].try_into().unwrap()).wrapping_add((next() % 9) as u32).wrapping_sub(4);
                    b[at..at + 4].copy_from_slice(&v.to_le_bytes());
                }
                "zero" => { let end = (at + (next() % 16) as usize).min(b.len()); b[at..end].fill(0); }
                "two" => b[at] = 2,
                _ => {
                    let o = (next() as usize) % (b.len() - 4);
                    let (x, y) = (b[at..at + 4].to_vec(), b[o..o + 4].to_vec());
                    b[at..at + 4].copy_from_slice(&y);
                    b[o..o + 4].copy_from_slice(&x);
                }
            }
        }
    }
    (b, set)
}

/// A view's check against `Schema::decode` and the struct decode, on valid samples and their swarm mutations: the
/// same verdict, the view's error is `decode`'s, and what it accepts reads back as the struct.
macro_rules! agree {
    ($view:ty, $strukt:ty, $schema:expr, $minimal:expr, $samples:expr, $runs:expr, $many:expr, $fields:expr) => {{
        let minimal: bool = $minimal;
        let schema: Schema = $schema;
        let fields = $fields;
        let mut seed = 0x9e37_79b9_7f4a_7c15u64 ^ minimal as u64;
        let (mut accepted, mut refused) = (0, 0);
        for sample_no in 0..$samples {
            let input = schema.encode(&sample(&schema, &mut seed, $many)).unwrap();
            for run in 0..$runs {
                let (b, set) = if run == 0 { (input.clone(), vec![]) } else { mutate(&input, &mut seed) };
                let v = <$view>::check(&b, minimal);
                let d = schema.decode(&b);
                let s = <$strukt as Decoded>::decode(&b, minimal);
                let at = format!("{} sample {sample_no} run {run} mutations {set:?}", stringify!($view));
                assert_eq!(v.as_ref().err(), d.as_ref().err(), "{at}: the view's verdict is decode's");
                assert_eq!(v.is_ok(), s.is_ok(), "{at}: the view accepts what the struct accepts");
                if let (Ok(v), Ok(s)) = (&v, &s) {
                    accepted += 1;
                    assert!(v.as_bytes() == &b[..] && v.to_struct() == *s, "{at}: the view reads as the struct");
                    assert_eq!(Ok(v.hash_tree_root()), schema.hash_tree_root(&d.as_ref().unwrap()), "{at}: the view's root is the value's");
                    assert!(fields(v, s), "{at}: the view's fields are the struct's");
                } else {
                    refused += 1;
                }
            }
        }
        assert!(accepted > 0 && refused > 0, "{} accepted {accepted}, refused {refused}", stringify!($view));
    }};
}

#[test]
fn deneb_views_agree_with_decode() {
    use crate::borrowed::deneb::{BeaconStateView, SignedBeaconBlockView};
    for minimal in [false, true] {
        agree!(SignedBeaconBlockView, sd::SignedBeaconBlock, deneb::block(minimal), minimal, 6, 200, 3,
            |v: &SignedBeaconBlockView, s: &sd::SignedBeaconBlock| {
                let (m, body) = (v.message(), v.message().body());
                let atts = body.attestations();
                m.slot() == s.message.slot && v.signature().as_bytes() == &s.signature[..]
                    && atts.len() == s.message.body.attestations.len()
                    && (0..atts.len()).all(|i| atts.get(i).unwrap().to_struct() == s.message.body.attestations[i])
                    && atts.get(atts.len()).is_none()
                    && body.execution_payload().transactions().len() == s.message.body.execution_payload.transactions.len()
                    && body.execution_payload().extra_data().as_bytes() == &s.message.body.execution_payload.extra_data[..]
            });
    }
    agree!(BeaconStateView, sd::BeaconState, deneb::state(true), true, 2, 60, 2,
        |v: &BeaconStateView, s: &sd::BeaconState| {
            let roots = v.block_roots();
            v.slot() == s.slot && roots.len() == s.block_roots.len() && roots.get(3) == Some(s.block_roots[3])
                && v.validators().len() == s.validators.len() && v.balances().len() == s.balances.len()
        });
}

#[test]
fn electra_and_fulu_views_agree_with_decode() {
    for minimal in [false, true] {
        agree!(crate::borrowed::electra::SignedBeaconBlockView, se::SignedBeaconBlock, forks::electra_signed_beacon_block(minimal),
            minimal, 4, 200, 3, |v: &crate::borrowed::electra::SignedBeaconBlockView, s: &se::SignedBeaconBlock| {
                let r = v.message().body().execution_requests();
                v.message().proposer_index() == s.message.proposer_index
                    && r.deposits().len() == s.message.body.execution_requests.deposits.len()
                    && r.to_struct() == s.message.body.execution_requests
            });
        agree!(crate::borrowed::fulu::SignedBeaconBlockView, sf::SignedBeaconBlock, forks::fulu_signed_beacon_block(minimal),
            minimal, 4, 200, 3, |v: &crate::borrowed::fulu::SignedBeaconBlockView, s: &sf::SignedBeaconBlock| {
                let txs = v.message().body().execution_payload().transactions();
                let want = &s.message.body.execution_payload.transactions;
                txs.len() == want.len() && (0..txs.len()).all(|i| txs.get(i).unwrap().as_bytes() == &want[i].0[..])
            });
    }
    agree!(crate::borrowed::fulu::BeaconStateView, sf::BeaconState, forks::fulu_beacon_state(true), true, 2, 40, 2,
        |v: &crate::borrowed::fulu::BeaconStateView, s: &sf::BeaconState| v.proposer_lookahead().len() == s.proposer_lookahead.len());
}

/// The payload's transactions, progressive byte lists in a progressive list, read in place as the struct holds them.
fn same_transactions(v: &crate::borrowed::gloas::SignedExecutionPayloadEnvelopeView, s: &sg::SignedExecutionPayloadEnvelope) -> bool {
    let txs = v.message().payload().transactions().inner();
    let want = &s.message.payload.transactions;
    if txs.len() != want.len() { return false; }
    for i in 0..txs.len() {
        if txs.get(i).unwrap().inner().as_bytes() != &want[i].0[..] { return false; }
    }
    true
}

#[test]
fn gloas_views_agree_with_decode() {
    use crate::borrowed::gloas::{BeaconStateView, SignedBeaconBlockView, SignedExecutionPayloadEnvelopeView};
    for minimal in [false, true] {
        agree!(SignedBeaconBlockView, sg::SignedBeaconBlock, forks::gloas_signed_beacon_block(minimal), minimal, 4, 200, 3,
            |v: &SignedBeaconBlockView, s: &sg::SignedBeaconBlock| {
                let atts = v.message().body().attestations().inner();
                atts.len() == s.message.body.attestations.len()
                    && (0..atts.len()).all(|i| atts.get(i).unwrap().to_struct() == s.message.body.attestations[i])
            });
        agree!(SignedExecutionPayloadEnvelopeView, sg::SignedExecutionPayloadEnvelope,
            forks::gloas_signed_execution_payload_envelope(minimal), minimal, 4, 200, 3, same_transactions);
    }
    // The state's vector of vectors is a view of views: each committee read where it lies.
    agree!(BeaconStateView, sg::BeaconState, forks::gloas_beacon_state(true), true, 2, 40, 2,
        |v: &BeaconStateView, s: &sg::BeaconState| {
            let ptc = v.ptc_window();
            ptc.len() == s.ptc_window.len()
                && (0..ptc.len()).all(|i| { let c = ptc.get(i).unwrap(); (0..c.len()).all(|j| c.get(j) == Some(s.ptc_window[i].0[j])) })
        });
}

/// What a proposer and a builder exchange. The consensus vectors don't hold these, so the generic codec is the reference.
#[test]
fn builder_types_agree_with_decode() {
    for minimal in [false, true] {
        agree!(crate::borrowed::deneb::SignedBuilderBidView, sd::SignedBuilderBid, forks::deneb_signed_builder_bid(minimal), minimal, 4, 100, 3,
            |v: &crate::borrowed::deneb::SignedBuilderBidView, s: &sd::SignedBuilderBid| {
                v.message().blob_kzg_commitments().len() == s.message.blob_kzg_commitments.len()
            });
        agree!(crate::borrowed::electra::SignedBuilderBidView, se::SignedBuilderBid, forks::electra_signed_builder_bid(minimal), minimal, 4, 100, 3,
            |v: &crate::borrowed::electra::SignedBuilderBidView, s: &se::SignedBuilderBid| {
                v.message().value().as_bytes() == &s.message.value.0[..] && v.message().header().block_hash() == s.message.header.block_hash
            });
        agree!(crate::borrowed::fulu::SignedBlindedBeaconBlockView, sf::SignedBlindedBeaconBlock, forks::fulu_signed_blinded_beacon_block(minimal),
            minimal, 4, 100, 3, |v: &crate::borrowed::fulu::SignedBlindedBeaconBlockView, s: &sf::SignedBlindedBeaconBlock| {
                v.message().body().execution_payload_header().transactions_root() == s.message.body.execution_payload_header.transactions_root
            });
        agree!(crate::borrowed::fulu::ExecutionPayloadAndBlobsBundleView, sf::ExecutionPayloadAndBlobsBundle,
            forks::fulu_execution_payload_and_blobs_bundle(minimal), minimal, 3, 20, 1,
            |v: &crate::borrowed::fulu::ExecutionPayloadAndBlobsBundleView, s: &sf::ExecutionPayloadAndBlobsBundle| {
                v.blobs_bundle().blobs().len() == s.blobs_bundle.blobs.len()
            });
    }
    agree!(crate::borrowed::electra::SignedValidatorRegistrationV1View, se::SignedValidatorRegistrationV1,
        forks::electra_signed_validator_registration_v1(false), false, 4, 20, 0,
        |v: &crate::borrowed::electra::SignedValidatorRegistrationV1View, s: &se::SignedValidatorRegistrationV1| {
            v.message().gas_limit() == s.message.gas_limit
        });
    agree!(crate::borrowed::gloas::BuilderPreferencesRequestView, sg::BuilderPreferencesRequest, forks::gloas_builder_preferences_request(false),
        false, 6, 100, 0, |v: &crate::borrowed::gloas::BuilderPreferencesRequestView, s: &sg::BuilderPreferencesRequest| {
            v.preferences().max_execution_payment() == s.preferences.max_execution_payment
                && v.auth().message().data().as_bytes() == &s.auth.message.data[..]
        });
}

/// 2^20 empty transactions, the most a payload holds: a 4 MiB offset table, checked in one linear pass with no
/// allocation, then one offset that falls back, refused as decode refuses it.
#[test]
fn a_million_empty_transactions_check_in_one_pass() {
    use crate::borrowed::fulu::BeaconBlockView;
    let schema = forks::fulu_beacon_block(false);
    let mut b = sf::BeaconBlock::ssz_decode(&schema.encode(&schema.default_value().unwrap()).unwrap(), false).unwrap();
    b.body.execution_payload.transactions = vec![crate::structs::Transaction(vec![]); 1 << 20];
    let mut bytes = b.ssz_encode(false).unwrap();
    let table = {
        let v = BeaconBlockView::check(&bytes, false).unwrap();
        let txs = v.body().execution_payload().transactions();
        assert_eq!(txs.len(), 1 << 20);
        assert!(txs.get((1 << 20) - 1).unwrap().as_bytes().is_empty() && txs.get(1 << 20).is_none());
        assert_eq!(Ok(v.hash_tree_root()), b.hash_tree_root(false));
        txs.as_bytes().as_ptr() as usize - bytes.as_ptr() as usize
    };
    let at = table + 4 * 777_777;
    bytes[at..at + 4].copy_from_slice(&(4u32 * (1 << 20) - 1).to_le_bytes());
    assert_eq!(BeaconBlockView::check(&bytes, false).err(), schema.decode(&bytes).err());
    assert_eq!(BeaconBlockView::check(&bytes, false).err(), Some(Error::Offset));
}
