use super::*;
use crate::view_names::{deneb_beacon_state, deneb_signed_beacon_block, electra_beacon_state};
use crate::PathPart::*;

fn boxed(s: Schema) -> Box<Schema> {
    Box::new(s)
}

fn pair() -> Schema {
    Schema::Container(vec![Schema::Uint16, Schema::ByteVector(32)])
}

fn five() -> Schema {
    Schema::Container(vec![
        Schema::Bool,
        Schema::List(boxed(Schema::Uint8), 32),
        Schema::Vector(boxed(pair()), 3),
        Schema::BitList(600),
        Schema::List(boxed(pair()), 1 << 40),
    ])
}

fn layout() -> Schema {
    let mask = (0..22).map(|i| [0, 1, 5, 21].contains(&i)).collect();
    Schema::Progressive(boxed(Schema::Container(vec![Schema::Uint8, pair(), Schema::Bool, Schema::Uint64])), mask)
}

fn endless(item: Schema) -> Schema {
    Schema::Progressive(boxed(Schema::List(boxed(item), usize::MAX)), vec![])
}

/// Indices that remerkleable, the library behind the executable specification's `get_generalized_index`, gives.
#[test]
fn paths_have_the_specification_s_indices() {
    let whole: &[(&[PathPart], u64)] = &[
        (&[], 1),
        (&[Field(1), Element(5)], 18),
        (&[Field(1), Length], 19),
        (&[Field(2), Element(2), Field(1)], 85),
        (&[Field(3), Element(599)], 90),
        (&[Field(4), Element(77), Field(0)], 52776558133402),
        (&[Field(4), Element((1 << 40) - 1), Field(1)], 54975581388799),
    ];
    for (path, index) in whole {
        assert_eq!(five().generalized_index(path), Ok(*index), "{path:?}");
    }
    let single = [
        (Schema::List(boxed(Schema::Uint64), 1 << 40), 9, 549755813890),
        (Schema::Vector(boxed(Schema::Uint256), 5), 4, 12),
        (Schema::BitVector(300), 256, 3),
        (Schema::ByteVector(48), 33, 3),
        (Schema::ByteList(100), 64, 10),
        (Schema::List(boxed(Schema::Bool), 33), 32, 5),
        (Schema::Vector(boxed(pair()), 1), 0, 1),
    ];
    for (schema, i, index) in single {
        assert_eq!(schema.generalized_index(&[Element(i)]), Ok(index));
    }
}

/// EIP-7916's `get_progressive_chunk_gindex`, below the length mix-in.
fn chunk_index(chunk: u64) -> u64 {
    let (mut chunk, mut width, mut root) = (chunk, 1, 2);
    while chunk >= width {
        chunk -= width;
        width *= 4;
        root = 2 * root + 1;
    }
    2 * root * width + chunk
}

#[test]
fn progressive_paths() {
    for (i, index) in [(0, 4), (1, 40), (4, 43), (5, 352), (20, 367), (21, 2944), (84, 3007), (85, 24064)] {
        assert_eq!(chunk_index(i as u64), index);
        assert_eq!(endless(pair()).generalized_index(&[Element(i)]), Ok(index));
        assert_eq!(endless(Schema::Uint64).generalized_index(&[Element(4 * i + 3)]), Ok(index));
    }
    assert_eq!(endless(pair()).generalized_index(&[Element(1 << 40), Field(1)]), Ok(2 * chunk_index(1 << 40) + 1));
    let bits = Schema::Progressive(boxed(Schema::BitList(usize::MAX)), vec![]);
    let bytes = Schema::Progressive(boxed(Schema::ByteList(usize::MAX)), vec![]);
    assert_eq!(bits.generalized_index(&[Element(256 * 5 + 255)]), Ok(352));
    assert_eq!(bytes.generalized_index(&[Element(32 * 5 + 31)]), Ok(352));
    for list in [bits, bytes, endless(pair())] {
        assert_eq!(list.generalized_index(&[Length]), Ok(3));
        assert_eq!(list.generalized_index(&[ActiveFields]), Err(Error::Type));
    }
    // Fields go to their slots: 0, 1, 5 and 21 of the layout.
    for (field, slot) in [0, 1, 5, 21].into_iter().enumerate() {
        assert_eq!(layout().generalized_index(&[Field(field)]), Ok(chunk_index(slot)));
    }
    assert_eq!(layout().generalized_index(&[Field(4)]), Err(Error::Type));
    assert_eq!(layout().generalized_index(&[ActiveFields]), Ok(3));
    assert_eq!(layout().generalized_index(&[Length]), Err(Error::Type));
}

#[test]
fn union_paths() {
    for union in [Schema::Union(vec![(0, Schema::None), (7, pair())]), Schema::CompatibleUnion(vec![(3, pair()), (7, pair())])] {
        assert_eq!(union.generalized_index(&[Selector]), Ok(3));
        assert_eq!(union.generalized_index(&[Payload(7)]), Ok(2));
        assert_eq!(union.generalized_index(&[Payload(7), Field(1)]), Ok(5));
        assert_eq!(union.generalized_index(&[Payload(8)]), Err(Error::Type));
        assert_eq!(union.generalized_index(&[Field(0)]), Err(Error::Type));
    }
}

