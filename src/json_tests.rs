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
    // The specification does not say what the data of None is, so there is no document for it.
    assert_eq!(union.to_json(&Value::Selected(0, Box::new(Value::None))), Err(Error::Type));
    assert_eq!(union.to_json(&Value::Selected(2, Box::new(Value::Bool(true)))), Err(Error::Type));
    assert_eq!(union.to_json(&Value::CompatibleSelected(1, Box::new(Value::Bool(true)))), Err(Error::Type));
    let wrapped = Schema::Progressive(Box::new(Schema::Bool), vec![]);
    assert_eq!(wrapped.to_json(&Value::Bool(true)), Err(Error::Schema));
}

fn back(schema: &Schema, value: Value) {
    let doc = schema.to_json(&value).unwrap();
    assert_eq!(schema.from_json(&doc), Ok(value));
}

#[test]
fn read_back() {
    back(&Schema::Bool, Value::Bool(false));
    back(&Schema::Uint8, Value::Uint8(0));
    back(&Schema::Uint8, Value::Uint8(255));
    back(&Schema::Uint32, Value::Uint32(4_000_000_000));
    back(&Schema::Uint128, Value::Uint128(u128::MAX));
    back(&Schema::Uint256, Value::Uint256([0xff; 32]));
    let mut wide = [0u8; 32];
    wide[16] = 1;
    back(&Schema::Uint256, Value::Uint256(wide));
    back(&Schema::ByteVector(3), Value::Bytes(vec![0, 0x7f, 0xff]));
    back(&Schema::ByteList(4), Value::Bytes(vec![]));
    back(&Schema::BitVector(10), Value::Bits(vec![true, false, false, true, true, false, true, false, false, true]));
    back(&Schema::BitList(16), Value::Bits(vec![]));
    back(&Schema::BitList(16), Value::Bits(vec![true; 9]));
    let checkpoint = Schema::Container(vec![Schema::Uint64, Schema::ByteVector(2)]);
    back(&checkpoint, Value::Sequence(vec![Value::Uint64(9), Value::Bytes(vec![1, 2])]));
    let list = Schema::List(Box::new(Schema::List(Box::new(Schema::Uint16), 2)), 3);
    back(&list, Value::Sequence(vec![Value::Sequence(vec![]), Value::Sequence(vec![Value::Uint16(7), Value::Uint16(8)])]));
    let progressive = Schema::Progressive(Box::new(Schema::BitList(4)), vec![]);
    back(&progressive, Value::Bits(vec![false, true]));
}

