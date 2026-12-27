use super::*;

fn mixed() -> Schema {
    let item = Schema::Container(vec![Schema::Uint32, Schema::ByteList(9), Schema::BitList(20), Schema::Bool]);
    Schema::Container(vec![
        Schema::Vector(Box::new(Schema::Uint16), 3),
        Schema::List(Box::new(item), 6),
        Schema::Union(vec![(0, Schema::None), (1, Schema::Uint64), (2, Schema::ByteList(5))]),
        Schema::BitVector(11),
        Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint8), 50)), vec![]),
        Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::ByteList(9)), vec![]))]),
        Schema::Uint256,
        Schema::Vector(Box::new(Schema::ByteList(4)), 2),
    ])
}

fn mixed_value(items: usize) -> Value {
    let item = |i: usize| Value::Sequence(vec![
        Value::Uint32(i as u32 * 77),
        Value::Bytes(vec![i as u8; i % 10]),
        Value::Bits((0..(i * 3) % 21).map(|b| b % 3 == 0).collect()),
        Value::Bool(i % 2 == 0),
    ]);
    Value::Sequence(vec![
        Value::Sequence(vec![Value::Uint16(1), Value::Uint16(0x203), Value::Uint16(0xffff)]),
        Value::Sequence((0..items).map(item).collect()),
        Value::Selected(2, Box::new(Value::Bytes(vec![9, 8, 7]))),
        Value::Bits(vec![true, false, true, true, false, false, false, true, true, false, true]),
        Value::Sequence((0..13).map(|b| Value::Uint8(b)).collect()),
        Value::CompatibleSelected(1, Box::new(Value::Bytes(vec![1, 2]))),
        Value::Uint256([5; 32]),
        Value::Sequence(vec![Value::Bytes(vec![]), Value::Bytes(vec![4, 4, 4, 4])]),
    ])
}

/// Every budget, from every starting point, gives the bytes of `encode`.
fn check(schema: &Schema, value: &Value) {
    let bytes = schema.encode(value).unwrap();
    assert_eq!(schema.encoded_size(value), Ok(bytes.len()));
    for budget in 1..=bytes.len() + 1 {
        let mut writer = schema.value_encoder(value).unwrap();
        let mut out = Vec::new();
        while writer.remaining() > 0 {
            let before = out.len();
            assert_eq!(writer.write(&mut out, budget), out.len() - before);
            assert!(out.len() - before <= budget);
        }
        assert_eq!(writer.write(&mut out, budget), 0);
        assert_eq!(out, bytes);
    }
    for start in 0..=bytes.len() {
        let mut writer = schema.value_encoder(value).unwrap();
        let mut skipped = Vec::new();
        writer.write(&mut skipped, start);
        let mut rest = vec![42];
        writer.write(&mut rest, 3);
        assert_eq!(&rest[1..], &bytes[start..(start + 3).min(bytes.len())]);
    }
}

#[test]
fn value_encoder_every_window() {
    for items in [0, 1, 2, 6] {
        check(&mixed(), &mixed_value(items));
    }
    check(&Schema::List(Box::new(Schema::Uint64), 100), &Value::Sequence((0..17).map(Value::Uint64).collect()));
    check(&Schema::Vector(Box::new(Schema::Vector(Box::new(Schema::Uint8), 3)), 4),
        &Value::Sequence((0..4).map(|i| Value::Sequence((0..3).map(|_| Value::Uint8(i)).collect())).collect()));
    check(&Schema::ByteList(0), &Value::Bytes(vec![]));
    check(&Schema::Union(vec![(0, Schema::None), (1, Schema::Uint8)]), &Value::Selected(0, Box::new(Value::None)));
    check(&Schema::BitList(9), &Value::Bits(vec![true; 9]));
}

#[test]
fn value_encoder_refuses_what_encode_refuses() {
    let schema = mixed();
    for value in [
        mixed_value(7),
        Value::Sequence(vec![]),
        Value::Bool(true),
        Value::Sequence((0..8).map(|_| Value::Bool(true)).collect()),
    ] {
        assert!(schema.encode(&value).is_err());
        assert!(schema.encoded_size(&value).is_err());
        assert!(schema.value_encoder(&value).is_err());
    }
    assert!(Schema::Container(vec![]).value_encoder(&Value::Sequence(vec![])).is_err());
    assert!(Schema::ByteVector(2).value_encoder(&Value::Bytes(vec![1])).is_err());
}

