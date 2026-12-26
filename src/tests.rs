use super::*;

#[test]
fn uint64_vectors() {
    for (number, bytes) in [
        (0, [0; 8]),
        (1, [1, 0, 0, 0, 0, 0, 0, 0]),
        (1 << 63, [0, 0, 0, 0, 0, 0, 0, 128]),
        (u64::MAX, [255; 8]),
        (14354624986284130233, [185, 127, 105, 247, 94, 223, 53, 199]),
    ] {
        assert_eq!(encode_uint64(number), bytes);
        assert_eq!(decode_uint64(&bytes), Ok(number));
        assert_eq!(Schema::Uint64.decode(&bytes), Ok(Value::Uint64(number)));
    }
    for n in [0, 1, 7, 9, 16] {
        let bytes = vec![1; n];
        assert_eq!(decode_uint64(&bytes), Err(Error::Length));
        assert_eq!(Schema::Uint64.decode(&bytes), Err(Error::Length));
    }
}

fn block(slots: usize, limit: usize) -> Schema {
    Schema::Container(vec![
        Schema::Vector(Box::new(Schema::Uint16), slots),
        Schema::List(Box::new(Schema::ByteList(2)), limit),
        Schema::Bool,
        Schema::ByteList(4),
    ])
}

#[test]
fn preset_bounds_and_nested_relative_offsets() {
    let value = Value::Sequence(vec![
        Value::Sequence(vec![Value::Uint16(513), Value::Uint16(1027)]),
        Value::Sequence(vec![Value::Bytes(vec![]), Value::Bytes(vec![5, 6])]),
        Value::Bool(true),
        Value::Bytes(vec![7]),
    ]);
    let bytes = vec![
        1, 2, 3, 4, 13, 0, 0, 0, 1, 23, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 5, 6, 7,
    ];
    assert_eq!(block(2, 2).encode(&value).unwrap(), bytes);
    assert_eq!(block(2, 2).decode(&bytes).unwrap(), value);
    let schema = block(2, 2);
    let record = schema.unpack(&bytes).unwrap();
    assert_eq!(record.encode(), bytes);
    assert_eq!(record.expand(), value);
    assert_eq!(record.hash_tree_root(), schema.hash_tree_root(&value).unwrap());
    for schema in [block(1, 2), block(2, 1)] {
        assert!(schema.encode(&value).is_err());
        assert!(schema.decode(&bytes).is_err());
        assert!(schema.unpack(&bytes).is_err());
    }
}

#[test]
fn reject_bad_offsets() {
    let schema = Schema::List(Box::new(Schema::ByteList(10)), 3);
    assert_eq!(schema.decode(&[]), Ok(Value::Sequence(vec![])));
    assert_eq!(schema.decode(&[1]), Err(Error::Length));
    assert!(schema.unpack(&[1]).is_err());
    for bytes in [
        vec![0; 4],
        vec![5, 0, 0, 0, 0],
        vec![8, 0, 0, 0],
        vec![8, 0, 0, 0, 9, 0, 0, 0],
        vec![12, 0, 0, 0, 13, 0, 0, 0, 12, 0, 0, 0, 1],
    ] {
        assert_eq!(schema.decode(&bytes), Err(Error::Offset));
        assert!(schema.unpack(&bytes).is_err());
    }
    let field = Schema::Container(vec![Schema::ByteList(2)]);
    assert_eq!(field.decode(&[5, 0, 0, 0, 0]), Err(Error::Offset));
}

// EthLib's serializeFields order: a field's refusal first, then a value past the last field or a missing one, as a
// type mismatch (refine/Codec.antt, refuses_short and refuses_long).
#[test]
fn container_refusals_in_ethlib_order() {
    let schema = Schema::Container(vec![Schema::Uint16, Schema::ByteList(4)]);
    let encode = |items: Vec<Value>| schema.encode(&Value::Sequence(items));
    assert_eq!(encode(vec![Value::Uint16(258), Value::Bytes(vec![7, 9])]), Ok(vec![2, 1, 6, 0, 0, 0, 7, 9]));
    assert_eq!(encode(vec![Value::Uint16(258)]), Err(Error::Type));
    assert_eq!(encode(vec![]), Err(Error::Type));
    assert_eq!(encode(vec![Value::Uint16(258), Value::Bytes(vec![7, 9]), Value::Bool(true)]), Err(Error::Type));
    assert_eq!(encode(vec![Value::Uint16(258), Value::Bytes(vec![1, 2, 3, 4, 5]), Value::Bool(true)]), Err(Error::Length));
    assert_eq!(encode(vec![Value::Uint16(258), Value::Bytes(vec![1, 2, 3, 4, 5])]), Err(Error::Length));
    let vector = Schema::Vector(Box::new(Schema::Uint16), 2);
    assert_eq!(vector.encode(&Value::Sequence(vec![Value::Bool(true)])), Err(Error::Length));
    let list = Schema::List(Box::new(Schema::Uint16), 1);
    assert_eq!(list.encode(&Value::Sequence(vec![Value::Bool(true), Value::Bool(true)])), Err(Error::Length));
    assert_eq!(list.encode(&Value::Sequence(vec![Value::Bool(true)])), Err(Error::Type));
}