#[test]
fn canonical_text() {
    assert_eq!(Schema::Uint8.from_json(&text("7")), Ok(Value::Uint8(7)));
    assert_eq!(Schema::Uint8.from_json(&text("07")), Err(Error::Type));
    assert_eq!(Schema::Uint8.from_json(&text("")), Err(Error::Type));
    assert_eq!(Schema::Uint8.from_json(&text("+7")), Err(Error::Type));
    assert_eq!(Schema::Uint8.from_json(&text("7 ")), Err(Error::Type));
    assert_eq!(Schema::Uint8.from_json(&text("256")), Err(Error::Overflow));
    assert_eq!(Schema::Uint64.from_json(&text("18446744073709551616")), Err(Error::Overflow));
    assert_eq!(Schema::Uint128.from_json(&text("340282366920938463463374607431768211456")), Err(Error::Overflow));
    assert_eq!(
        Schema::Uint256.from_json(&text("115792089237316195423570985008687907853269984665640564039457584007913129639936")),
        Err(Error::Overflow)
    );
    assert_eq!(Schema::Uint256.from_json(&text("1000")), Ok(Value::Uint256({ let mut b = [0u8; 32]; b[0] = 0xe8; b[1] = 3; b })));
    assert_eq!(Schema::ByteVector(1).from_json(&text("0xab")), Ok(Value::Bytes(vec![0xab])));
    assert_eq!(Schema::ByteVector(1).from_json(&text("0xAB")), Err(Error::Type));
    assert_eq!(Schema::ByteVector(1).from_json(&text("0Xab")), Err(Error::Type));
    assert_eq!(Schema::ByteVector(1).from_json(&text("ab")), Err(Error::Type));
    assert_eq!(Schema::ByteList(2).from_json(&text("0xabc")), Err(Error::Type));
    assert_eq!(Schema::ByteList(2).from_json(&text("0xzz")), Err(Error::Type));
    assert_eq!(Schema::ByteVector(2).from_json(&text("0xab")), Err(Error::Length));
    assert_eq!(Schema::ByteList(1).from_json(&text("0xabcd")), Err(Error::Length));
    // A padding bit above the fourth is set.
    assert_eq!(Schema::BitVector(4).from_json(&text("0x1d")), Err(Error::Type));
    assert_eq!(Schema::BitVector(4).from_json(&text("0x0d")), Ok(Value::Bits(vec![true, false, true, true])));
    assert_eq!(Schema::BitVector(9).from_json(&text("0x0d")), Err(Error::Length));
    // A bitlist needs its closing bit.
    assert_eq!(Schema::BitList(8).from_json(&text("0x00")), Err(Error::Type));
    assert_eq!(Schema::BitList(8).from_json(&text("0x")), Err(Error::Length));
    assert_eq!(Schema::BitList(8).from_json(&text("0x0b")), Ok(Value::Bits(vec![true, true, false])));
    assert_eq!(Schema::BitList(2).from_json(&text("0x0b")), Err(Error::Length));
    assert_eq!(Schema::BitList(8).from_json(&text("0x0b00")), Err(Error::Type));
}

#[test]
fn read_refusals() {
    assert_eq!(Schema::Bool.from_json(&text("true")), Err(Error::Type));
    assert_eq!(Schema::Uint8.from_json(&Json::Bool(true)), Err(Error::Type));
    let vector = Schema::Vector(Box::new(Schema::Bool), 2);
    assert_eq!(vector.from_json(&Json::Array(vec![Json::Bool(true)])), Err(Error::Length));
    assert_eq!(vector.from_json(&Json::Object(vec![Json::Bool(true), Json::Bool(true)])), Err(Error::Type));
    let pair = Schema::Container(vec![Schema::Bool, Schema::Uint8]);
    assert_eq!(pair.from_json(&Json::Object(vec![Json::Bool(true)])), Err(Error::Length));
    assert_eq!(pair.from_json(&Json::Object(vec![Json::Bool(true), text("x")])), Err(Error::Type));
    assert_eq!(pair.from_json(&Json::Object(vec![Json::Bool(true), text("1")])), Ok(Value::Sequence(vec![Value::Bool(true), Value::Uint8(1)])));
    let union = Schema::Union(vec![(0, Schema::None), (1, Schema::Bool)]);
    assert_eq!(union.from_json(&Json::Bool(true)), Err(Error::Type));
    let wrapped = Schema::Progressive(Box::new(Schema::Bool), vec![]);
    assert_eq!(wrapped.from_json(&Json::Bool(true)), Err(Error::Schema));
}

