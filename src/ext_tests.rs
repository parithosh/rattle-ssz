use super::*;
use crate::ext::{ExtSchema, ExtValue};

// Expected bytes and roots are dynamic-ssz's (github.com/pk910/dynamic-ssz at 1f48646, `WithExtendedTypes`), for
// the Go structs named in each test.

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

fn std(schema: Schema) -> ExtSchema {
    ExtSchema::Standard(schema)
}

fn check(schema: &ExtSchema, value: ExtValue, bytes: &str, root: &str) {
    let bytes = unhex(bytes);
    assert_eq!(schema.encode(&value).unwrap(), bytes);
    assert_eq!(schema.decode(&bytes).unwrap(), value);
    assert_eq!(schema.hash_tree_root(&value).unwrap().to_vec(), unhex(root));
}

/// struct { A int8; B int16; C int32; D int64; E float32; F float64 }
fn signed() -> ExtSchema {
    ExtSchema::Container(vec![
        ExtSchema::Int8,
        ExtSchema::Int16,
        ExtSchema::Int32,
        ExtSchema::Int64,
        ExtSchema::Float32,
        ExtSchema::Float64,
    ])
}

fn signed_value(a: i8, b: i16, c: i32, d: i64, e: u32, f: u64) -> ExtValue {
    ExtValue::Sequence(vec![
        ExtValue::Int8(a),
        ExtValue::Int16(b),
        ExtValue::Int32(c),
        ExtValue::Int64(d),
        ExtValue::Float32(e),
        ExtValue::Float64(f),
    ])
}

fn big(negative: bool, magnitude: &[u8]) -> ExtValue {
    ExtValue::BigInt(negative, magnitude.to_vec())
}

#[test]
fn signed_integers_and_floats() {
    // Signaling and payload-carrying NaNs keep their bits.
    check(
        &signed(),
        signed_value(-1, -300, -70000, i64::MIN, 0xffc0_0001, 0x7ff4_0000_0000_0123),
        "ffd4fe90eefeff00000000000000800100c0ff230100000000f47f",
        "29a57d57b66d49e9561390dccecac5a13b58d541045da716c4b99dc2163e3454",
    );
    check(
        &signed(),
        signed_value(127, 12345, 2147483647, 1234567890123, (-1.5f32).to_bits(), 52.52f64.to_bits()),
        "7f3930ffffff7fcb04fb711f0100000000c0bfc3f5285c8f424a40",
        "2b529d147464c7a6a5628f40c7b951b4e3a33f630b4b0a03ab1a698214a4150a",
    );
}

#[test]
fn packed_lists_and_vectors() {
    // struct { L []int64 `ssz-max:"5"`; V [3]float32; W []int8 `ssz-max:"40"` }
    let schema = ExtSchema::Container(vec![
        ExtSchema::List(Box::new(ExtSchema::Int64), 5),
        ExtSchema::Vector(Box::new(ExtSchema::Float32), 3),
        ExtSchema::List(Box::new(ExtSchema::Int8), 40),
    ]);
    let value = ExtValue::Sequence(vec![
        ExtValue::Sequence(vec![ExtValue::Int64(-1), ExtValue::Int64(2), ExtValue::Int64(-3)]),
        ExtValue::Sequence(vec![
            ExtValue::Float32(1.0f32.to_bits()),
            ExtValue::Float32(0.0f32.to_bits()),
            ExtValue::Float32(f32::INFINITY.to_bits()),
        ]),
        ExtValue::Sequence(vec![ExtValue::Int8(-128), ExtValue::Int8(127), ExtValue::Int8(0), ExtValue::Int8(-5)]),
    ]);
    check(
        &schema,
        value,
        "140000000000803f000000000000807f2c000000ffffffffffffffff0200000000000000fdffffffffffffff807f00fb",
        "966c14fb118b96aee7d5a14f9b556ed360bfecee67eb8869092b8ae5862837f0",
    );
}

#[test]
fn big_integers() {
    // struct { N big.Int `ssz-max:"64"`; K uint64 }
    let schema = ExtSchema::Container(vec![ExtSchema::BigInt(64), std(Schema::Uint64)]);
    let with = |n: ExtValue, k: u64| ExtValue::Sequence(vec![n, ExtValue::Standard(Value::Uint64(k))]);
    check(&schema, with(big(false, &[]), 7), "0c000000070000000000000000",
        "e9a4dd72e27eca97b09690d892491e7cbbe3bd0fe3c3f130ac8b0789ae2c8d06");
    check(&schema, with(big(true, &[1]), 7), "0c00000007000000000000000101",
        "da282c9d7a9020952f791bc55e01c1ad471d8c6446f768989a7a1af9e7602a18");
    check(&schema, with(big(false, &[0x0d, 0xe0, 0xb6, 0xb3, 0xa7, 0x64, 0x00, 0x00]), 42),
        "0c0000002a00000000000000000de0b6b3a7640000",
        "830a2e1a03197ae3d8e84063a039d4b56e8ed91146f07cffe06024de1e69dbe4");
    // A payload of more than one chunk.
    let long: Vec<u8> = (1..=0x27).collect();
    check(&schema, with(big(true, &long), 1),
        "0c0000000100000000000000010102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f2021222324252627",
        "27894fc04f1b0acb8176b85777d9a3b9741cd63c3e9aba01a1ae61fc0a870741");

    // struct { L []big.Int `ssz-max:"4"` }
    let list = ExtSchema::Container(vec![ExtSchema::List(Box::new(ExtSchema::BigInt(64)), 4)]);
    let mut two_256 = vec![1u8];
    two_256.extend([0u8; 32]);
    check(&list, ExtValue::Sequence(vec![ExtValue::Sequence(vec![big(false, &[5]), big(true, &two_256), big(false, &[])])]),
        "040000000c0000000e0000003000000000050101000000000000000000000000000000000000000000000000000000000000000000",
        "470abee270782eabdc0bacbfa0ed8ffb12c499a2d5d621d4dc30fec41e393d85");
}

