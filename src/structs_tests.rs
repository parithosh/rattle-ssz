use super::*;
use structs::deneb::{AttestationData, Checkpoint};

fn checkpoint_schema() -> Schema {
    Schema::Container(vec![Schema::Uint64, Schema::ByteVector(32)])
}

#[test]
fn checkpoint_matches_the_generic_codec() {
    let c = Checkpoint { epoch: 0x0102030405060708, root: [7; 32] };
    let schema = checkpoint_schema();
    let mut bytes = Vec::new();
    c.ssz_append(&mut bytes);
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
    let mut bytes = Vec::new();
    a.ssz_append(&mut bytes);
    assert_eq!(bytes, schema.encode(&a.to_value()).unwrap());
    assert_eq!(AttestationData::ssz_decode(&bytes), Ok(a));
    assert_eq!(a.hash_tree_root(), schema.hash_tree_root(&a.to_value()).unwrap());
    let mut longer = bytes.clone();
    longer.push(0);
    assert_eq!(AttestationData::ssz_decode(&longer), Err(Error::Length));
}
