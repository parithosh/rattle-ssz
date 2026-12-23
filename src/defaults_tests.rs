use super::*;

fn boxed(s: Schema) -> Box<Schema> {
    Box::new(s)
}

#[test]
fn default_values_and_their_encodings() {
    let cases = [
        (Schema::Bool, Value::Bool(false), vec![0]),
        (Schema::Uint16, Value::Uint16(0), vec![0, 0]),
        (Schema::Uint256, Value::Uint256([0; 32]), vec![0; 32]),
        (Schema::ByteVector(3), Value::Bytes(vec![0; 3]), vec![0; 3]),
        (Schema::ByteList(9), Value::Bytes(vec![]), vec![]),
        (Schema::BitVector(10), Value::Bits(vec![false; 10]), vec![0, 0]),
        // The delimiter bit is the whole encoding of an empty bitlist.
        (Schema::BitList(5), Value::Bits(vec![]), vec![1]),
        // A list's element needs no default.
        (Schema::List(boxed(Schema::Union(vec![(1, Schema::Bool)])), 4), Value::Sequence(vec![]), vec![]),
        (
            Schema::Container(vec![Schema::Uint64, Schema::ByteList(4), Schema::Bool]),
            Value::Sequence(vec![Value::Uint64(0), Value::Bytes(vec![]), Value::Bool(false)]),
            vec![0, 0, 0, 0, 0, 0, 0, 0, 13, 0, 0, 0, 0],
        ),
        (
            Schema::Vector(boxed(Schema::Container(vec![Schema::Uint16, Schema::BitList(3)])), 2),
            Value::Sequence(vec![
                Value::Sequence(vec![Value::Uint16(0), Value::Bits(vec![])]),
                Value::Sequence(vec![Value::Uint16(0), Value::Bits(vec![])]),
            ]),
            vec![8, 0, 0, 0, 15, 0, 0, 0, 0, 0, 6, 0, 0, 0, 1, 0, 0, 6, 0, 0, 0, 1],
        ),
        (
            Schema::Progressive(boxed(Schema::Container(vec![Schema::Uint8, Schema::Uint32])), vec![true, false, true]),
            Value::Sequence(vec![Value::Uint8(0), Value::Uint32(0)]),
            vec![0, 0, 0, 0, 0],
        ),
    ];
    for (schema, expected, wire) in cases {
        let value = schema.default_value().unwrap();
        assert_eq!(value, expected);
        assert_eq!(schema.encode(&value).unwrap(), wire);
        assert!(schema.is_zero(&value));
    }
}

// simple-serialize.md: the default of Union[type_0, type_1, ...] is default(type_0).
#[test]
fn legacy_unions_default_to_their_first_option() {
    let optional = Schema::Union(vec![(0, Schema::None), (1, Schema::Uint8)]);
    let sized = Schema::Union(vec![(0, Schema::Uint16), (1, Schema::Bool)]);
    let nested = Schema::Container(vec![Schema::Bool, Schema::Union(vec![(3, Schema::Vector(boxed(optional), 2)), (1, Schema::Bool)])]);
    let none = || Value::Selected(0, Box::new(Value::None));
    let cases = [
        (Schema::Union(vec![(0, Schema::None), (1, Schema::Uint8)]), none(), vec![0]),
        (sized, Value::Selected(0, Box::new(Value::Uint16(0))), vec![0, 0, 0]),
        (
            nested,
            Value::Sequence(vec![Value::Bool(false), Value::Selected(3, Box::new(Value::Sequence(vec![none(), none()])))]),
            vec![0, 5, 0, 0, 0, 3, 8, 0, 0, 0, 9, 0, 0, 0, 0, 0],
        ),
    ];
    for (schema, expected, wire) in cases {
        assert_eq!(schema.default_value(), Ok(crate::views::copy_value(&expected)));
        assert_eq!(schema.encode(&expected).unwrap(), wire);
        assert!(schema.is_zero(&expected));
    }
    let schema = Schema::Union(vec![(0, Schema::Uint8), (1, Schema::Uint8)]);
    assert!(!schema.is_zero(&Value::Selected(1, Box::new(Value::Uint8(0)))));
    // A first option without a default leaves the union without one.
    let compatible = Schema::CompatibleUnion(vec![(1, Schema::Uint8)]);
    assert_eq!(Schema::Union(vec![(0, compatible), (1, Schema::Uint8)]).default_value(), Err(Error::Type));
}

#[test]
fn schemas_without_defaults() {
    let union = || Schema::CompatibleUnion(vec![(1, Schema::Uint8), (2, Schema::Uint8)]);
    assert_eq!(union().default_value(), Err(Error::Type));
    assert_eq!(Schema::Vector(boxed(union()), 1).default_value(), Err(Error::Type));
    assert_eq!(Schema::Container(vec![Schema::Bool, union()]).default_value(), Err(Error::Type));
    assert_eq!(Schema::ByteVector(0).default_value(), Err(Error::Schema));
    assert_eq!(Schema::Container(vec![]).default_value(), Err(Error::Schema));
    assert_eq!(Schema::Progressive(boxed(Schema::Uint8), vec![true]).default_value(), Err(Error::Schema));
    assert!(!union().is_zero(&Value::CompatibleSelected(1, Box::new(Value::Uint8(0)))));
    assert!(!Schema::ByteVector(0).is_zero(&Value::Bytes(vec![])));
}

