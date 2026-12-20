use super::*;
use crate::json::{decimal, decimal_wide, hex};

fn text(s: &str) -> Json {
    Json::Text(s.as_bytes().to_vec())
}

#[test]
fn decimal_digits() {
    assert_eq!(decimal(0), b"0".to_vec());
    assert_eq!(decimal(7), b"7".to_vec());
    assert_eq!(decimal(10), b"10".to_vec());
    assert_eq!(decimal(1000), b"1000".to_vec());
    assert_eq!(decimal(u64::MAX as u128), b"18446744073709551615".to_vec());
    assert_eq!(decimal(u128::MAX), b"340282366920938463463374607431768211455".to_vec());
}

#[test]
fn wide_decimal_digits() {
    let mut n = [0u8; 32];
    assert_eq!(decimal_wide(&n), b"0".to_vec());
    n[0] = 0xe8;
    n[1] = 0x03;
    assert_eq!(decimal_wide(&n), b"1000".to_vec());
    // 2^128: one byte above the u128 range.
    let mut big = [0u8; 32];
    big[16] = 1;
    assert_eq!(decimal_wide(&big), b"340282366920938463463374607431768211456".to_vec());
    assert_eq!(
        decimal_wide(&[0xff; 32]),
        b"115792089237316195423570985008687907853269984665640564039457584007913129639935".to_vec()
    );
}

#[test]
fn hex_digits() {
    assert_eq!(hex(&[]), b"0x".to_vec());
    assert_eq!(hex(&[0x00, 0x0f, 0xa0, 0xff]), b"0x000fa0ff".to_vec());
}

#[test]
fn leaves() {
    assert_eq!(Schema::Bool.to_json(&Value::Bool(true)), Ok(Json::Bool(true)));
    assert_eq!(Schema::Uint8.to_json(&Value::Uint8(255)), Ok(text("255")));
    assert_eq!(Schema::Uint16.to_json(&Value::Uint16(258)), Ok(text("258")));
    assert_eq!(Schema::Uint64.to_json(&Value::Uint64(u64::MAX)), Ok(text("18446744073709551615")));
    let mut wide = [0u8; 32];
    wide[0] = 1;
    wide[31] = 0x80;
    // 2^255 + 1
    assert_eq!(
        Schema::Uint256.to_json(&Value::Uint256(wide)),
        Ok(text("57896044618658097711785492504343953926634992332820282019728792003956564819969"))
    );
    assert_eq!(Schema::ByteVector(2).to_json(&Value::Bytes(vec![0xde, 0xad])), Ok(text("0xdead")));
    assert_eq!(Schema::ByteList(4).to_json(&Value::Bytes(vec![])), Ok(text("0x")));
    // Bits are packed low bit first: 1, 0, 1, 1 is 0b1101.
    assert_eq!(Schema::BitVector(4).to_json(&Value::Bits(vec![true, false, true, true])), Ok(text("0x0d")));
    // A bitlist ends with its delimiter bit: 1, 1, 0, then 1 is 0b1011.
    assert_eq!(Schema::BitList(8).to_json(&Value::Bits(vec![true, true, false])), Ok(text("0x0b")));
    assert_eq!(Schema::BitList(8).to_json(&Value::Bits(vec![])), Ok(text("0x01")));
}

#[test]
fn composites() {
    let checkpoint = Schema::Container(vec![Schema::Uint64, Schema::ByteVector(4)]);
    let value = || Value::Sequence(vec![Value::Uint64(3), Value::Bytes(vec![1, 2, 3, 4])]);
    assert_eq!(checkpoint.to_json(&value()), Ok(Json::Object(vec![text("3"), text("0x01020304")])));

    let list = Schema::List(Box::new(checkpoint), 4);
    let two = Value::Sequence(vec![value(), value()]);
    let doc = Json::Object(vec![text("3"), text("0x01020304")]);
    let both = Json::Object(vec![text("3"), text("0x01020304")]);
    assert_eq!(list.to_json(&two), Ok(Json::Array(vec![doc, both])));
    assert_eq!(list.to_json(&Value::Sequence(vec![])), Ok(Json::Array(vec![])));

    let vector = Schema::Vector(Box::new(Schema::Bool), 2);
    assert_eq!(
        vector.to_json(&Value::Sequence(vec![Value::Bool(false), Value::Bool(true)])),
        Ok(Json::Array(vec![Json::Bool(false), Json::Bool(true)]))
    );

    // EIP-7916 and EIP-7495: progressive types are written as the plain ones.
    let progressive = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint16), 3)), vec![]);
    assert_eq!(
        progressive.to_json(&Value::Sequence(vec![Value::Uint16(1), Value::Uint16(2)])),
        Ok(Json::Array(vec![text("1"), text("2")]))
    );
    let fields = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Bool])), vec![true]);
    assert_eq!(fields.to_json(&Value::Sequence(vec![Value::Bool(true)])), Ok(Json::Object(vec![Json::Bool(true)])));
}

#[test]
fn refusals() {
    assert_eq!(Schema::Bool.to_json(&Value::Uint8(1)), Err(Error::Type));
    assert_eq!(Schema::Uint16.to_json(&Value::Uint8(1)), Err(Error::Type));
    assert_eq!(Schema::ByteVector(3).to_json(&Value::Bytes(vec![1, 2])), Err(Error::Length));
    assert_eq!(Schema::ByteList(1).to_json(&Value::Bytes(vec![1, 2])), Err(Error::Length));
    assert_eq!(Schema::BitVector(2).to_json(&Value::Bits(vec![true])), Err(Error::Length));
    assert_eq!(Schema::BitList(1).to_json(&Value::Bits(vec![true, true])), Err(Error::Length));
    let list = Schema::List(Box::new(Schema::Uint8), 1);
    assert_eq!(list.to_json(&Value::Sequence(vec![Value::Uint8(1), Value::Uint8(2)])), Err(Error::Length));
    assert_eq!(list.to_json(&Value::Sequence(vec![Value::Bool(true)])), Err(Error::Type));
    let pair = Schema::Container(vec![Schema::Bool, Schema::Bool]);
    assert_eq!(pair.to_json(&Value::Sequence(vec![Value::Bool(true)])), Err(Error::Length));
    let union = Schema::Union(vec![(0, Schema::None), (1, Schema::Bool)]);
    assert_eq!(union.to_json(&Value::Selected(1, Box::new(Value::Bool(true)))), Err(Error::Type));
    let wrapped = Schema::Progressive(Box::new(Schema::Bool), vec![]);
    assert_eq!(wrapped.to_json(&Value::Bool(true)), Err(Error::Schema));
}