#[test]
fn compatible_unions() {
    let union = Schema::CompatibleUnion(vec![(1, Schema::Uint16), (2, Schema::List(Box::new(Schema::Bool), 2))]);
    let selected = |id: u8, v: Value| Value::CompatibleSelected(id, Box::new(v));
    let doc = |t: &str, d: Json| Json::Selection(t.as_bytes().to_vec(), Box::new(d));
    assert_eq!(union.to_json(&selected(1, Value::Uint16(258))), Ok(doc("1", text("258"))));
    assert_eq!(
        union.to_json(&selected(2, Value::Sequence(vec![Value::Bool(true)]))),
        Ok(doc("2", Json::Array(vec![Json::Bool(true)])))
    );
    back(&union, selected(1, Value::Uint16(0)));
    back(&union, selected(2, Value::Sequence(vec![])));
    // A selector the union does not declare, and a value of the wrong option.
    assert_eq!(union.to_json(&selected(3, Value::Uint16(1))), Err(Error::Type));
    assert_eq!(union.to_json(&selected(1, Value::Bool(true))), Err(Error::Type));
    assert_eq!(union.from_json(&doc("3", text("1"))), Err(Error::Type));
    // The selector is canonical decimal text, below 256.
    assert_eq!(union.from_json(&doc("01", text("1"))), Err(Error::Type));
    assert_eq!(union.from_json(&doc("", text("1"))), Err(Error::Type));
    assert_eq!(union.from_json(&doc("257", text("1"))), Err(Error::Overflow));
    // EIP-8016's selectors run from 1 to 127.
    assert_eq!(union.from_json(&doc("0", text("1"))), Err(Error::Type));
    assert_eq!(union.from_json(&doc("128", text("1"))), Err(Error::Overflow));
    let wide = Schema::CompatibleUnion(vec![(0, Schema::Bool), (200, Schema::Bool)]);
    assert_eq!(wide.to_json(&selected(0, Value::Bool(true))), Err(Error::Type));
    assert_eq!(wide.to_json(&selected(200, Value::Bool(true))), Err(Error::Type));
    assert_eq!(union.from_json(&doc("1", Json::Bool(true))), Err(Error::Type));
    assert_eq!(union.from_json(&text("1")), Err(Error::Type));
    assert_eq!(union.from_json(&doc("1", text("7"))), Ok(selected(1, Value::Uint16(7))));
}

// simple-serialize.md: Union[type_0, type_1, ...] is { "selector": string, "data": type_N }.
#[test]
fn legacy_unions() {
    let union = Schema::Union(vec![(0, Schema::Uint16), (1, Schema::List(Box::new(Schema::Bool), 2))]);
    let selected = |id: u8, v: Value| Value::Selected(id, Box::new(v));
    let doc = |t: &str, d: Json| Json::Selection(t.as_bytes().to_vec(), Box::new(d));
    assert_eq!(union.to_json(&selected(0, Value::Uint16(258))), Ok(doc("0", text("258"))));
    assert_eq!(
        union.to_json(&selected(1, Value::Sequence(vec![Value::Bool(true)]))),
        Ok(doc("1", Json::Array(vec![Json::Bool(true)])))
    );
    back(&union, selected(0, Value::Uint16(0)));
    back(&union, selected(1, Value::Sequence(vec![])));
    assert_eq!(union.to_json(&selected(1, Value::Uint16(1))), Err(Error::Type));
    assert_eq!(union.from_json(&doc("2", text("1"))), Err(Error::Type));
    assert_eq!(union.from_json(&doc("00", text("1"))), Err(Error::Type));
    assert_eq!(union.from_json(&doc("128", text("1"))), Err(Error::Overflow));
    let wide = Schema::Union(vec![(0, Schema::Bool), (200, Schema::Bool)]);
    assert_eq!(wide.to_json(&selected(200, Value::Bool(true))), Err(Error::Type));
    // The other options of a union with None have documents; None has none, in either direction.
    let optional = Schema::Union(vec![(0, Schema::None), (1, Schema::Bool)]);
    back(&optional, selected(1, Value::Bool(true)));
    assert_eq!(optional.from_json(&doc("0", Json::Object(vec![]))), Err(Error::Type));
}

#[test]
fn progressive_byte_lists() {
    // EIP-7916: ProgressiveByteList is ProgressiveList[byte], written as hex as a ByteList is.
    let schema = Schema::Progressive(Box::new(Schema::ByteList(4)), vec![]);
    assert_eq!(schema.to_json(&Value::Bytes(vec![1, 2])), Ok(text("0x0102")));
    assert_eq!(schema.to_json(&Value::Bytes(vec![0; 5])), Err(Error::Length));
    back(&schema, Value::Bytes(vec![0xde, 0xad, 0xbe]));
    back(&schema, Value::Bytes(vec![]));
    assert_eq!(schema.from_json(&text("0x0A")), Err(Error::Type));
    assert_eq!(schema.from_json(&text("0x0102030405")), Err(Error::Length));
}