// EthLib's deserialize order (refine/Decode.antt, decode_kind): a header cut short is a length before any offset is
// read; a container with an offset has its fields written in place refused before its table; a list of
// variable-size elements shorter than one offset is a length.
#[test]
fn decode_refusals_in_ethlib_order() {
    let schema = Schema::Container(vec![Schema::Uint16, Schema::ByteList(4)]);
    assert_eq!(schema.decode(&[2, 1, 6, 0, 0, 0, 7, 9]), Ok(Value::Sequence(vec![Value::Uint16(258), Value::Bytes(vec![7, 9])])));
    // the header needs six bytes; the cut falls inside the offset
    assert_eq!(schema.decode(&[2, 1, 6, 0]), Err(Error::Length));
    assert_eq!(schema.decode(&[2, 1]), Err(Error::Length));
    assert!(schema.unpack(&[2, 1, 6, 0]).is_err());
    // a bad boolean in place and a bad offset: the boolean first
    let flagged = Schema::Container(vec![Schema::Bool, Schema::ByteList(4)]);
    assert_eq!(flagged.decode(&[2, 9, 0, 0, 0]), Err(Error::Boolean));
    assert_eq!(flagged.decode(&[1, 9, 0, 0, 0]), Err(Error::Offset));
    assert_eq!(flagged.decode(&[2, 5, 0, 0]), Err(Error::Length));
    // a list too long before a bad boolean in place: the boolean still first
    let late = Schema::Container(vec![Schema::ByteList(1), Schema::Bool]);
    assert_eq!(late.decode(&[5, 0, 0, 0, 2, 1, 2]), Err(Error::Boolean));
    assert_eq!(late.decode(&[5, 0, 0, 0, 1, 1, 2]), Err(Error::Length));
    assert_eq!(late.decode(&[5, 0, 0, 0, 1, 1]), Ok(Value::Sequence(vec![Value::Bytes(vec![1]), Value::Bool(true)])));
    // a container without an offset reads its fields in order
    let fixed = Schema::Container(vec![Schema::Bool, Schema::Bool]);
    assert_eq!(fixed.decode(&[2, 3]), Err(Error::Boolean));
    assert_eq!(fixed.decode(&[2]), Err(Error::Length));
    // a list of variable-size elements, non-empty and shorter than one offset
    let list = Schema::List(Box::new(Schema::ByteList(4)), 4);
    for short in [vec![4], vec![4, 0], vec![4, 0, 0]] {
        assert_eq!(list.decode(&short), Err(Error::Length));
    }
    assert_eq!(list.decode(&[4, 0, 0, 0]), Ok(Value::Sequence(vec![Value::Bytes(vec![])])));
    assert_eq!(list.decode(&[5, 0, 0, 0, 0]), Err(Error::Offset));
}

// The packed path refuses for the same reason as `decode`, wherever the two meet a fault in a different order.
#[test]
fn unpack_refusals_match_decode() {
    let plain = Schema::Container(vec![Schema::Uint16, Schema::ByteList(4)]);
    let flagged = Schema::Container(vec![Schema::Bool, Schema::ByteList(4)]);
    let late = Schema::Container(vec![Schema::ByteList(1), Schema::Bool]);
    let fixed = Schema::Container(vec![Schema::Bool, Schema::Bool]);
    let list = Schema::List(Box::new(Schema::ByteList(4)), 4);
    let nested = Schema::List(Box::new(Schema::Container(vec![Schema::ByteList(1), Schema::Bool])), 4);
    let cases: Vec<(&Schema, Vec<u8>, Option<Error>)> = vec![
        (&plain, vec![2, 1, 6, 0, 0, 0, 7, 9], None),
        (&plain, vec![2, 1, 6, 0], Some(Error::Length)),
        (&plain, vec![2, 1], Some(Error::Length)),
        (&flagged, vec![2, 9, 0, 0, 0], Some(Error::Boolean)),
        (&flagged, vec![1, 9, 0, 0, 0], Some(Error::Offset)),
        (&flagged, vec![2, 5, 0, 0], Some(Error::Length)),
        (&late, vec![5, 0, 0, 0, 2, 1, 2], Some(Error::Boolean)),
        (&late, vec![5, 0, 0, 0, 1, 1, 2], Some(Error::Length)),
        (&late, vec![5, 0, 0, 0, 1, 1], None),
        (&fixed, vec![2, 3], Some(Error::Boolean)),
        (&fixed, vec![2], Some(Error::Length)),
        (&list, vec![4, 0, 0], Some(Error::Length)),
        (&list, vec![5, 0, 0, 0, 0], Some(Error::Offset)),
        (&list, vec![4, 0, 0, 0], None),
        (&nested, vec![4, 0, 0, 0, 5, 0, 0, 0, 2, 1, 2], Some(Error::Boolean)),
        (&nested, vec![4, 0, 0, 0, 9, 0, 0, 0, 2], Some(Error::Boolean)),
    ];
    for (schema, bytes, refusal) in cases {
        assert_eq!(schema.decode(&bytes).err(), refusal);
        assert_eq!(schema.unpack(&bytes).err(), refusal);
    }
}

// A prepared schema reads as `unpack` does: the same records and the same refusals, whether its plan covers the
// schema or `fixed` checked it; an invalid schema is refused when it is prepared.
#[test]
fn prepared_unpack_matches_unpack() {
    let plain = Schema::Container(vec![Schema::Uint16, Schema::ByteList(4)]);
    let late = Schema::Container(vec![Schema::ByteList(1), Schema::Bool]);
    let nested = Schema::List(Box::new(Schema::Container(vec![Schema::ByteList(1), Schema::Bool, Schema::Uint8])), 4);
    let rows = Schema::List(Box::new(Schema::Container(vec![Schema::Uint8, Schema::Bool])), 4);
    let vector = Schema::Vector(Box::new(Schema::Container(vec![Schema::ByteVector(2), Schema::BitVector(3)])), 2);
    let union = Schema::Container(vec![Schema::Uint8, Schema::CompatibleUnion(vec![(1, Schema::Uint8)])]);
    let cases: Vec<(&Schema, Vec<u8>)> = vec![
        (&plain, vec![2, 1, 6, 0, 0, 0, 7, 9]),
        (&plain, vec![2, 1, 6, 0]),
        (&late, vec![5, 0, 0, 0, 2, 1, 2]),
        (&late, vec![5, 0, 0, 0, 1, 1]),
        (&nested, vec![4, 0, 0, 0, 6, 0, 0, 0, 1, 3, 2]),
        (&nested, vec![4, 0, 0, 0, 6, 0, 0, 0, 2, 3, 2]),
        (&nested, vec![4, 0, 0, 0, 9, 0, 0, 0, 2]),
        (&rows, vec![1, 0, 2, 1]),
        (&rows, vec![1, 2]),
        (&vector, vec![1, 2, 7, 3, 4, 5]),
        (&vector, vec![1, 2, 8, 3, 4, 5]),
        (&union, vec![9, 5, 0, 0, 0, 1, 7]),
        (&union, vec![9, 5, 0, 0, 0, 2, 7]),
    ];
    for (schema, bytes) in cases {
        let prepared = schema.prepare().unwrap();
        let once = schema.unpack(&bytes);
        let twice = prepared.unpack(&bytes);
        assert_eq!(once.is_ok(), twice.is_ok());
        match (once, twice) {
            (Ok(a), Ok(b)) => {
                assert_eq!(a.encode(), bytes);
                assert_eq!(b.encode(), bytes);
                assert_eq!(a.hash_tree_root(), b.hash_tree_root());
            }
            (Err(a), Err(b)) => assert_eq!(a, b),
            _ => unreachable!(),
        }
    }
    let empty = Schema::Container(vec![]);
    assert_eq!(empty.prepare().err(), empty.unpack(&[]).err());
    assert!(Schema::Vector(Box::new(Schema::Uint8), 0).prepare().is_err());
}

