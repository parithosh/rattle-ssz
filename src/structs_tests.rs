use super::*;
use structs::deneb::{AttestationData, Checkpoint};

fn checkpoint_schema() -> Schema {
    Schema::Container(vec![Schema::Uint64, Schema::ByteVector(32)])
}

#[test]
fn checkpoint_matches_the_generic_codec() {
    let c = Checkpoint { epoch: 0x0102030405060708, root: [7; 32] };
    let schema = checkpoint_schema();
    let bytes = c.ssz_encode();
    assert_eq!(bytes, schema.encode(&c.to_value()).unwrap());
    assert_eq!(Checkpoint::ssz_decode(&bytes), Ok(c));
    assert_eq!(c.hash_tree_root(), schema.hash_tree_root(&c.to_value()).unwrap());
    assert_eq!(Checkpoint::ssz_decode(&bytes[1..]), Err(Error::Length));
}

#[test]
fn attestation_data_matches_the_generic_codec() {
    let a = AttestationData {
        slot: 9,
        index: u64::MAX,
        beacon_block_root: [3; 32],
        source: Checkpoint { epoch: 1, root: [1; 32] },
        target: Checkpoint { epoch: 2, root: [2; 32] },
    };
    let schema = Schema::Container(vec![
        Schema::Uint64, Schema::Uint64, Schema::ByteVector(32), checkpoint_schema(), checkpoint_schema(),
    ]);
    let bytes = a.ssz_encode();
    assert_eq!(bytes, schema.encode(&a.to_value()).unwrap());
    assert_eq!(AttestationData::ssz_decode(&bytes), Ok(a));
    assert_eq!(a.hash_tree_root(), schema.hash_tree_root(&a.to_value()).unwrap());
    let mut longer = bytes.clone();
    longer.push(0);
    assert_eq!(AttestationData::ssz_decode(&longer), Err(Error::Length));
}

use structs::deneb::{Attestation, Deposit, DepositData, SignedBeaconBlock, Withdrawal};
use structs::{Bitlist, Bitvector, DepositProof, Transaction};

/// A Deneb block with something in each kind of field: lists of fixed and variable items, bits, bytes.
fn busy_block(minimal: bool) -> SignedBeaconBlock {
    let schema = deneb::block(minimal);
    let empty = schema.encode(&schema.default_value().unwrap()).unwrap();
    let mut b = SignedBeaconBlock::ssz_decode(&empty, minimal).unwrap();
    let body = &mut b.message.body;
    body.attestations.push(Attestation {
        aggregation_bits: Bitlist::from_bytes(&[0b1010_0101, 0b0000_0110]).unwrap(),
        data: AttestationData {
            slot: 5,
            index: 1,
            beacon_block_root: [9; 32],
            source: Checkpoint { epoch: 3, root: [4; 32] },
            target: Checkpoint { epoch: 4, root: [5; 32] },
        },
        signature: [6; 96],
    });
    body.deposits.push(Deposit {
        proof: DepositProof::new(vec![[2; 32]; 33]).unwrap(),
        data: DepositData { pubkey: [1; 48], withdrawal_credentials: [3; 32], amount: 32_000_000_000, signature: [8; 96] },
    });
    let bits = if minimal { 32 } else { 512 };
    let mut sync = vec![0u8; bits / 8];
    sync[0] = 0b10;
    body.sync_aggregate.sync_committee_bits = Bitvector::from_bytes(&sync, bits).unwrap();
    body.execution_payload.extra_data = vec![0xee; 7];
    body.execution_payload.transactions = vec![Transaction(vec![1, 2, 3]), Transaction(vec![]), Transaction(vec![7; 100])];
    for i in 0..4 {
        body.execution_payload.withdrawals.push(Withdrawal { index: i, validator_index: 10 + i, address: [i as u8; 20], amount: 1 });
    }
    body.blob_kzg_commitments.push([0xc0; 48]);
    b
}

#[test]
fn a_block_matches_the_generic_codec_in_both_presets() {
    for minimal in [false, true] {
        let schema = deneb::block(minimal);
        let b = busy_block(minimal);
        let bytes = b.ssz_encode(minimal).unwrap();
        let value = schema.decode(&bytes).unwrap();
        assert_eq!(schema.encode(&value).unwrap(), bytes);
        assert_eq!(SignedBeaconBlock::ssz_decode(&bytes, minimal), Ok(b.clone()));
        let (Schema::Container(fields), Value::Sequence(items)) = (&schema, &value) else { panic!("block shape") };
        assert_eq!(b.message.hash_tree_root(minimal), fields[0].hash_tree_root(&items[0]));
        assert_eq!(b.hash_tree_root(minimal), schema.hash_tree_root(&value));
        // The other preset's sync bits have another width, so neither codec reads these bytes as one.
        assert!(SignedBeaconBlock::ssz_decode(&bytes, !minimal).is_err());
        assert!(deneb::block(!minimal).decode(&bytes).is_err());
    }
}

#[test]
fn a_block_refuses_what_the_generic_codec_refuses() {
    let bytes = busy_block(false).ssz_encode(false).unwrap();
    // The block's first offset, past the end; then one bit of every byte flipped in turn, sampled.
    let mut bad = bytes.clone();
    bad[0] = 0xff;
    assert!(SignedBeaconBlock::ssz_decode(&bad, false).is_err());
    assert!(deneb::block(false).decode(&bad).is_err());
    for i in (0..bytes.len()).step_by(7) {
        let mut flipped = bytes.clone();
        flipped[i] ^= 0x80;
        let ours = SignedBeaconBlock::ssz_decode(&flipped, false);
        let theirs = deneb::block(false).decode(&flipped);
        assert_eq!(ours.is_ok(), theirs.is_ok(), "byte {}", i);
        if let Ok(b) = ours {
            assert_eq!(b.ssz_encode(false).unwrap(), flipped);
        }
    }
    assert!(SignedBeaconBlock::ssz_decode(&bytes[..bytes.len() - 1], false).is_err());
}

#[test]
fn a_preset_limit_is_the_presets() {
    // Minimal allows 4 withdrawals a payload, mainnet 16.
    let mut b = busy_block(true);
    b.message.body.execution_payload.withdrawals.push(Withdrawal { index: 9, validator_index: 9, address: [9; 20], amount: 9 });
    assert!(b.ssz_encode(true).is_err());
    assert!(b.message.hash_tree_root(true).is_err());
    let mut m = busy_block(false);
    m.message.body.execution_payload.withdrawals = b.message.body.execution_payload.withdrawals.clone();
    assert!(m.ssz_encode(false).is_ok());
}