#[test]
fn long_text_does_not_overflow() {
    // Comparing the text with what `to_json` writes takes one stack frame, not one for each character.
    let n = 1 << 20;
    let schema = Schema::ByteList(n);
    let value = Value::Bytes(vec![0xab; n]);
    let doc = schema.to_json(&value).unwrap();
    assert_eq!(schema.from_json(&doc), Ok(value));
}

// ---- objects by name

use crate::views::Names;

fn told(s: &str) -> NamedJson {
    NamedJson::Text(s.as_bytes().to_vec())
}

fn by_name(members: Vec<(&str, NamedJson)>) -> NamedJson {
    NamedJson::Object(members.into_iter().map(|(n, d)| (n.as_bytes().to_vec(), d)).collect())
}

fn names(fields: Vec<(&str, Names)>) -> Names {
    Names::Fields(fields.into_iter().map(|(n, s)| (n.as_bytes().to_vec(), s)).collect())
}

// The names over a document that `to_json` wrote, with each object's members turned round.
fn named(names: &Names, doc: &Json) -> NamedJson {
    match (names, doc) {
        (_, Json::Bool(b)) => NamedJson::Bool(*b),
        (_, Json::Text(t)) => NamedJson::Text(t.clone()),
        (Names::Items(item), Json::Array(ds)) => NamedJson::Array(ds.iter().map(|d| named(item, d)).collect()),
        (Names::Leaf, Json::Array(ds)) => NamedJson::Array(ds.iter().map(|d| named(names, d)).collect()),
        (Names::Fields(fs), Json::Object(ds)) => NamedJson::Object(fs.iter().zip(ds).rev().map(|(f, d)| (f.0.clone(), named(&f.1, d))).collect()),
        _ => panic!("names do not follow the document"),
    }
}

// A signed header as the beacon API writes it: data in named objects, one in the other.
#[test]
fn an_object_reads_by_name() {
    let checkpoint = || Schema::Container(vec![Schema::Uint64, Schema::ByteVector(2)]);
    let schema = Schema::Container(vec![checkpoint(), Schema::List(Box::new(checkpoint()), 4), Schema::Bool]);
    let point = || names(vec![("epoch", Names::Leaf), ("root", Names::Leaf)]);
    let fields = names(vec![("source", point()), ("votes", Names::Items(Box::new(point()))), ("slashed", Names::Leaf)]);
    let at = |epoch: &str, root: &str| by_name(vec![("root", told(root)), ("epoch", told(epoch))]);
    let doc = by_name(vec![("slashed", NamedJson::Bool(true)), ("votes", NamedJson::Array(vec![at("7", "0x0102"), at("8", "0x0304")])), ("source", at("5", "0x0506"))]);
    let value = |epoch, root: [u8; 2]| Value::Sequence(vec![Value::Uint64(epoch), Value::Bytes(root.to_vec())]);
    let expected = Value::Sequence(vec![value(5, [5, 6]), Value::Sequence(vec![value(7, [1, 2]), value(8, [3, 4])]), Value::Bool(true)]);
    assert_eq!(schema.from_named_json(&fields, &doc), Ok(expected));
}