// The packed path holds compatible unions: a record keeps the union's bytes, and expands, writes and hashes as the
// value `decode` reads. It refuses what `decode` refuses, for the same reason.
#[test]
fn unpack_holds_compatible_unions() {
    let choice = || Schema::CompatibleUnion(vec![(1, Schema::Uint8), (2, Schema::Uint8)]);
    let pair = || Schema::Container(vec![Schema::Uint16, Schema::ByteList(4)]);
    let shaped = Schema::CompatibleUnion(vec![(1, pair()), (2, pair())]);
    let nested = Schema::CompatibleUnion(vec![(3, Schema::List(Box::new(choice()), 4))]);
    let holder = Schema::Container(vec![Schema::Bool, choice()]);
    let many = Schema::List(Box::new(choice()), 4);
    let top = choice();
    let held: Vec<(&Schema, Vec<u8>)> = vec![
        (&top, vec![1, 7]),
        (&top, vec![2, 7]),
        (&shaped, vec![2, 2, 1, 6, 0, 0, 0, 7, 9]),
        (&shaped, vec![1, 2, 1, 6, 0, 0, 0]),
        (&nested, vec![3]),
        (&nested, vec![3, 8, 0, 0, 0, 10, 0, 0, 0, 1, 7, 2, 9]),
        (&holder, vec![1, 5, 0, 0, 0, 1, 7]),
        (&many, vec![]),
        (&many, vec![4, 0, 0, 0, 1, 7]),
        (&many, vec![8, 0, 0, 0, 10, 0, 0, 0, 1, 7, 2, 9]),
    ];
    for (schema, bytes) in held {
        let value = schema.decode(&bytes).unwrap();
        let record = schema.unpack(&bytes).unwrap();
        assert_eq!(record.encode(), bytes);
        assert_eq!(record.expand(), value);
        assert_eq!(record.hash_tree_root(), schema.hash_tree_root(&value).unwrap());
    }
    // The selector changes the root, and only the last byte of its chunk: the option's root is the same.
    let one = top.unpack(&[1, 7]).unwrap().hash_tree_root();
    let two = top.unpack(&[2, 7]).unwrap().hash_tree_root();
    assert_ne!(one, two);
    assert_eq!(one, pair_of(&Schema::Uint8.unpack(&[7]).unwrap().hash_tree_root(), 1));
    assert_eq!(two, pair_of(&Schema::Uint8.unpack(&[7]).unwrap().hash_tree_root(), 2));
    // A union in a container is a variable field with its own record, which keeps its bytes whole.
    let record = holder.unpack(&[1, 5, 0, 0, 0, 2, 7]).unwrap();
    let field = record.variable(0).unwrap();
    assert_eq!(field.encode(), vec![2, 7]);
    assert_eq!(field.hash_tree_root(), two);
    assert!(field.variable(0).is_none());
    assert!(record.variable(1).is_none());
    let refused: Vec<(&Schema, Vec<u8>, Error)> = vec![
        (&top, vec![], Error::Length),
        (&top, vec![3, 7], Error::Type),
        (&top, vec![0, 7], Error::Type),
        (&top, vec![1], Error::Length),
        (&top, vec![1, 7, 7], Error::Length),
        (&shaped, vec![2, 2, 1, 7, 0, 0, 0, 7, 9], Error::Offset),
        (&shaped, vec![2, 2, 1, 6, 0, 0, 0, 1, 2, 3, 4, 5], Error::Length),
        (&nested, vec![3, 8, 0, 0, 0, 10, 0, 0, 0, 1, 7, 3, 9], Error::Type),
        (&holder, vec![1, 5, 0, 0, 0, 3, 7], Error::Type),
        (&holder, vec![2, 5, 0, 0, 0, 1, 7], Error::Boolean),
        (&holder, vec![2, 5, 0, 0, 0, 3, 7], Error::Boolean),
        (&holder, vec![1, 6, 0, 0, 0, 1, 7], Error::Offset),
        (&holder, vec![1, 5, 0, 0], Error::Length),
        (&many, vec![4, 0, 0, 0, 3, 7], Error::Type),
        (&many, vec![4, 0, 0], Error::Length),
    ];
    for (schema, bytes, refusal) in refused {
        assert_eq!(schema.decode(&bytes).err().as_ref(), Some(&refusal));
        assert_eq!(schema.unpack(&bytes).err().as_ref(), Some(&refusal));
    }
}

fn pair_of(left: &Root, selector: u8) -> Root {
    let mut right = [0; 32];
    right[0] = selector;
    crate::sha256::pair(*left, right)
}