#[test]
fn refused_paths_and_overflow() {
    for path in [&[Field(5)][..], &[Field(1), Element(32)], &[Field(1), Element(5), Field(0)], &[Field(0), Field(0)], &[Length], &[Field(1), Length, Length]] {
        assert_eq!(five().generalized_index(path), Err(Error::Type), "{path:?}");
    }
    // 62 levels fit under the length mix-in, 63 do not. A path that the schema lacks is refused below them too.
    let deep = |limit| Schema::List(boxed(Schema::ByteVector(32)), limit);
    assert_eq!(deep(1 << 62).generalized_index(&[Element(5)]), Ok((1 << 63) + 5));
    assert_eq!(deep(1 << 63).generalized_index(&[Element(5)]), Err(Error::Overflow));
    assert_eq!(deep(usize::MAX).generalized_index(&[Element(usize::MAX - 1)]), Err(Error::Overflow));
    assert_eq!(deep(1 << 63).generalized_index(&[Element(5), Length]), Err(Error::Type));
    assert_eq!(deep(1 << 63).generalized_index(&[Length]), Ok(3));
    assert_eq!(endless(pair()).generalized_index(&[Element(usize::MAX - 1)]), Err(Error::Overflow));
}

fn name(n: &'static str) -> NamedPart<'static> {
    NamedPart::Name(n.as_bytes())
}

/// The light-client specification's constants, and the blob commitments that its inclusion proofs reach.
#[test]
fn named_paths_have_the_consensus_specification_s_indices() {
    let states = [(deneb::state as fn(bool) -> Schema, deneb_beacon_state(), [105, 54, 55]), (forks::electra_beacon_state, electra_beacon_state(), [169, 86, 87])];
    for (schema, names, [finalized, current, next]) in states {
        for minimal in [true, false] {
            let schema = schema(minimal);
            let index = |path: &[NamedPart]| schema.named_index(&names, path);
            assert_eq!(index(&[name("finalized_checkpoint"), name("root")]), Ok(finalized));
            assert_eq!(index(&[name("current_sync_committee")]), Ok(current));
            assert_eq!(index(&[name("next_sync_committee")]), Ok(next));
            assert_eq!(index(&[name("finalised_checkpoint")]), Err(Error::Type));
            assert_eq!(index(&[name("slot"), name("root")]), Err(Error::Type));
            // The registry's 2^40 validators, and the withdrawal credentials of one.
            let registry = index(&[name("validators")]).unwrap();
            let one = index(&[name("validators"), NamedPart::Part(Element(9)), name("withdrawal_credentials")]);
            assert_eq!(one, Ok((((2 * registry) << 40) + 9) * 8 + 1));
        }
    }
    let block = deneb::block(false);
    let body = [name("message"), name("body")];
    let inside = |rest: &[NamedPart]| block.named_index(&deneb_signed_beacon_block(), &[&body[..], rest].concat());
    assert_eq!(inside(&[]), Ok(20));
    assert_eq!(inside(&[name("execution_payload")]), gindex_concat(20, 25));
    assert_eq!(inside(&[name("blob_kzg_commitments"), NamedPart::Part(Element(3))]), gindex_concat(20, 221187));
}

/// The node at a path's index is the root of the part that the path leads to.
#[test]
fn paths_reach_their_parts() {
    let small = |n: u16| Value::Sequence(vec![Value::Uint16(n), Value::Bytes(vec![n as u8; 32])]);
    let value = Value::Sequence(vec![
        Value::Bool(true),
        Value::Sequence((0..7).map(|_| Value::Uint8(9)).collect()),
        Value::Sequence(vec![small(1), small(2), small(3)]),
        Value::Bits(vec![true; 599]),
        Value::Sequence(vec![small(4), small(5)]),
    ]);
    let tree = five().tree(&value).unwrap();
    let at = |path: &[PathPart]| tree.get(five().generalized_index(path).unwrap()).unwrap();
    assert_eq!(at(&[Field(2), Element(1)]), pair().hash_tree_root(&small(2)).unwrap());
    assert_eq!(at(&[Field(4), Element(1)]), pair().hash_tree_root(&small(5)).unwrap());
    assert_eq!(at(&[Field(4), Element(1), Field(1)]), [5; 32]);
    assert_eq!(at(&[Field(1), Length])[0], 7);
    assert_eq!(at(&[Field(1), Element(6)])[..8], [9, 9, 9, 9, 9, 9, 9, 0]);
    let held = Value::Sequence(vec![Value::Uint8(8), small(6), Value::Bool(true), Value::Uint64(77)]);
    let tree = layout().tree(&held).unwrap();
    let at = |path: &[PathPart]| tree.get(layout().generalized_index(path).unwrap()).unwrap();
    assert_eq!(at(&[Field(1)]), pair().hash_tree_root(&small(6)).unwrap());
    assert_eq!(at(&[Field(3)])[0], 77);
    assert_eq!(at(&[ActiveFields])[..3], [0b00100011, 0, 0b00100000]);
}