/// Every split of the input into two chunks, and byte by byte, decodes as `decode` does.
fn check_decode(schema: &Schema, bytes: &[u8]) {
    let expected = schema.decode(bytes);
    for cut in 0..=bytes.len() {
        let mut reader = schema.stream_decoder();
        reader.feed(&bytes[..cut]).unwrap();
        reader.feed(&[]).unwrap();
        reader.feed(&bytes[cut..]).unwrap();
        let got = reader.finish();
        assert_eq!(got.is_ok(), expected.is_ok());
        if let (Ok(a), Ok(b)) = (&got, &expected) { assert_eq!(a, b); }
    }
    let mut reader = schema.stream_decoder();
    for b in bytes {
        reader.feed(&[*b]).unwrap();
    }
    let got = reader.finish();
    assert_eq!(got.is_ok(), expected.is_ok());
    if let Ok(v) = expected {
        assert_eq!(got.unwrap(), v);
    }
}

#[test]
fn stream_decoder_items_and_frames() {
    let pair = Schema::Container(vec![Schema::Uint16, Schema::Bool]);
    let list = Schema::List(Box::new(pair), 4);
    for n in 0..=5usize {
        let value = Value::Sequence((0..n).map(|i| Value::Sequence(vec![Value::Uint16(i as u16 * 300), Value::Bool(i % 2 == 0)])).collect());
        let bytes: Vec<u8> = (0..n).flat_map(|i| { let v = (i as u16 * 300).to_le_bytes(); [v[0], v[1], (i % 2 == 0) as u8] }).collect();
        check_decode(&list, &bytes);
        if n <= 4 { assert_eq!(list.decode(&bytes), Ok(value)); }
        let mut broken = bytes.clone();
        if n > 0 { broken[2] = 2; check_decode(&list, &broken); }
        broken.push(1);
        check_decode(&list, &broken);
    }
    let grid = Schema::Vector(Box::new(Schema::Vector(Box::new(Schema::Uint16), 3)), 2);
    check_decode(&grid, &[1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 6, 0]);
    check_decode(&grid, &[1, 0, 2, 0, 3, 0, 4, 0, 5, 0]);
    check_decode(&Schema::List(Box::new(Schema::Uint64), 3), &[7; 32]);
    check_decode(&Schema::ByteList(3), &[1, 2, 3]);
    check_decode(&mixed(), &mixed().encode(&mixed_value(3)).unwrap());
}

#[test]
fn stream_decoder_offsets() {
    // Nested variable-size fields, empty parts, and a vector of variable-size items.
    let inner = || Schema::Container(vec![Schema::ByteList(4), Schema::Uint8, Schema::ByteList(4)]);
    let outer = Schema::Container(vec![
        Schema::Uint16,
        inner(),
        Schema::Vector(Box::new(Schema::ByteList(3)), 3),
        Schema::List(Box::new(Schema::Uint32), 4),
    ]);
    let value = |a: Vec<u8>, b: Vec<u8>, items: [Vec<u8>; 3], n: usize| Value::Sequence(vec![
        Value::Uint16(0xbeef),
        Value::Sequence(vec![Value::Bytes(a), Value::Uint8(9), Value::Bytes(b)]),
        Value::Sequence(items.into_iter().map(Value::Bytes).collect()),
        Value::Sequence((0..n).map(|i| Value::Uint32(i as u32 * 1000)).collect()),
    ]);
    for v in [
        value(vec![], vec![], [vec![], vec![], vec![]], 0),
        value(vec![1, 2], vec![3], [vec![4], vec![], vec![5, 6, 7]], 2),
        value(vec![1, 2, 3, 4], vec![], [vec![], vec![8, 8], vec![]], 4),
    ] {
        let bytes = outer.encode(&v).unwrap();
        check_decode(&outer, &bytes);
        // Every offset byte changed, and every truncation and extension.
        for i in 0..bytes.len() {
            let mut b = bytes.clone();
            b[i] = b[i].wrapping_add(1);
            check_decode(&outer, &b);
            check_decode(&outer, &bytes[..i]);
        }
        let mut longer = bytes.clone();
        longer.push(0);
        check_decode(&outer, &longer);
    }
}