// The packed path holds no legacy union. It refuses one as a schema where it reaches it, also as the option of a
// compatible union, after the faults it meets first. A union it never reaches, in an empty list, refuses nothing.
#[test]
fn unpack_refuses_unions_as_schemas() {
    let legacy = || Schema::Union(vec![(1, Schema::Uint8)]);
    let wrapped = Schema::CompatibleUnion(vec![(1, legacy())]);
    let holder = Schema::Container(vec![Schema::Bool, legacy()]);
    let many = Schema::List(Box::new(legacy()), 4);
    let top = legacy();
    // (schema, bytes, what `decode` refuses for, what `unpack` refuses for)
    let cases: Vec<(&Schema, Vec<u8>, Option<Error>, Option<Error>)> = vec![
        (&top, vec![1, 7], None, Some(Error::Schema)),
        (&top, vec![], Some(Error::Length), Some(Error::Schema)),
        (&top, vec![3, 7], Some(Error::Type), Some(Error::Schema)),
        (&wrapped, vec![1, 1, 7], None, Some(Error::Schema)),
        (&wrapped, vec![2, 1, 7], Some(Error::Type), Some(Error::Type)),
        (&wrapped, vec![], Some(Error::Length), Some(Error::Length)),
        (&holder, vec![1, 5, 0, 0, 0, 1, 7], None, Some(Error::Schema)),
        (&holder, vec![1, 5, 0, 0, 0, 3, 7], Some(Error::Type), Some(Error::Schema)),
        (&holder, vec![2, 5, 0, 0, 0, 1, 7], Some(Error::Boolean), Some(Error::Boolean)),
        (&holder, vec![1, 6, 0, 0, 0, 1, 7], Some(Error::Offset), Some(Error::Offset)),
        (&holder, vec![1, 5, 0, 0], Some(Error::Length), Some(Error::Length)),
        (&many, vec![], None, None),
        (&many, vec![4, 0, 0, 0, 1, 7], None, Some(Error::Schema)),
        (&many, vec![4, 0, 0], Some(Error::Length), Some(Error::Length)),
    ];
    for (schema, bytes, decoded, unpacked) in cases {
        assert_eq!(schema.decode(&bytes).err(), decoded);
        assert_eq!(schema.unpack(&bytes).err(), unpacked);
    }
    // A schema with a fault is refused for it first, by both, whatever the bytes are: here a union without options.
    let empty = Schema::CompatibleUnion(vec![]);
    let around = Schema::Container(vec![Schema::Bool, Schema::CompatibleUnion(vec![])]);
    for bad in [&empty, &around] {
        for bytes in [vec![], vec![2, 9, 0, 0, 0]] {
            assert_eq!(bad.decode(&bytes).err(), Some(Error::Schema));
            assert_eq!(bad.unpack(&bytes).err(), Some(Error::Schema));
        }
    }
}

#[test]
fn reject_wrong_shapes_and_widths() {
    assert_eq!(Schema::Bool.decode(&[2]), Err(Error::Boolean));
    assert_eq!(Schema::Uint8.encode(&Value::Bool(true)), Err(Error::Type));
    assert_eq!(Schema::ByteVector(0).decode(&[]), Err(Error::Schema));
    let list = Schema::List(Box::new(Schema::Uint32), 1);
    assert_eq!(list.decode(&[0; 3]), Err(Error::Length));
    assert_eq!(list.decode(&[0; 8]), Err(Error::Length));
    assert_eq!(
        list.decode(&[1, 2, 3, 4]),
        Ok(Value::Sequence(vec![Value::Uint32(0x04030201)]))
    );
    let huge = Schema::Vector(Box::new(Schema::Uint64), usize::MAX);
    assert_eq!(huge.decode(&[]), Err(Error::Overflow));
}

#[test]
fn bit_delimiter_and_padding() {
    let list = Schema::BitList(16);
    let full = Value::Bits(vec![true; 16]);
    assert_eq!(list.encode(&full).unwrap(), vec![255, 255, 1]);
    assert_eq!(list.decode(&[255, 255, 1]).unwrap(), full);
    assert_eq!(list.decode(&[1]), Ok(Value::Bits(vec![])));
    let mixed = Value::Bits(vec![true, false, false, true, true, false, true, false, false, true]);
    assert_eq!(list.encode(&mixed).unwrap(), vec![0x59, 0x06]);
    assert_eq!(Schema::BitVector(10).encode(&mixed).unwrap(), vec![0x59, 0x02]);
    assert_eq!(list.decode(&[0x59, 0x06]), Ok(mixed));
    assert!(list.decode(&[1, 0]).is_err());
    assert!(list.decode(&[0, 0, 2]).is_err());
    assert!(Schema::BitVector(3).decode(&[8]).is_err());
}