#[test]
fn a_missing_or_unknown_member_is_refused() {
    let point = Schema::Container(vec![Schema::Uint64, Schema::Uint64]);
    let fields = names(vec![("epoch", Names::Leaf), ("slot", Names::Leaf)]);
    let read = |members: Vec<(&str, &str)>| point.from_named_json(&fields, &by_name(members.into_iter().map(|(n, d)| (n, told(d))).collect()));
    assert_eq!(read(vec![("slot", "2"), ("epoch", "1")]), Ok(Value::Sequence(vec![Value::Uint64(1), Value::Uint64(2)])));
    for refused in [
        vec![("epoch", "1")],
        vec![],
        vec![("epoch", "1"), ("slots", "2")],
        vec![("epoch", "1"), ("slo", "2")],
        vec![("epoch", "1"), ("slot", "2"), ("root", "3")],
        vec![("epoch", "1"), ("epoch", "1")],
        vec![("epoch", "1"), ("slot", "2"), ("slot", "2")],
    ] {
        assert_eq!(read(refused), Err(Error::Type));
    }
    // A member that is there but of the wrong kind has from_json's own error, and a lacking field one level down refuses the whole.
    assert_eq!(read(vec![("slot", "2"), ("epoch", "x")]), point.from_json(&Json::Object(vec![text("x"), text("2")])));
    let outer = Schema::List(Box::new(Schema::Container(vec![Schema::Uint64, Schema::Uint64])), 4);
    let items = Names::Items(Box::new(names(vec![("epoch", Names::Leaf), ("slot", Names::Leaf)])));
    let good = || by_name(vec![("slot", told("2")), ("epoch", told("1"))]);
    assert!(outer.from_named_json(&items, &NamedJson::Array(vec![good(), good()])).is_ok());
    assert_eq!(outer.from_named_json(&items, &NamedJson::Array(vec![good(), by_name(vec![("slot", told("2"))])])), Err(Error::Type));
    // Nothing orders the members of an object that the names say nothing of.
    assert_eq!(point.from_named_json(&Names::Leaf, &good()), Err(Error::Type));
}

#[test]
fn a_state_reads_by_name() {
    let schema = crate::forks::electra_beacon_state(true);
    let fields = crate::view_names::electra_beacon_state();
    let value = schema.default_value().unwrap();
    let doc = named(&fields, &schema.to_json(&value).unwrap());
    assert!(schema.from_named_json(&fields, &doc) == Ok(value));
}

#[test]
fn participation_flags_are_numbers() {
    let numbers = Json::Array(vec![text("0"), text("7")]);
    for minimal in [false, true] {
        for state in [forks::altair_beacon_state, forks::bellatrix_beacon_state, forks::capella_beacon_state,
            forks::deneb_beacon_state, forks::electra_beacon_state, forks::fulu_beacon_state] {
            let shipped = state(minimal);
            let schema = forks::participation_as_numbers(&shipped);
            let (Schema::Container(old), Schema::Container(new)) = (&shipped, &schema) else { panic!() };
            assert_eq!(old.len(), new.len());
            for i in [15, 16] {
                let flags = Value::Sequence(vec![Value::Uint8(0), Value::Uint8(7)]);
                assert_eq!(new[i].to_json(&flags), Ok(Json::Array(vec![text("0"), text("7")])));
                assert_eq!(new[i].from_json(&numbers), Ok(flags));
                assert_eq!(old[i].to_json(&Value::Bytes(vec![0, 7])), Ok(text("0x0007")));
            }
            let value = schema.default_value().unwrap();
            assert_eq!(schema.encode(&value), shipped.encode(&shipped.default_value().unwrap()));
        }
        // These two have no such byte lists.
        for state in [forks::phase0_beacon_state(minimal), forks::gloas_beacon_state(minimal)] {
            assert!(crate::codec::same_type(&forks::participation_as_numbers(&state), &state));
        }
    }
}

#[test]
fn long_numbers() {
    // Each digit took a step for each of the 32 bytes, and as many allocations.
    let max = "115792089237316195423570985008687907853269984665640564039457584007913129639935";
    let zeros = "0".repeat(1 << 21);
    let start = std::time::Instant::now();
    for (number, error) in [
        (zeros.clone(), Error::Type),
        (format!("{zeros}{max}"), Error::Type),
        (format!("{zeros}{max}0"), Error::Overflow),
        ("9".repeat(1 << 21), Error::Overflow),
        (format!("0{max}"), Error::Type),
        (max.replace("9935", "9936"), Error::Overflow),
    ] {
        assert_eq!(Schema::Uint256.from_json(&text(&number)), Err(error));
    }
    assert!(start.elapsed().as_secs() < 4, "{:?}", start.elapsed());
}