#[test]
fn stream_deneb_defaults() {
    for schema in [crate::deneb::block(true), crate::deneb::state(true)] {
        let value = schema.default_value().unwrap();
        let bytes = schema.encode(&value).unwrap();
        for chunk in [1, 7, 4096] {
            let mut writer = schema.value_encoder(&value).unwrap();
            let mut out = Vec::new();
            while writer.write(&mut out, chunk) > 0 {}
            assert_eq!(out, bytes);
            let mut reader = schema.stream_decoder();
            for part in bytes.chunks(chunk) { reader.feed(part).unwrap(); }
            assert_eq!(reader.finish(), schema.decode(&bytes));
            assert!(schema.decode(&bytes).is_ok());
        }
    }
}

#[test]
fn stream_decoder_variable_lists() {
    let list = Schema::List(Box::new(Schema::ByteList(10)), 5);
    let value = Value::Sequence(vec![
        Value::Bytes(vec![1, 2, 3]),
        Value::Bytes(vec![]),
        Value::Bytes((0..10).collect()),
    ]);
    let bytes = list.encode(&value).unwrap();
    check_decode(&list, &bytes);
    check_decode(&list, &[]);
    // Bad frames: a first offset that is not a multiple of 4, counts too many items, points past the end,
    // or an offset that runs backwards.
    for bad in [vec![5, 0, 0, 0, 1], vec![24, 0, 0, 0], vec![8, 0, 0, 0, 12, 0, 0], vec![8, 0, 0, 0, 7, 0, 0, 0, 1], vec![0, 0, 0, 0]] {
        check_decode(&list, &bad);
    }
    // Once the header is in, the list streams its items: it no longer holds the bytes.
    let mut d = crate::ValueDecoder::new(&list);
    d.feed(&list, &bytes[..11]).unwrap();
    assert!(matches!(d, crate::ValueDecoder::Whole(_)));
    d.feed(&list, &bytes[11..13]).unwrap();
    assert!(matches!(d, crate::ValueDecoder::Listed(_)));
    // Nested: a list of lists of variable-size items, and a list in a container.
    let nested = Schema::List(Box::new(list), 3);
    let nv = Value::Sequence(vec![value_copy(&value), Value::Sequence(vec![]), value_copy(&value)]);
    check_decode(&nested, &nested.encode(&nv).unwrap());
}

fn value_copy(v: &Value) -> Value {
    crate::views::copy_value(v)
}

#[test]
fn stream_decoder_unions_and_progressive() {
    let union = Schema::Union(vec![(0, Schema::None), (1, Schema::List(Box::new(Schema::ByteList(4)), 3)), (2, Schema::Uint32)]);
    for v in [
        Value::Selected(0, Box::new(Value::None)),
        Value::Selected(1, Box::new(Value::Sequence(vec![Value::Bytes(vec![9]), Value::Bytes(vec![1, 2])]))),
        Value::Selected(2, Box::new(Value::Uint32(7))),
    ] {
        check_decode(&union, &union.encode(&v).unwrap());
    }
    check_decode(&union, &[3, 1, 2]);
    check_decode(&union, &[2, 1, 2]);
    let mut d = crate::ValueDecoder::new(&union);
    d.feed(&union, &[1]).unwrap();
    assert!(matches!(d, crate::ValueDecoder::Chosen(_)));

    let compat = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::ByteList(9)), vec![]))]);
    let cv = Value::CompatibleSelected(1, Box::new(Value::Bytes(vec![4, 5, 6])));
    check_decode(&compat, &compat.encode(&cv).unwrap());

    let prog = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint16), 100)), vec![]);
    let pv = Value::Sequence((0..20).map(Value::Uint16).collect());
    check_decode(&prog, &prog.encode(&pv).unwrap());
    assert!(matches!(crate::ValueDecoder::new(&prog), crate::ValueDecoder::Inside(_)));
}

#[test]
fn stream_deneb_blocks_with_transactions() {
    let schema = crate::deneb::block(true);
    let mut value = schema.default_value().unwrap();
    let Value::Sequence(parts) = &mut value else { panic!() };
    let Value::Sequence(block) = &mut parts[0] else { panic!() };
    let Value::Sequence(body) = &mut block[4] else { panic!() };
    let Value::Sequence(payload) = &mut body[9] else { panic!() };
    payload[13] = Value::Sequence((0..40).map(|i| Value::Bytes(vec![i as u8; i * 37 % 300])).collect());
    let bytes = schema.encode(&value).unwrap();
    for chunk in [1, 13, 4096] {
        let mut reader = schema.stream_decoder();
        for part in bytes.chunks(chunk) { reader.feed(part).unwrap(); }
        assert_eq!(reader.finish(), schema.decode(&bytes));
    }
}