#[test]
fn official_uint64_list_root_and_proof() {
    let schema = Schema::List(Box::new(Schema::Uint64), 32);
    let items = Value::Sequence(vec![Value::Uint64(1), Value::Uint64(2), Value::Uint64(3)]);
    let root = [
        0xea, 0xc5, 0x41, 0xed, 0x75, 0xad, 0xd5, 0x96, 0xf3, 0x4e, 0x7d, 0x49, 0x1f, 0x51, 0x23,
        0x97, 0xad, 0x78, 0xe7, 0x31, 0x26, 0xdb, 0x30, 0x50, 0x5a, 0xc6, 0x11, 0xea, 0x7e, 0xec,
        0xa0, 0x9c,
    ];
    let tree = schema.tree(&items).unwrap();
    assert_eq!(
        schema
            .unpack(&schema.encode(&items).unwrap())
            .unwrap()
            .hash_tree_root(),
        root
    );
    assert_eq!(tree.root(), root);
    let mut proof = tree.prove(16).unwrap();
    assert!(proof.verify(16, root));
    assert!(!proof.verify(17, root));
    assert!(!proof.verify(8, root));
    proof.leaf[0] ^= 1;
    assert!(!proof.verify(16, root));
    assert!(tree.prove(3).unwrap().verify(3, root));
    assert!(tree.prove(0).is_none());
    assert!(tree.prove(1).is_none());
    assert!(!Proof { leaf: root, siblings: vec![] }.verify(1, root));
    assert!(tree.prove_many(&[1]).is_none());
    assert!(!MultiProof { leaves: vec![root], helpers: vec![] }.verify(&[1], root));
    assert!(tree.prove(32).is_none());
    let padded = tree.prove(23).unwrap();
    assert_eq!(padded.leaf, [0; 32]);
    assert_eq!(padded.siblings.len(), 4);
    assert!(padded.verify(23, root));
    assert!(tree.prove(46).is_none());
    assert!(tree.prove(24).is_none());

    let indices = [23, 3, 16, 17];
    let mut multi = tree.prove_many(&indices).unwrap();
    assert_eq!(multi.leaves[0], padded.leaf);
    assert_eq!(multi.leaves[1], tree.prove(3).unwrap().leaf);
    assert!(multi.verify(&indices, root));
    assert!(!multi.verify(&[23, 16, 3, 17], root));
    multi.helpers.push([0; 32]);
    assert!(!multi.verify(&indices, root));
    assert!(tree.prove_many(&[]).is_none());
    assert!(tree.prove_many(&[16, 16]).is_none());
    assert!(tree.prove_many(&[16, 4]).is_none());
    assert!(tree.prove_many(&[3, 24]).is_none());
}

#[test]
fn packed_empty_list_does_not_visit_unsupported_items() {
    let union = Schema::Union(vec![(1, Schema::Uint8)]);
    let schema = Schema::Container(vec![Schema::List(Box::new(union), 2), Schema::Uint16]);
    let bytes = [6, 0, 0, 0, 0x34, 0x12];
    let value = Value::Sequence(vec![Value::Sequence(vec![]), Value::Uint16(0x1234)]);
    let packed = schema.unpack(&bytes).unwrap();
    assert_eq!(packed.hash_tree_root(), schema.hash_tree_root(&value).unwrap());
    // The same list with a valid union value needs an unsupported child.
    let nonempty = [6, 0, 0, 0, 0x34, 0x12, 4, 0, 0, 0, 1, 7];
    assert!(schema.decode(&nonempty).is_ok());
    assert!(schema.unpack(&nonempty).is_err());
}

#[test]
fn packed_rows_recompute_changed_subtrees() {
    let row = Schema::Container(vec![
        Schema::Uint8,
        Schema::Bool,
        Schema::Uint16,
        Schema::BitVector(3),
    ]);
    let list = Schema::List(Box::new(row), 128);
    let mut bytes = vec![0; 5 * 35];
    // At the cache threshold, reuse the entire first row, then change only
    // the high byte of the third field, including a return to the old value.
    for i in 0..8 {
        bytes[i * 5] = 17;
    }
    bytes[5 * 6 + 3] = 1;
    let eight = &bytes[..40];
    assert_eq!(
        list.unpack(eight).unwrap().hash_tree_root(),
        list.tree(&list.decode(eight).unwrap()).unwrap().root()
    );
    for i in 0..35 {
        bytes[i * 5] = i as u8;
        bytes[i * 5 + 1] = (i / 9 % 2) as u8;
        bytes[i * 5 + 3] = (i / 4) as u8;
    }
    bytes[174] = 7;
    let record = list.unpack(&bytes).unwrap();
    assert_eq!(
        record.hash_tree_root(),
        list.tree(&list.decode(&bytes).unwrap()).unwrap().root()
    );
    bytes[174] = 8;
    assert!(list.unpack(&bytes).is_err());
    bytes[174] = 0;
    bytes[171] = 2;
    assert!(list.unpack(&bytes).is_err());
}

#[test]
fn packed_uniform_chunks_and_padding() {
    for chunks in [16, 17, 23, 31, 32, 33] {
        let input = vec![37; chunks * 32];
        for limit in [chunks * 32, 2048] {
            let schema = Schema::ByteList(limit);
            assert_eq!(
                schema.unpack(&input).unwrap().hash_tree_root(),
                schema.hash_tree_root(&Value::Bytes(input.clone())).unwrap()
            );
        }
    }
}

#[test]
fn packed_wide_groups_match_the_tree() {
    // Every group size of a level: one pair, the eight lanes, part of the sixteen, and sixteen with a rest.
    // A short group leaves lanes that still hold the group before it.
    for chunks in 1..=70 {
        let input: Vec<u8> = (0..chunks * 32 - 5).map(|i| (i * 131 + i / 7) as u8).collect();
        let schema = Schema::ByteList(4096);
        assert_eq!(
            schema.unpack(&input).unwrap().hash_tree_root(),
            schema.hash_tree_root(&Value::Bytes(input.clone())).unwrap(),
            "{chunks} chunks"
        );
    }
}

#[test]
fn packed_roots_agree_through_the_wide_kernel_and_the_eight_lanes() {
    // Every build has both ways, and picks one. Here each runs, whichever the build picks.
    for chunks in 1..=70 {
        let input: Vec<u8> = (0..chunks * 32 - 5).map(|i| (i * 197 + i / 5) as u8).collect();
        let schema = Schema::ByteList(4096);
        let packed = schema.unpack(&input).unwrap();
        let root = schema.hash_tree_root(&Value::Bytes(input.clone())).unwrap();
        assert_eq!(packed.root_with(true), root, "{chunks} chunks, wide");
        assert_eq!(packed.root_with(false), root, "{chunks} chunks, eight lanes");
    }
}

