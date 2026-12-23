use super::*;
use crate::tags::{read_size, Reading, Size, Tagged};

fn constants(pairs: &[(&str, u64)]) -> Vec<(Vec<u8>, u64)> {
    pairs.iter().map(|(n, v)| (n.as_bytes().to_vec(), *v)).collect()
}

// The expected readings are dynamic-ssz's `ResolveSpecValue` (github.com/pk910/dynamic-ssz at 1f48646), except where a
// numerator or denominator passes 2^128.
#[test]
fn sizes_round_up_once() {
    let table = constants(&[("A", 12), ("B", 7), ("Z", 0), ("BIG", u64::MAX)]);
    let cases: &[(&str, Reading)] = &[
        ("7/2*2", Reading::Known(7)),
        ("A/8", Reading::Known(2)),
        ("(A+4)/8", Reading::Known(2)),
        ("B/2+B/2", Reading::Known(7)),
        ("1/3+1/3+1/3", Reading::Known(1)),
        ("A%5", Reading::Known(2)),
        ("(2-B)%3", Reading::Known(1)),
        ("2-3+4", Reading::Known(3)),
        ("BIG*BIG/BIG", Reading::Known(u64::MAX)),
        ("0-0", Reading::Known(0)),
        // Defaults: for a name that is undefined or 0, and otherwise rounding on the spot.
        ("NONE:8", Reading::Known(8)),
        ("Z:8", Reading::Known(8)),
        ("A : 8", Reading::Known(12)),
        ("(A/8):4*8+NONE:2", Reading::Known(18)),
        ("NONE:0+1", Reading::Known(1)),
        // A missing name makes the whole unknown, a division by it included.
        ("NONE", Reading::Unknown),
        ("NONE*0", Reading::Unknown),
        ("1/NONE", Reading::Unknown),
        ("1%NONE", Reading::Unknown),
        ("1/0", Reading::Bad),
        ("NONE/0", Reading::Bad),
        ("1/Z", Reading::Bad),
        ("1%Z", Reading::Bad),
        ("(1/2)%2", Reading::Bad),
        ("5%(1/2)", Reading::Bad),
        ("2-3", Reading::Bad),
        ("BIG+1", Reading::Bad),
        ("18446744073709551616", Reading::Bad),
        ("A:", Reading::Bad),
        ("A:B", Reading::Bad),
        ("A:1:2", Reading::Bad),
        ("", Reading::Bad),
        ("A B", Reading::Bad),
        ("1.5", Reading::Bad),
        ("A^2", Reading::Bad),
    ];
    for (text, want) in cases {
        assert_eq!(read_size(text.as_bytes(), &table), *want, "{text}");
    }
    // Ours alone: 2^64 - 1 cubed needs 192 bits.
    assert_eq!(read_size(b"BIG*BIG*BIG/BIG/BIG", &table), Reading::Bad);
}

#[test]
fn static_sizes_stand_in() {
    let table = constants(&[("A", 12), ("Z", 0)]);
    let named = |text: &str| Size::Named(text.as_bytes().to_vec()).resolve(&table);
    let either = |text: &str| Size::NamedOr(text.as_bytes().to_vec(), 5).resolve(&table);
    assert_eq!(Size::Fixed(9).resolve(&table), Some(9));
    assert_eq!((named("A/8"), either("A/8")), (Some(2), Some(2)));
    assert_eq!((named("NONE"), either("NONE")), (None, Some(5)));
    assert_eq!((named("Z"), either("Z")), (None, Some(5)));
    assert_eq!((named("1/0"), either("1/0")), (None, None));
}

#[test]
fn every_type_takes_its_size_from_a_preset() {
    let size = |text: &str| Size::NamedOr(text.as_bytes().to_vec(), 3);
    let u16s = |text: &str| Tagged::List(Box::new(Tagged::Exact(Schema::Uint16)), size(text));
    let shape = Tagged::Progressive(
        Box::new(Tagged::Container(vec![
            Tagged::Union(vec![(0, Tagged::Exact(Schema::None)), (1, u16s("N"))]),
            Tagged::CompatibleUnion(vec![(3, Tagged::BitVector(size("N*3"))), (9, Tagged::BitVector(size("N*3")))]),
            Tagged::Progressive(Box::new(Tagged::List(Box::new(Tagged::ByteList(size("N"))), Size::Fixed(usize::MAX))), vec![]),
            Tagged::Vector(Box::new(Tagged::ByteVector(size("N/2"))), Size::Fixed(1)),
            Tagged::BitList(size("N")),
        ])),
        vec![true, false, true, true, true, true],
    );
    // N from the preset, and the static 3 where the preset lacks it.
    for (n, bits, bytes) in [(Some(5), 15, 3), (None, 3, 3)] {
        let table = n.map(|n| constants(&[("N", n)])).unwrap_or_default();
        let limit = n.unwrap_or(3) as usize;
        let schema = shape.resolve(&table).unwrap();
        let item = || Value::Bytes(vec![7; limit]);
        let value = |k: usize| {
            Value::Sequence(vec![
                Value::Selected(1, Box::new(Value::Sequence((0..k).map(|i| Value::Uint16(i as u16)).collect()))),
                Value::CompatibleSelected(9, Box::new(Value::Bits(vec![true; bits]))),
                Value::Sequence(vec![item(), item()]),
                Value::Sequence(vec![Value::Bytes(vec![1; bytes])]),
                Value::Bits(vec![false; limit]),
            ])
        };
        let bytes = schema.encode(&value(limit)).unwrap();
        assert_eq!(schema.decode(&bytes).unwrap(), value(limit));
        assert!(schema.hash_tree_root(&value(limit)).is_ok());
        assert_eq!(schema.encode(&value(limit + 1)), Err(Error::Length));
    }
    assert!(Tagged::ByteList(Size::Named(b"N".to_vec())).resolve(&[]).is_none());
}