// The decoder does not keep its schema, so each call must pass the one it was made with. Another one used to lose
// the bytes with an `Ok`.
#[test]
fn stream_decoder_refuses_another_schema() {
    let uints = |s: Schema| Schema::List(Box::new(s), 8);
    let other = Schema::Uint64;
    let union = Schema::Union(vec![(0, Schema::Uint8), (1, Schema::Uint64)]);
    let lists = Schema::List(Box::new(Schema::ByteList(4)), 4);
    let progressive = Schema::Progressive(Box::new(uints(Schema::Uint64)), vec![]);
    for (schema, first, wrong) in [
        (uints(Schema::Uint64), vec![1u8], uints(Schema::Uint8)),
        (uints(Schema::Uint64), vec![], Schema::Bool),
        (union, vec![1u8, 2], Schema::Union(vec![(0, Schema::Uint8)])),
        (lists, vec![4u8, 0, 0, 0], Schema::ByteList(4)),
        (progressive, vec![1u8], uints(Schema::Uint64)),
    ] {
        let mut d = crate::ValueDecoder::new(&schema);
        assert_eq!(d.feed(&schema, &first), Ok(()));
        assert_eq!(d.feed(&wrong, &[7]), Err(Error::Type));
        let mut d = crate::ValueDecoder::new(&schema);
        assert_eq!(d.feed(&schema, &first), Ok(()));
        assert_eq!(d.feed(&other, &[7]), Err(Error::Type));
    }
}

/// `n` empty byte strings: a list's or vector's encoding is `n` equal offsets.
fn empty_items(n: usize) -> Vec<u8> {
    (4 * n as u32).to_le_bytes().repeat(n)
}

#[test]
fn stream_decoder_time_is_linear() {
    let n = 1 << 16;
    let bytes = empty_items(n);
    let item = || Box::new(Schema::ByteList(1));
    for schema in [Schema::List(item(), n), Schema::Vector(item(), n)] {
        let start = std::time::Instant::now();
        let mut reader = schema.stream_decoder();
        for chunk in bytes.chunks(1000) {
            reader.feed(chunk).unwrap();
        }
        let Ok(Value::Sequence(items)) = reader.finish() else { panic!() };
        assert_eq!(items.len(), n);
        // Quadratic time takes over 4 s here even when optimized; linear time takes well under 1 s unoptimized.
        assert!(start.elapsed().as_secs() < 3, "{:?}", start.elapsed());
    }
}

#[test]
fn stream_decoder_waits_for_a_vectors_header() {
    let vector = |n| Schema::Vector(Box::new(Schema::ByteList(1)), n);
    // A table of 2^20 widths each time would take 16 GB of writes in all.
    let schema = Schema::Container(vec![Schema::Uint8, vector(1 << 20)]);
    let start = std::time::Instant::now();
    for _ in 0..1000 {
        let mut reader = schema.stream_decoder();
        reader.feed(&[1, 5, 0, 0, 0, 0]).unwrap();
        assert_eq!(reader.finish(), Err(Error::Length));
        assert_eq!(vector(1 << 20).stream_decoder().finish(), Err(Error::Length));
    }
    assert!(start.elapsed().as_secs() < 1, "{:?}", start.elapsed());
    // The longest legal vector, and lengths that `decode` refuses.
    for n in [(1 << 30) - 1, 1 << 30, usize::MAX, 0] {
        let schema = vector(n);
        for bytes in [&[][..], &[4, 0, 0, 0]] {
            let mut reader = schema.stream_decoder();
            reader.feed(bytes).unwrap();
            assert_eq!(reader.finish(), schema.decode(bytes));
        }
    }
}

#[test]
fn value_encoder_small_budgets_do_not_walk_each_time() {
    // A walk over the items before each window would be about 10^9 steps.
    let schema = Schema::List(Box::new(Schema::ByteList(2)), 1 << 16);
    let value = Value::Sequence((0..1u32 << 16).map(|i| Value::Bytes(vec![i as u8; (i % 3) as usize])).collect());
    let expected = schema.encode(&value).unwrap();
    let start = std::time::Instant::now();
    let mut writer = schema.value_encoder(&value).unwrap();
    let mut out = Vec::new();
    while writer.write(&mut out, 7) > 0 {}
    assert_eq!(writer.remaining(), 0);
    assert!(out == expected);
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
}