/// consensus-specs simple-serialize.md, Union: the selector is the option's index, so data may sit at selector 0
/// when the first option is not None. Roots from hashlib: sha256(root(value) ++ selector as a uint64 chunk).
#[test]
fn legacy_union_data_at_selector_zero() {
    let one = Schema::Union(vec![(0, Schema::Uint64)]);
    let v = Value::Selected(0, Box::new(Value::Uint64(0x0102030405060708)));
    let bytes = vec![0, 8, 7, 6, 5, 4, 3, 2, 1];
    assert_eq!(one.encode(&v).unwrap(), bytes);
    assert_eq!(one.decode(&bytes).unwrap(), v);
    assert_eq!(one.hash_tree_root(&v).unwrap(), [
        52, 252, 241, 78, 242, 151, 34, 150, 23, 226, 193, 95, 74, 85, 219, 203, 163, 15, 10, 214, 142, 53, 192, 138,
        25, 209, 181, 193, 118, 186, 8, 10,
    ]);
    assert_eq!(one.decode(&[1, 0, 0, 0, 0, 0, 0, 0, 0]), Err(Error::Type));
    assert_eq!(one.decode(&[0, 1]), Err(Error::Length));

    let two = Schema::Union(vec![(0, Schema::Uint64), (1, Schema::Uint32)]);
    let a = Value::Selected(0, Box::new(Value::Uint64(9)));
    let b = Value::Selected(1, Box::new(Value::Uint32(7)));
    assert_eq!(two.encode(&a).unwrap(), vec![0, 9, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(two.encode(&b).unwrap(), vec![1, 7, 0, 0, 0]);
    assert_eq!(two.decode(&[1, 7, 0, 0, 0]).unwrap(), b);
    assert_eq!(two.hash_tree_root(&a).unwrap(), [
        126, 209, 199, 42, 10, 11, 186, 64, 209, 189, 14, 211, 140, 250, 107, 142, 135, 132, 31, 182, 76, 81, 135, 35,
        241, 216, 200, 43, 9, 16, 113, 115,
    ]);
    assert_eq!(two.hash_tree_root(&b).unwrap(), [
        27, 188, 2, 69, 201, 172, 73, 227, 9, 107, 53, 26, 211, 102, 133, 77, 98, 213, 53, 110, 230, 236, 113, 29,
        162, 235, 230, 87, 211, 87, 24, 178,
    ]);
    // Several selectors may share a type.
    let same = Schema::Union(vec![(0, Schema::Uint8), (1, Schema::Uint8)]);
    assert_eq!(same.decode(&[1, 5]).unwrap(), Value::Selected(1, Box::new(Value::Uint8(5))));

    // Still refused: a selector used twice, one above 127, None after data, and a compatible union at 0.
    let data = Value::Selected(0, Box::new(Value::Uint8(1)));
    for bad in [
        Schema::Union(vec![(0, Schema::Uint8), (0, Schema::Uint16)]),
        Schema::Union(vec![(0, Schema::Uint8), (128, Schema::Uint16)]),
        Schema::Union(vec![(0, Schema::Uint8), (1, Schema::None)]),
    ] {
        assert_eq!(bad.encode(&data), Err(Error::Schema));
        assert_eq!(bad.decode(&[0, 1]), Err(Error::Schema));
    }
    assert_eq!(Schema::CompatibleUnion(vec![(0, Schema::Uint8)]).decode(&[0, 1]), Err(Error::Schema));
}

#[test]
fn legacy_union_none_option() {
    let schema = Schema::Union(vec![
        (0, Schema::None),
        (1, Schema::Uint8),
        (2, Schema::Uint16),
    ]);
    let none = Value::Selected(0, Box::new(Value::None));
    let zero_root = [
        245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35,
        32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75,
    ];
    assert_eq!(schema.encode(&none).unwrap(), vec![0]);
    assert_eq!(schema.decode(&[0]).unwrap(), none);
    assert_eq!(schema.hash_tree_root(&none).unwrap(), zero_root);
    assert_eq!(schema.tree(&none).unwrap().root(), zero_root);
    assert_eq!(schema.tree(&none).unwrap().prove(2).unwrap().leaf, [0; 32]);
    assert!(schema.decode(&[0, 0]).is_err());
    assert_eq!(
        schema.encode(&Value::Selected(0, Box::new(Value::Uint8(1)))),
        Err(Error::Type)
    );

    let one = Value::Selected(1, Box::new(Value::Uint8(7)));
    let one_root = [
        27, 188, 2, 69, 201, 172, 73, 227, 9, 107, 53, 26, 211, 102, 133, 77, 98, 213, 53, 110,
        230, 236, 113, 29, 162, 235, 230, 87, 211, 87, 24, 178,
    ];
    assert_eq!(schema.encode(&one).unwrap(), vec![1, 7]);
    assert_eq!(schema.decode(&[1, 7]).unwrap(), one);
    assert_eq!(schema.hash_tree_root(&one).unwrap(), one_root);
    assert_eq!(
        schema.encode(&Value::Selected(1, Box::new(Value::None))),
        Err(Error::Type)
    );

    let two = Value::Selected(2, Box::new(Value::Uint16(0x1234)));
    let two_root = [
        57, 107, 137, 136, 155, 54, 15, 58, 181, 152, 201, 245, 94, 39, 195, 158, 117, 139, 165,
        55, 240, 65, 19, 25, 190, 99, 30, 95, 2, 112, 242, 44,
    ];
    assert_eq!(schema.encode(&two).unwrap(), vec![2, 0x34, 0x12]);
    assert_eq!(schema.decode(&[2, 0x34, 0x12]).unwrap(), two);
    assert_eq!(schema.hash_tree_root(&two).unwrap(), two_root);

    for bad in [
        Schema::Union(vec![(1, Schema::Uint8), (0, Schema::None)]),
        Schema::Union(vec![(0, Schema::Uint8), (0, Schema::None)]),
        Schema::Union(vec![(0, Schema::None)]),
        Schema::Union(vec![(1, Schema::None), (2, Schema::Uint8)]),
        Schema::Union(vec![(1, Schema::None)]),
    ] {
        assert_eq!(bad.decode(&[0]), Err(Error::Schema));
        assert_eq!(bad.encode(&none), Err(Error::Schema));
        assert_eq!(bad.hash_tree_root(&none), Err(Error::Schema));
    }
    assert_eq!(Schema::None.decode(&[]), Ok(Value::None));
    assert_eq!(Schema::None.decode(&[0]), Err(Error::Length));
    assert_eq!(Schema::None.encode(&Value::None), Ok(vec![]));
    assert_eq!(Schema::None.encode(&Value::Bool(true)), Err(Error::Type));
}

// simple-serialize.md: "The None type option in a Union type is only legal as the first option".
#[test]
fn none_only_in_legacy_unions() {
    use crate::expr::copy_schema;
    let hold = |s: Schema| vec![
        Schema::Container(vec![copy_schema(&s)]),
        Schema::Container(vec![Schema::Uint8, copy_schema(&s), Schema::Bool]),
        Schema::List(Box::new(copy_schema(&s)), 4),
        Schema::Vector(Box::new(copy_schema(&s)), 1),
        Schema::Progressive(Box::new(Schema::List(Box::new(copy_schema(&s)), 4)), vec![]),
        Schema::Progressive(Box::new(Schema::Container(vec![copy_schema(&s)])), vec![true]),
    ];
    let one = || Value::Sequence(vec![Value::None]);
    for bad in hold(Schema::None) {
        assert_eq!(bad.fixed(), Err(Error::Schema));
        assert_eq!(bad.encode(&one()), Err(Error::Schema));
        assert_eq!(bad.decode(&[]), Err(Error::Schema));
        assert_eq!(bad.hash_tree_root(&one()), Err(Error::Schema));
        assert_eq!(bad.unpack(&[]).err(), Some(Error::Schema));
        assert_eq!(bad.default_value(), Err(Error::Schema));
        assert_eq!(Schema::Union(vec![(0, Schema::None), (1, bad)]).fixed(), Err(Error::Schema));
    }
    // An optional value stands anywhere.
    for good in hold(Schema::Union(vec![(0, Schema::None), (1, Schema::Uint8)])) {
        assert!(good.fixed().is_ok());
    }
}

// simple-serialize.md: types are compatible with themselves, and "all other types are incompatible", which leaves a
// legacy union compatible only with itself.
#[test]
fn legacy_unions_in_compatible_unions() {
    let optional = || Schema::Union(vec![(0, Schema::None), (1, Schema::Uint64)]);
    let limited = |n: usize| Schema::Union(vec![(0, Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint8), n)), vec![])), (1, Schema::Bool)]);
    let pair = |a: Schema, b: Schema| Schema::CompatibleUnion(vec![(1, a), (2, b)]);
    let deep = |s: Schema| Schema::Container(vec![Schema::Vector(Box::new(s), 2)]);
    // A progressive list has no limit in SSZ: our bound on it does not make another type.
    for good in [pair(optional(), optional()), pair(deep(optional()), deep(optional())), pair(limited(4), limited(9))] {
        assert_eq!(good.fixed(), Ok(None));
    }
    let schema = pair(optional(), optional());
    let value = Value::CompatibleSelected(2, Box::new(Value::Selected(0, Box::new(Value::None))));
    assert_eq!(schema.encode(&value), Ok(vec![2, 0]));
    assert_eq!(schema.decode(&[2, 0]), Ok(value));

    let one = || Schema::Union(vec![(0, Schema::Uint64)]);
    let two = || Schema::Union(vec![(0, Schema::Uint64), (1, Schema::Uint64)]);
    let moved = Schema::Union(vec![(0, Schema::Uint64), (2, Schema::Uint64)]);
    let bytes = Schema::Union(vec![(0, Schema::Vector(Box::new(Schema::Uint8), 4))]);
    let alias = Schema::Union(vec![(0, Schema::ByteVector(4))]);
    for bad in [pair(one(), two()), pair(two(), one()), pair(two(), moved), pair(bytes, alias), pair(deep(one()), deep(two()))] {
        assert_eq!(bad.fixed(), Err(Error::Schema));
    }
}