/// struct { X *uint32; Y *int16; Z *Signed; B *big.Int }, each `ssz-type:"optional"`.
fn optionals() -> ExtSchema {
    ExtSchema::Container(vec![
        ExtSchema::Optional(Box::new(std(Schema::Uint32))),
        ExtSchema::Optional(Box::new(ExtSchema::Int16)),
        ExtSchema::Optional(Box::new(signed())),
        ExtSchema::Optional(Box::new(ExtSchema::BigInt(u32::MAX as usize))),
    ])
}

fn present(v: ExtValue) -> ExtValue {
    ExtValue::Present(Box::new(v))
}

#[test]
fn optional_values() {
    let all = ExtValue::Sequence(vec![
        present(ExtValue::Standard(Value::Uint32(1024))),
        present(ExtValue::Int16(-2)),
        present(signed_value(1, 2, 3, 4, 5.0f32.to_bits(), 6.0f64.to_bits())),
        present(big(true, &[77])),
    ]);
    check(&optionals(), all,
        "10000000150000001800000034000000010004000001feff010102000300000004000000000000000000a040000000000000184001014d",
        "f6e7329b97ef84332c7faec64cca65b1ad10465293450ee795df13a9ae80a7b5");
    let none = ExtValue::Sequence(vec![ExtValue::Absent, ExtValue::Absent, ExtValue::Absent, ExtValue::Absent]);
    check(&optionals(), none, "1000000011000000120000001300000000000000",
        "c78009fdf07fc56a11f122370658a353aaa542ed63e44c4bc15ff4cd105ab33c");
    // An absent value and a present zero differ on the wire and in the root.
    let zero = ExtValue::Sequence(vec![
        present(ExtValue::Standard(Value::Uint32(0))),
        ExtValue::Absent,
        ExtValue::Absent,
        ExtValue::Absent,
    ]);
    check(&optionals(), zero, "100000001500000016000000170000000100000000000000",
        "a2a92a4f05f7b160a2fa02399f40f129204e911482269f63d78fc81bb4a0c000");
}

#[test]
fn refusals() {
    let n = ExtSchema::BigInt(8);
    // A missing sign byte, a sign byte other than 0 and 1, a leading zero, a negative zero, over the limit.
    for bytes in [&[][..], &[2, 1], &[0, 0, 1], &[1], &[0, 1, 2, 3, 4, 5, 6, 7, 8]] {
        assert!(n.decode(bytes).is_err(), "{bytes:?}");
    }
    assert_eq!(n.decode(&[0]).unwrap(), big(false, &[]));
    assert!(n.encode(&big(false, &[0, 1])).is_err());
    assert!(n.encode(&big(true, &[])).is_err());
    assert!(n.encode(&big(false, &[1; 8])).is_err());

    // A presence flag other than 0 and 1, and bytes after an absent value.
    let o = ExtSchema::Optional(Box::new(ExtSchema::Int16));
    assert!(o.decode(&[2, 1, 0]).is_err());
    assert!(o.decode(&[0, 0]).is_err());
    assert!(o.decode(&[1, 0]).is_err());
    assert_eq!(o.decode(&[1, 0xfe, 0xff]).unwrap(), present(ExtValue::Int16(-2)));
    assert_eq!(o.decode(&[0]).unwrap(), ExtValue::Absent);

    // A value of another width or kind.
    assert!(ExtSchema::Int16.encode(&ExtValue::Int32(1)).is_err());
    assert!(ExtSchema::Float64.encode(&ExtValue::Int64(1)).is_err());
    assert!(ExtSchema::Int64.encode(&ExtValue::Standard(Value::Uint64(1))).is_err());
    assert!(ExtSchema::Int8.decode(&[1, 2]).is_err());
}

#[test]
fn standard_parts_are_unchanged() {
    // A schema of standard parts encodes and hashes as the standard schema does.
    let schema = Schema::Container(vec![Schema::Uint64, Schema::List(Box::new(Schema::Uint16), 9)]);
    let value = Value::Sequence(vec![Value::Uint64(9), Value::Sequence(vec![Value::Uint16(1), Value::Uint16(2)])]);
    let ext = ExtSchema::Container(vec![std(Schema::Uint64), std(Schema::List(Box::new(Schema::Uint16), 9))]);
    let ext_value = ExtValue::Sequence(vec![
        ExtValue::Standard(Value::Uint64(9)),
        ExtValue::Standard(Value::Sequence(vec![Value::Uint16(1), Value::Uint16(2)])),
    ]);
    let bytes = schema.encode(&value).unwrap();
    assert_eq!(ext.encode(&ext_value).unwrap(), bytes);
    assert_eq!(ext.decode(&bytes).unwrap(), ext_value);
    assert_eq!(ext.hash_tree_root(&ext_value).unwrap(), schema.hash_tree_root(&value).unwrap());
}

// A big integer is a variable-size part on the wire and 32 bytes for the root, so a schema can be too large for
// a root and not for an encoding.
#[test]
fn encodes_without_a_root() {
    let wide = ExtSchema::Vector(Box::new(ExtSchema::BigInt(8)), 1 << 27);
    let list = ExtSchema::List(Box::new(wide), 4);
    let empty = ExtValue::Sequence(vec![]);
    assert_eq!(list.encode(&empty), Ok(vec![]));
    assert_eq!(list.hash_tree_root(&empty), Err(Error::Overflow));
}