#[test]
fn value_encoder_goes_on_where_it_stopped() {
    // The bits were packed again for each of 64 windows, and the records before a window measured again, at each level.
    let record = Schema::Container(vec![Schema::Uint64, Schema::ByteList(9)]);
    let records = Schema::Container(vec![Schema::Uint8, Schema::List(Box::new(record), 1 << 18)]);
    let items = (0..1u64 << 17).map(|i| Value::Sequence(vec![Value::Uint64(i), Value::Bytes(vec![i as u8; (i % 3) as usize])]));
    let nested = Value::Sequence(vec![Value::Uint8(7), Value::Sequence(items.collect())]);
    let bits = Value::Bits((0..1 << 24).map(|i| i % 5 == 0).collect());
    for (schema, value) in [(records, nested), (Schema::BitList(1 << 24), bits)] {
        let expected = schema.encode(&value).unwrap();
        let start = std::time::Instant::now();
        let mut writer = schema.value_encoder(&value).unwrap();
        let mut out = Vec::new();
        while writer.write(&mut out, 1024) > 0 {}
        assert!(out == expected);
        assert!(start.elapsed().as_secs() < 4, "{:?}", start.elapsed());
    }
}

#[test]
fn a_list_past_its_limit_is_given_up() {
    let list = |n| Schema::List(Box::new(Schema::Uint8), n);
    // 2^28 items of a list of 4 would take 12 GB.
    let small = list(4);
    let mut reader = small.stream_decoder();
    let chunk = vec![1; 1 << 20];
    let start = std::time::Instant::now();
    for _ in 0..256 { reader.feed(&chunk).unwrap(); }
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
    assert_eq!(reader.finish(), Err(Error::Length));
    // The frame still has an end, and a chunk that would pass it changes nothing.
    let mut reader = small.stream_decoder();
    for _ in 0..4095 { reader.feed(&chunk).unwrap(); }
    assert!(reader.feed(&chunk).is_err());
    reader.feed(&chunk[1..]).unwrap();
    assert!(reader.feed(&[1]).is_err());
    assert!(reader.finish().is_err());

    // The open list, inside each kind of type. `refused` says so at the first item too many, and not before.
    let inner = || list(3);
    let schemas = [
        (inner(), vec![]),
        (Schema::Container(vec![Schema::Uint8, inner()]), vec![7, 5, 0, 0, 0]),
        (Schema::Container(vec![inner(), Schema::Uint8, inner()]), vec![9, 0, 0, 0, 7, 10, 0, 0, 0, 1]),
        (Schema::List(Box::new(inner()), 2), vec![8, 0, 0, 0, 9, 0, 0, 0, 1]),
        (Schema::Vector(Box::new(inner()), 2), vec![8, 0, 0, 0, 9, 0, 0, 0, 1]),
        (Schema::Union(vec![(1, inner())]), vec![1]),
        (Schema::CompatibleUnion(vec![(1, inner())]), vec![1]),
        (Schema::Progressive(Box::new(inner()), vec![]), vec![]),
    ];
    for (schema, head) in schemas {
        for more in 0..6 {
            let bytes = [&head[..], &[1; 6][..more]].concat();
            let mut decoder = ValueDecoder::new(&schema);
            let mut reader = schema.stream_decoder();
            for b in &bytes {
                decoder.feed(&schema, &[*b]).unwrap();
                reader.feed(&[*b]).unwrap();
            }
            assert_eq!(decoder.refused(&schema), more > 3, "{more} items");
            assert_eq!(decoder.finish(&schema).is_ok(), more <= 3);
            let read = schema.decode(&bytes);
            assert_eq!(read.is_ok(), more <= 3);
            assert_eq!(reader.finish().ok(), read.ok());
        }
    }

    // A decoder that `feed`s on may still finish under a larger limit.
    let mut decoder = ValueDecoder::new(&small);
    decoder.feed(&small, &[7; 9]).unwrap();
    assert!(decoder.refused(&small) && !decoder.refused(&list(9)));
    assert_eq!(decoder.finish(&list(9)), list(9).decode(&[7; 9]));
}