#[test]
fn compatible_union_rules_and_progressive_byte_list() {
    let byte_list = || Schema::Progressive(Box::new(Schema::ByteList(usize::MAX)), vec![]);
    let list_of_bytes = || Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint8), usize::MAX)), vec![]);
    let schema = Schema::CompatibleUnion(vec![(1, byte_list()), (2, list_of_bytes())]);
    let one = Value::CompatibleSelected(1, Box::new(Value::Bytes(vec![1])));
    let two = Value::CompatibleSelected(2, Box::new(Value::Sequence(vec![Value::Uint8(1)])));
    assert_eq!(schema.encode(&one).unwrap(), vec![1, 1]);
    assert_eq!(schema.decode(&[1, 1]).unwrap(), one);
    assert_eq!(schema.hash_tree_root(&one).unwrap(), [
        235, 161, 31, 42, 154, 190, 97, 137, 92, 91, 219, 255, 215, 228, 255, 210,
        80, 44, 32, 238, 155, 88, 147, 136, 251, 74, 100, 167, 253, 197, 67, 134,
    ]);
    assert_eq!(schema.encode(&two).unwrap(), vec![2, 1]);
    assert_eq!(schema.decode(&[2, 1]).unwrap(), two);
    assert_eq!(schema.hash_tree_root(&two).unwrap(), [
        134, 242, 221, 154, 31, 36, 89, 81, 245, 212, 231, 57, 148, 164, 198, 199,
        180, 163, 191, 107, 206, 75, 152, 240, 169, 138, 4, 237, 218, 81, 120, 245,
    ]);
    assert_eq!(schema.default_value(), Err(Error::Type));
    for bad in [
        Schema::CompatibleUnion(vec![]),
        Schema::CompatibleUnion(vec![(0, Schema::Bool)]),
        Schema::CompatibleUnion(vec![(1, Schema::None)]),
        Schema::CompatibleUnion(vec![(1, Schema::Bool), (1, Schema::Bool)]),
        Schema::CompatibleUnion(vec![(1, Schema::Uint8), (2, Schema::Uint16)]),
    ] {
        assert_eq!(bad.fixed(), Err(Error::Schema));
    }
}