#[test]
fn only_the_default_is_zero() {
    let schema = Schema::Container(vec![Schema::Uint64, Schema::ByteList(4), Schema::BitVector(3)]);
    let zero = Value::Sequence(vec![Value::Uint64(0), Value::Bytes(vec![]), Value::Bits(vec![false; 3])]);
    assert!(schema.is_zero(&zero));
    for other in [
        Value::Sequence(vec![Value::Uint64(1), Value::Bytes(vec![]), Value::Bits(vec![false; 3])]),
        Value::Sequence(vec![Value::Uint64(0), Value::Bytes(vec![0]), Value::Bits(vec![false; 3])]),
        Value::Sequence(vec![Value::Uint64(0), Value::Bytes(vec![]), Value::Bits(vec![false, false, true])]),
        Value::Sequence(vec![Value::Uint32(0), Value::Bytes(vec![]), Value::Bits(vec![false; 3])]),
        Value::Sequence(vec![Value::Uint64(0), Value::Bytes(vec![])]),
        Value::Bytes(vec![]),
    ] {
        assert!(!schema.is_zero(&other));
    }
    assert!(Schema::Uint256.is_zero(&Value::Uint256([0; 32])));
    assert!(!Schema::Uint256.is_zero(&Value::Uint256([0, 1].iter().copied().chain([0; 30]).collect::<Vec<_>>().try_into().unwrap())));
    assert!(!Schema::Uint8.is_zero(&Value::Uint16(0)));
    assert!(!Schema::Bool.is_zero(&Value::Bool(true)));
}

// Each row: a type, a value at its bound, and a value past it. simple-serialize.md gives the bounds.
#[test]
fn a_value_fits_its_type_up_to_the_bound() {
    let bytes = |n: usize| Value::Bytes(vec![7; n]);
    let bits = |n: usize| Value::Bits(vec![true; n]);
    let numbers = |n: usize| Value::Sequence((0..n).map(|i| Value::Uint16(i as u16)).collect());
    let pair = || Schema::Container(vec![Schema::Uint8, Schema::List(boxed(Schema::Uint16), 2)]);
    let paired = |vs: Vec<Value>| Value::Sequence(vs);
    let tagged = || Schema::CompatibleUnion(vec![(1, Schema::Uint16), (3, Schema::Uint16)]);
    let cases = [
        (Schema::Uint16, Value::Uint16(65535), Value::Uint8(1)),
        (Schema::Uint128, Value::Uint128(1), Value::Uint256([0; 32])),
        (Schema::Uint256, Value::Uint256([255; 32]), Value::Uint128(0)),
        (Schema::ByteVector(3), bytes(3), bytes(2)),
        (Schema::ByteVector(3), bytes(3), bytes(4)),
        (Schema::ByteList(3), bytes(3), bytes(4)),
        (Schema::ByteList(3), bytes(0), bits(3)),
        (Schema::BitVector(9), bits(9), bits(8)),
        (Schema::BitVector(9), bits(9), bits(10)),
        (Schema::BitList(9), bits(9), bits(10)),
        (Schema::Vector(boxed(Schema::Uint16), 2), numbers(2), numbers(1)),
        (Schema::Vector(boxed(Schema::Uint16), 2), numbers(2), numbers(3)),
        (Schema::List(boxed(Schema::Uint16), 2), numbers(2), numbers(3)),
        // The last element alone is wrong.
        (Schema::List(boxed(Schema::Uint16), 2), numbers(0), Value::Sequence(vec![Value::Uint16(1), Value::Uint32(1)])),
        (Schema::Progressive(boxed(Schema::BitList(9)), vec![]), bits(9), bits(10)),
        (pair(), paired(vec![Value::Uint8(1), numbers(2)]), paired(vec![Value::Uint8(1)])),
        (pair(), paired(vec![Value::Uint8(1), numbers(2)]), paired(vec![Value::Uint8(1), numbers(3)])),
        (pair(), paired(vec![Value::Uint8(1), numbers(0)]), paired(vec![Value::Uint8(1), numbers(1), numbers(1)])),
        (Schema::Progressive(boxed(pair()), vec![true, false, true]), paired(vec![Value::Uint8(1), numbers(2)]), paired(vec![numbers(2), Value::Uint8(1)])),
        (tagged(), Value::CompatibleSelected(3, Box::new(Value::Uint16(9))), Value::CompatibleSelected(2, Box::new(Value::Uint16(9)))),
        (tagged(), Value::CompatibleSelected(1, Box::new(Value::Uint16(9))), Value::Selected(1, Box::new(Value::Uint16(9)))),
        (Schema::Union(vec![(0, Schema::None), (1, Schema::Bool)]), Value::Selected(0, Box::new(Value::None)), Value::Selected(1, Box::new(Value::None))),
    ];
    for (schema, good, bad) in cases {
        assert!(schema.fits(&good), "{good:?}");
        assert!(schema.encode(&good).is_ok(), "{good:?}");
        assert!(!schema.fits(&bad), "{bad:?}");
        assert!(schema.encode(&bad).is_err(), "{bad:?}");
    }
}