#[test]
fn what_follows_a_refused_part_is_not_kept() {
    let list = |t, n| Schema::List(Box::new(t), n);
    let one = |t| Schema::Vector(Box::new(t), 1);
    let far = || list(Schema::Uint8, 1 << 30);
    let small = || list(Schema::Uint8, 4);
    let record = || Schema::Container(vec![Schema::Uint8]);
    // A type, first bytes, and how many of them it takes to refuse every frame that starts with them.
    let cases = [
        // A complete part past its limit, with an open one behind it, at several depths.
        (Schema::Container(vec![small(), far()]), vec![8, 0, 0, 0, 13, 0, 0, 0, 1, 1, 1, 1, 1], 13),
        (Schema::Container(vec![Schema::ByteList(4), far()]), vec![8, 0, 0, 0, 13, 0, 0, 0, 1, 1, 1, 1, 1], 13),
        (Schema::Container(vec![Schema::BitList(9), far()]), vec![8, 0, 0, 0, 10, 0, 0, 0, 1, 4, 1], 10),
        (list(list(small(), 2), 1), vec![4, 0, 0, 0, 8, 0, 0, 0, 13, 0, 0, 0, 1, 1, 1, 1, 1], 17),
        (Schema::Union(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![small(), far()])), vec![]))]),
            vec![1, 8, 0, 0, 0, 13, 0, 0, 0, 1, 1, 1, 1, 1], 14),
        // A bad item of a fixed size, also inside one that is not complete.
        (list(Schema::Bool, 1 << 30), vec![1, 0, 2, 1], 3),
        (list(Schema::Vector(Box::new(Schema::Bool), 1 << 20), 9), vec![1, 0, 2, 1], 3),
        (Schema::Container(vec![list(Schema::Bool, 9)]), vec![4, 0, 0, 0, 1, 2], 6),
        // Offsets: the first is not the header's size, one runs backwards, the count is past the limit or has a rest.
        (Schema::Container(vec![small(), far()]), vec![9, 0, 0, 0, 13, 0, 0, 0, 1], 8),
        (Schema::Container(vec![small(), far()]), vec![8, 0, 0, 0, 7, 0, 0, 0, 1], 8),
        (Schema::Container(vec![small(), small(), far()]), vec![12, 0, 0, 0, 14, 0, 0, 0, 13, 0, 0, 0, 1, 1], 14),
        (list(small(), 2), vec![12, 0, 0, 0, 12], 4),
        (list(small(), 2), vec![6, 0, 0, 0, 12], 4),
        (list(small(), 2), vec![0, 0, 0, 0, 12], 4),
        // Too many bytes for the type.
        (record(), vec![1, 1, 1], 2),
        (one(one(record())), vec![1, 1, 1], 2),
        (one(Schema::Vector(Box::new(Schema::Uint8), 2)), vec![1; 5], 3),
        (list(Schema::Uint16, 2), vec![1; 6], 5),
        (Schema::ByteList(4), vec![1; 6], 5),
        (Schema::BitList(16), vec![1; 5], 4),
        (Schema::BitList(15), vec![1; 5], 3),
    ];
    for (schema, bytes, at) in &cases {
        let mut decoder = ValueDecoder::new(schema);
        for n in 1..=bytes.len() {
            decoder.feed(schema, &bytes[n - 1..n]).unwrap();
            assert_eq!(decoder.refused(schema), n >= *at, "{bytes:?}, {n} of them");
        }
        assert!(decoder.finish(schema).is_err() && schema.decode(bytes).is_err(), "{bytes:?}");
        // Kept, 64 MiB of items would take 3 GB.
        let mut reader = schema.stream_decoder();
        reader.feed(bytes).unwrap();
        let chunk = vec![1; 1 << 20];
        let start = std::time::Instant::now();
        for _ in 0..64 { reader.feed(&chunk).unwrap(); }
        assert!(start.elapsed().as_millis() < 500, "{bytes:?}: {:?}", start.elapsed());
        assert!(reader.finish().is_err());
    }

    // Each byte is an item inside 100 others: the decoder looks as soon as there is one too many.
    let deep = |n| (0..n).fold(record(), |t, _| one(t));
    let start = std::time::Instant::now();
    for deep in [deep(100), list(deep(99), 4), Schema::Vector(Box::new(deep(99)), 4)] {
        let mut reader = deep.stream_decoder();
        reader.feed(&vec![1; 1 << 16]).unwrap();
        assert!(reader.finish().is_err());
    }
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
}