#[test]
fn decode_checks_its_schema_once() {
    // Checking the wide option again for each item would be about 10^9 fields.
    let wide = Schema::Container((0..1 << 16).map(|_| Schema::Bool).collect());
    let choice = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::ByteList(4)), vec![]))]);
    let item = Schema::Union(vec![(0, Schema::None), (1, choice), (2, wide)]);
    let count = 1 << 14;
    let value = Value::Sequence((0..count).map(|_| Value::Selected(0, Box::new(Value::None))).collect());
    let schema = Schema::List(Box::new(item), count);
    let bytes = schema.encode(&value).unwrap();
    let start = std::time::Instant::now();
    assert!(schema.decode(&bytes).unwrap() == value);
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
}

/// A record and a prepared schema can go to another thread, and be read from several.
#[test]
fn packed_goes_to_another_thread() {
    fn shared<T: Send + Sync>(x: T) -> T { x }
    let schema = Schema::List(Box::new(Schema::Container(vec![Schema::Uint64, Schema::ByteList(8)])), 4);
    let bytes = [4, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 7];
    let prepared = shared(schema.prepare().unwrap());
    let packed = shared(prepared.unpack(&bytes).unwrap());
    assert_eq!(packed.hash_tree_root(), schema.unpack(&bytes).unwrap().hash_tree_root());
    assert_eq!(packed.encode(), bytes);
}

// `value_root` against `hash_tree_root` on every kind of type, at the edges of a chunk.
#[test]
fn a_value_has_its_root_without_being_encoded() {
    let boxed = |s: Schema| Box::new(s);
    let shorts = |n: u16| Value::Sequence((0..n).map(|i| Value::Uint16(i * 257)).collect());
    let bytes = |n: usize| Value::Bytes((0..n).map(|i| i as u8).collect());
    let bits = |n: usize| Value::Bits((0..n).map(|i| i % 3 == 0).collect());
    let pair = || Schema::Container(vec![Schema::Uint64, Schema::ByteList(70)]);
    let paired = |n: u64| Value::Sequence(vec![Value::Uint64(n), bytes(n as usize)]);
    let rows = |n: u64| Value::Sequence((0..n).map(|i| paired(i * 17)).collect());
    let mut cases = vec![
        (Schema::Bool, Value::Bool(true)),
        (Schema::Uint8, Value::Uint8(200)),
        (Schema::Uint128, Value::Uint128(u128::MAX - 5)),
        (Schema::Uint256, Value::Uint256([9; 32])),
        (Schema::ByteVector(48), bytes(48)),
        (Schema::BitVector(300), bits(300)),
        (Schema::Vector(boxed(Schema::Uint16), 17), shorts(17)),
        (Schema::Vector(boxed(pair()), 3), rows(3)),
        (pair(), paired(33)),
        (Schema::Progressive(boxed(pair()), vec![false, true, false, true]), paired(33)),
        (Schema::CompatibleUnion(vec![(1, Schema::Uint16), (3, Schema::Uint16)]), Value::CompatibleSelected(3, Box::new(Value::Uint16(9)))),
        (Schema::Union(vec![(0, Schema::None), (1, pair())]), Value::Selected(1, Box::new(paired(4)))),
        (Schema::Union(vec![(0, Schema::None), (1, pair())]), Value::Selected(0, Box::new(Value::None))),
    ];
    for n in [0, 1, 32, 33, 64, 200] {
        cases.push((Schema::ByteList(200), bytes(n)));
        cases.push((Schema::BitList(2000), bits(n * 8 + 1)));
        cases.push((Schema::Progressive(boxed(Schema::ByteList(200)), vec![]), bytes(n)));
        cases.push((Schema::Progressive(boxed(Schema::BitList(2000)), vec![]), bits(n * 8 + 1)));
        cases.push((Schema::List(boxed(Schema::Uint16), 200), shorts(n as u16)));
        cases.push((Schema::Progressive(boxed(Schema::List(boxed(Schema::Uint16), 200)), vec![]), shorts(n as u16)));
    }
    for n in [0, 1, 4] {
        cases.push((Schema::List(boxed(pair()), 5), rows(n)));
        cases.push((Schema::Progressive(boxed(Schema::List(boxed(pair()), 5)), vec![]), rows(n)));
    }
    for (schema, value) in cases {
        assert_eq!(schema.value_root(&value), schema.hash_tree_root(&value), "{value:?}");
        assert!(schema.value_root(&value).is_ok(), "{value:?}");
    }
    assert_eq!(Schema::ByteList(3).value_root(&bytes(4)), Err(Error::Type));
    assert_eq!(Schema::ByteVector(0).value_root(&bytes(0)), Err(Error::Schema));
}

#[test]
fn unpack_checks_nested_one_item_vectors_once() {
    // Each level that looked at its item twice would double the time: 2^64 looks.
    for wrap in [|s| Schema::Vector(Box::new(s), 1), |s| Schema::Container(vec![Schema::Vector(Box::new(s), 1)])] {
        let mut schema = Schema::Bool;
        for _ in 0..64 { schema = wrap(schema); }
        for bytes in [&[1][..], &[0], &[2], &[], &[1, 1]] {
            let read = schema.decode(bytes);
            match schema.unpack(bytes) {
                Ok(record) => assert_eq!(record.hash_tree_root(), schema.hash_tree_root(&read.unwrap()).unwrap()),
                Err(e) => assert_eq!(Err(e), read),
            }
        }
    }
    // Every item but the first is still checked.
    let pairs = Schema::Vector(Box::new(Schema::Vector(Box::new(Schema::Bool), 2)), 2);
    for i in 0..4 {
        let mut bytes = [1; 4];
        assert!(pairs.unpack(&bytes).is_ok());
        bytes[i] = 2;
        assert_eq!(pairs.unpack(&bytes).err(), Some(Error::Boolean));
    }
}
