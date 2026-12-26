use super::*;
use crate::chunked_toy::Wide;
use crate::hashing::Sha256;

// The roots are dynamic-ssz's (github.com/pk910/dynamic-ssz at 1f48646) for the Go struct
//   struct { A uint64; B []uint64 `ssz-max:"40"`; C [][32]byte `ssz-type:"list,uint256" ssz-max:"9"`; D []byte `ssz-size:"41"`
//            E []byte `ssz-type:"bitlist" ssz-max:"700"`; F []uint16 `ssz-type:"progressive-list"`; G P }
//   P struct { X uint16 `ssz-index:"1"`; Y []byte `ssz-index:"4" ssz-max:"90"` }
#[test]
fn roots_over_other_chunks() {
    let list = |s: Schema, n: usize| Schema::List(Box::new(s), n);
    let schema = Schema::Container(vec![
        Schema::Uint64,
        list(Schema::Uint64, 40),
        list(Schema::Uint256, 9),
        Schema::ByteVector(41),
        Schema::BitList(700),
        Schema::Progressive(Box::new(list(Schema::Uint16, usize::MAX)), vec![]),
        Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16, Schema::ByteList(90)])), vec![false, true, false, false, true]),
    ]);
    let wide = |a: u8, b: u8| { let mut x = [0; 32]; x[0] = a; x[31] = b; Value::Uint256(x) };
    let mut bits = vec![false; 407];
    bits[400] = true;
    let value = Value::Sequence(vec![
        Value::Uint64(7),
        Value::Sequence((0..13).map(|i| Value::Uint64(i * 1000)).collect()),
        Value::Sequence(vec![wide(1, 0), wide(2, 9)]),
        Value::Bytes((0..41).collect()),
        Value::Bits(bits),
        Value::Sequence((0..50).map(Value::Uint16).collect()),
        Value::Sequence(vec![Value::Uint16(513), Value::Bytes(vec![1, 2, 3])]),
    ]);
    let root = |n: usize| schema.hash_tree_root_chunked(&value, &Wide::new(n)).unwrap().iter().map(|b| format!("{b:02x}")).collect::<String>();
    assert_eq!(root(32), "fb59119fde32c591fc00b53cffccfb5ceb3ce468a5e4eb5e5a619b4410226164");
    assert_eq!(root(40), "4c83e50a9c29cbb0196e8c913c294c64e6ea3aa9b540c26594234f06b8288c6bdc02e03dc2dcfc2c");
    assert_eq!(root(64), "3b4854bb5ddc455993f05b3015c939f39f0f869640d7245c3cdadaf54c56d6824092bfcdb36ede921496815968eeea6c58da812e7ebccc1379e3063a368ee081");
    // Over 32-byte chunks it is SSZ's own root.
    assert_eq!(schema.hash_tree_root_chunked(&value, &Wide::new(32)).unwrap(), schema.hash_tree_root_with(&value, &Sha256).unwrap().to_vec());
    assert_eq!(schema.hash_tree_root_chunked(&Value::Uint8(1), &Wide::new(40)), Err(Error::Type));
}

#[test]
fn zero_subtrees_hash_once_for_a_chunked_root() {
    // As `zero_subtrees_hash_once_for_a_root`.
    let schema = Schema::List(Box::new(Schema::ByteList(1 << 60)), 1 << 20);
    let value = Value::Sequence((0..3_000u32).map(|i| Value::Bytes(i.to_le_bytes().to_vec())).collect());
    let start = std::time::Instant::now();
    let root = schema.hash_tree_root_chunked(&value, &Wide::new(32)).unwrap();
    assert_eq!(root[..], schema.hash_tree_root_with(&value, &Sha256).unwrap()[..]);
    assert!(start.elapsed().as_secs() < 10, "{:?}", start.elapsed());
}
