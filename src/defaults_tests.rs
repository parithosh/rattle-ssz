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
