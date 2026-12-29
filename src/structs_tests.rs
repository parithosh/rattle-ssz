use super::*;
use structs::deneb::{AttestationData, Checkpoint};

fn checkpoint_schema() -> Schema {
    Schema::Container(vec![Schema::Uint64, Schema::ByteVector(32)])
}

#[test]
fn checkpoint_matches_the_generic_codec() {
    let c = Checkpoint { epoch: 0x0102030405060708, root: [7; 32] };
    let schema = checkpoint_schema();
    let bytes = c.ssz_encode();
    assert_eq!(bytes, schema.encode(&c.to_value()).unwrap());
    assert_eq!(Checkpoint::ssz_decode(&bytes), Ok(c));
    assert_eq!(c.hash_tree_root(), schema.hash_tree_root(&c.to_value()).unwrap());
    assert_eq!(Checkpoint::ssz_decode(&bytes[1..]), Err(Error::Length));
}

#[test]
fn attestation_data_matches_the_generic_codec() {
    let a = AttestationData {
        slot: 9,
        index: u64::MAX,
        beacon_block_root: [3; 32],
        source: Checkpoint { epoch: 1, root: [1; 32] },
        target: Checkpoint { epoch: 2, root: [2; 32] },
    };
    let schema = Schema::Container(vec![
        Schema::Uint64, Schema::Uint64, Schema::ByteVector(32), checkpoint_schema(), checkpoint_schema(),
    ]);
    let bytes = a.ssz_encode();
    assert_eq!(bytes, schema.encode(&a.to_value()).unwrap());
    assert_eq!(AttestationData::ssz_decode(&bytes), Ok(a));
    assert_eq!(a.hash_tree_root(), schema.hash_tree_root(&a.to_value()).unwrap());
    let mut longer = bytes.clone();
    longer.push(0);
    assert_eq!(AttestationData::ssz_decode(&longer), Err(Error::Length));
}

use structs::deneb::{Attestation, Deposit, DepositData, SignedBeaconBlock, Withdrawal};
use structs::{Bitlist, Bitvector, DepositProof, Transaction};

/// A Deneb block with something in each kind of field: lists of fixed and variable items, bits, bytes.
fn busy_block(minimal: bool) -> SignedBeaconBlock {
    let schema = deneb::block(minimal);
    let empty = schema.encode(&schema.default_value().unwrap()).unwrap();
    let mut b = SignedBeaconBlock::ssz_decode(&empty, minimal).unwrap();
    let body = &mut b.message.body;
    body.attestations.push(Attestation {
        aggregation_bits: Bitlist::from_bytes(&[0b1010_0101, 0b0000_0110]).unwrap(),
        data: AttestationData {
            slot: 5,
            index: 1,
            beacon_block_root: [9; 32],
            source: Checkpoint { epoch: 3, root: [4; 32] },
            target: Checkpoint { epoch: 4, root: [5; 32] },
        },
        signature: [6; 96],
    });
    body.deposits.push(Deposit {
        proof: DepositProof::new(vec![[2; 32]; 33]).unwrap(),
        data: DepositData { pubkey: [1; 48], withdrawal_credentials: [3; 32], amount: 32_000_000_000, signature: [8; 96] },
    });
    let bits = if minimal { 32 } else { 512 };
    let mut sync = vec![0u8; bits / 8];
    sync[0] = 0b10;
    body.sync_aggregate.sync_committee_bits = Bitvector::from_bytes(&sync, bits).unwrap();
    body.execution_payload.extra_data = vec![0xee; 7];
    body.execution_payload.transactions = vec![Transaction(vec![1, 2, 3]), Transaction(vec![]), Transaction(vec![7; 100])];
    for i in 0..4 {
        body.execution_payload.withdrawals.push(Withdrawal { index: i, validator_index: 10 + i, address: [i as u8; 20], amount: 1 });
    }
    body.blob_kzg_commitments.push([0xc0; 48]);
    b
}

#[test]
fn a_block_matches_the_generic_codec_in_both_presets() {
    for minimal in [false, true] {
        let schema = deneb::block(minimal);
        let b = busy_block(minimal);
        let bytes = b.ssz_encode(minimal).unwrap();
        let value = schema.decode(&bytes).unwrap();
        assert_eq!(schema.encode(&value).unwrap(), bytes);
        assert_eq!(SignedBeaconBlock::ssz_decode(&bytes, minimal), Ok(b.clone()));
        let (Schema::Container(fields), Value::Sequence(items)) = (&schema, &value) else { panic!("block shape") };
        assert_eq!(b.message.hash_tree_root(minimal), fields[0].hash_tree_root(&items[0]));
        assert_eq!(b.hash_tree_root(minimal), schema.hash_tree_root(&value));
        // The other preset's sync bits have another width, so neither codec reads these bytes as one.
        assert!(SignedBeaconBlock::ssz_decode(&bytes, !minimal).is_err());
        assert!(deneb::block(!minimal).decode(&bytes).is_err());
    }
}

/// consensus-specs v1.7.0 holds 4096 blob commitments a block in both presets; v1.5.0's minimal preset held 32.
#[test]
fn a_minimal_block_holds_4096_blob_commitments() {
    let schema = deneb::block(true);
    let empty = schema.encode(&schema.default_value().unwrap()).unwrap();
    let mut b = SignedBeaconBlock::ssz_decode(&empty, true).unwrap();
    // The root of the all-default minimal body, as consensus-specs v1.7.0 has it.
    assert_eq!(b.message.body.hash_tree_root(true).unwrap(), [
        0x9a, 0x93, 0xf4, 0x8c, 0x8b, 0x8c, 0x44, 0x4c, 0xc7, 0x4b, 0x5c, 0xe8, 0x2e, 0xa6, 0x35, 0x4d,
        0x15, 0xf4, 0xe9, 0xa4, 0xc2, 0x54, 0xc5, 0x47, 0x8c, 0xfd, 0xe6, 0xac, 0x19, 0xed, 0xab, 0xa9,
    ]);
    for (count, fits) in [(33, true), (4096, true), (4097, false)] {
        b.message.body.blob_kzg_commitments = vec![[0xc0; 48]; count];
        assert_eq!(b.ssz_encode(true).is_ok(), fits);
        assert_eq!(b.hash_tree_root(true).is_ok(), fits);
    }
}

#[test]
fn a_block_refuses_what_the_generic_codec_refuses() {
    let bytes = busy_block(false).ssz_encode(false).unwrap();
    // The block's first offset, past the end; then one bit of every byte flipped in turn, sampled.
    let mut bad = bytes.clone();
    bad[0] = 0xff;
    assert!(SignedBeaconBlock::ssz_decode(&bad, false).is_err());
    assert!(deneb::block(false).decode(&bad).is_err());
    for i in (0..bytes.len()).step_by(7) {
        let mut flipped = bytes.clone();
        flipped[i] ^= 0x80;
        let ours = SignedBeaconBlock::ssz_decode(&flipped, false);
        let theirs = deneb::block(false).decode(&flipped);
        assert_eq!(ours.is_ok(), theirs.is_ok(), "byte {}", i);
        if let Ok(b) = ours {
            assert_eq!(b.ssz_encode(false).unwrap(), flipped);
        }
    }
    assert!(SignedBeaconBlock::ssz_decode(&bytes[..bytes.len() - 1], false).is_err());
}

#[test]
fn a_preset_limit_is_the_presets() {
    // Minimal allows 4 withdrawals a payload, mainnet 16.
    let mut b = busy_block(true);
    b.message.body.execution_payload.withdrawals.push(Withdrawal { index: 9, validator_index: 9, address: [9; 20], amount: 9 });
    assert!(b.ssz_encode(true).is_err());
    assert!(b.message.hash_tree_root(true).is_err());
    let mut m = busy_block(false);
    m.message.body.execution_payload.withdrawals = b.message.body.execution_payload.withdrawals.clone();
    assert!(m.ssz_encode(false).is_ok());
}

// ---- Gloas: progressive containers and lists

use structs::{gloas, ProgressiveBytes};

/// Something in the Gloas fields whose types no earlier fork has.
fn gloas_block_and_envelope(minimal: bool) -> (gloas::SignedBeaconBlock, gloas::SignedExecutionPayloadEnvelope) {
    let empty = |schema: Schema| schema.encode(&schema.default_value().unwrap()).unwrap();
    let mut b = gloas::SignedBeaconBlock::ssz_decode(&empty(forks::gloas_signed_beacon_block(minimal)), minimal).unwrap();
    let mut e = gloas::SignedExecutionPayloadEnvelope::ssz_decode(
        &empty(forks::gloas_signed_execution_payload_envelope(minimal)), minimal).unwrap();
    let body = &mut b.message.body;
    let checkpoint = |n: u8| gloas::Checkpoint { epoch: n as u64, root: [n; 32] };
    let data = gloas::AttestationData { slot: 5, index: 1, beacon_block_root: [9; 32], source: checkpoint(3), target: checkpoint(4) };
    let bits = |n: usize| Bitvector::from_bytes(&vec![0x55; n / 8], n).unwrap();
    for i in 0..3 {
        body.attestations.push(gloas::Attestation {
            aggregation_bits: Bitlist::from_bytes(&vec![0xa5; 1 + 40 * i]).unwrap(),
            data,
            signature: [6; 96],
            committee_bits: if minimal { Bitvector::from_bytes(&[0b101], 4).unwrap() } else { bits(64) },
        });
    }
    body.payload_attestations.push(gloas::PayloadAttestation {
        aggregation_bits: bits(if minimal { 16 } else { 512 }),
        data: gloas::PayloadAttestationData { beacon_block_root: [7; 32], slot: 4, payload_present: true, blob_data_available: false },
        signature: [8; 96],
    });
    body.signed_execution_payload_bid.message.blob_kzg_commitments = vec![[0xc0; 48]; 6];
    body.parent_execution_requests.builder_exits = vec![gloas::BuilderExitRequest { source_address: [1; 20], pubkey: [2; 48] }; 7];
    let payload = &mut e.message.payload;
    payload.transactions = vec![ProgressiveBytes(vec![1, 2, 3]), ProgressiveBytes(vec![]), ProgressiveBytes(vec![7; 1000])];
    payload.block_access_list = vec![0xba; 333];
    payload.withdrawals = vec![gloas::Withdrawal { index: 1, validator_index: 2, address: [3; 20], amount: 4 }; 4];
    (b, e)
}

#[test]
fn gloas_types_match_the_generic_codec_in_both_presets() {
    fn check(bytes: &[u8], root: Root, schema: Schema) {
        let value = schema.decode(bytes).unwrap();
        assert_eq!(schema.encode(&value).unwrap(), bytes);
        assert_eq!(schema.hash_tree_root(&value).unwrap(), root);
    }
    for minimal in [false, true] {
        let (b, mut e) = gloas_block_and_envelope(minimal);
        let bytes = b.ssz_encode(minimal).unwrap();
        assert_eq!(gloas::SignedBeaconBlock::ssz_decode(&bytes, minimal), Ok(b.clone()));
        check(&bytes, b.hash_tree_root(minimal).unwrap(), forks::gloas_signed_beacon_block(minimal));
        let bytes = e.ssz_encode(minimal).unwrap();
        assert_eq!(gloas::SignedExecutionPayloadEnvelope::ssz_decode(&bytes, minimal), Ok(e.clone()));
        check(&bytes, e.hash_tree_root(minimal).unwrap(), forks::gloas_signed_execution_payload_envelope(minimal));
        // Minimal allows 4 withdrawals a payload, mainnet 16: progressive lists keep their limits.
        let w = e.message.payload.withdrawals[0];
        e.message.payload.withdrawals.push(w);
        assert_eq!(e.ssz_encode(minimal).is_err(), minimal);
        assert_eq!(e.hash_tree_root(minimal).is_err(), minimal);
    }
}

// ---- types from a description (tools/structs/examples.ssz): any container, union or progressive type

use structs::examples::{
    self as ex, Album, Circle, CircleBody, Figure, Item, Note, Path, First, Flagged, Lone, Maybe, Mixed, Number, Only, Pixel, Point, Polygon,
    Reading, Record, Scene, Shape, Square, SquareBody, Tagged,
};
use structs::{NoneValue, U256};

fn polygon() -> Polygon {
    Polygon {
        points: vec![Point { x: 1, y: 2 }, Point { x: 3, y: 5 }, Point { x: 8, y: 13 }],
        closed: true,
        corners: vec![10, 20, 30, 40],
        mask: Bitvector::from_bytes(&[0b1010_1010, 0b0000_0101], 12).unwrap(),
    }
}

fn album(items: usize) -> Album {
    Album {
        title: b"holiday".to_vec(),
        pixels: (0..5).map(|i| Pixel { at: Point { x: i, y: 2 * i }, color: [i as u8, 1, 2], lit: i % 2 == 0 }).collect(),
        notes: vec![
            Note { author: Point { x: 9, y: 9 }, text: b"first".to_vec(), seen: Bitlist::from_bytes(&[0b0001_0110]).unwrap(), digest: [3; 64] },
            Note { author: Point { x: 0, y: 1 }, text: vec![], seen: Bitlist::from_bytes(&[0xff, 0x01]).unwrap(), digest: [0; 64] },
        ],
        items: (0..items as u64).map(|i| Item { id: i, owner: [i as u8; 20], weight: U256([7; 32]) }).collect(),
        scores: vec![u64::MAX, 0, 42],
        cover: vec![Point { x: 4, y: 4 }, Point { x: 5, y: 5 }],
        flags: Bitlist::from_bytes(&[0b1011_0000, 0b0000_0001]).unwrap(),
    }
}

fn scene(items: usize) -> Scene {
    Scene {
        shape: Shape::Polygon(polygon()),
        path: Path(vec![Point { x: 1, y: 1 }, Point { x: 2, y: 3 }, Point { x: 5, y: 8 }]),
        record: Record(Item { id: 77, owner: [5; 20], weight: U256([1; 32]) }),
        figures: vec![
            Figure::Square(Square(SquareBody { side: 4, color: [9, 8, 7] })),
            Figure::Circle(Circle(CircleBody { radius: 3, center: Point { x: 6, y: 7 } })),
        ],
        album: album(items),
        readings: (0..9u16)
            .map(|i| Reading { sensor: i, count: 7, total: u128::MAX - i as u128, level: if i < 4 { 1 } else { 2 } })
            .collect(),
        levels: vec![1, u16::MAX, 300],
        peaks: vec![u32::MAX, 0, 65536],
        only: Only::Point(Point { x: 21, y: 34 }),
        maybes: vec![Maybe::Empty(NoneValue::new()), Maybe::Note(note()), Maybe::Empty(NoneValue::new())],
        lone: Lone::Circle(Circle(CircleBody { radius: 9, center: Point { x: 1, y: 0 } })),
        records: (0..10u64).map(|i| Record(Item { id: i, owner: [3; 20], weight: U256([i as u8; 32]) })).collect(),
        tagged: vec![],
        corners: (0..4u64).map(|i| Record(Item { id: 100 + i, owner: [i as u8; 20], weight: U256([0; 32]) })).collect(),
        flags: tagged(false)[..2].to_vec(),
        first: First::Point(Point { x: 1, y: 2 }),
        numbers: vec![Number::Big(9), Number::Small(7), Number::Big(u64::MAX)],
        mixed: Mixed::Key([4; 48]),
    }
}

/// Progressive items whose bitvector has the preset's length.
fn tagged(minimal: bool) -> Vec<Tagged> {
    let bits = if minimal { 4 } else { 16 };
    (0..3u32).map(|i| Tagged(Flagged { id: i, flags: Bitvector::from_bytes(&[0b1001, 0b11][..bits / 8 + (bits < 8) as usize], bits).unwrap() })).collect()
}

fn note() -> Note {
    Note { author: Point { x: 2, y: 3 }, text: b"maybe".to_vec(), seen: Bitlist::from_bytes(&[0b0000_0101]).unwrap(), digest: [8; 64] }
}

#[test]
fn described_types_match_the_generic_codec_in_both_presets() {
    for minimal in [false, true] {
        let mut s = scene(3);
        s.tagged = tagged(minimal);
        s.flags = tagged(minimal)[..2].to_vec();
        let schema = ex::schema_Scene(minimal);
        let bytes = s.ssz_encode(minimal).unwrap();
        let value = schema.decode(&bytes).unwrap();
        assert_eq!(schema.encode(&value).unwrap(), bytes);
        assert_eq!(Scene::ssz_decode(&bytes, minimal), Ok(s.clone()));
        assert_eq!(s.hash_tree_root(minimal).unwrap(), schema.hash_tree_root(&value).unwrap());
        let mut longer = bytes.clone();
        longer.push(0);
        assert!(Scene::ssz_decode(&longer, minimal).is_err());
        assert!(schema.decode(&longer).is_err());
    }
}

#[test]
fn a_described_preset_limit_is_the_presets() {
    // Album's items are at most 8 in the minimal preset and 128 in mainnet.
    let s = scene(9);
    assert!(s.ssz_encode(true).is_err());
    assert!(s.hash_tree_root(true).is_err());
    let bytes = s.ssz_encode(false).unwrap();
    assert!(Scene::ssz_decode(&bytes, true).is_err());
    assert!(ex::schema_Scene(true).decode(&bytes).is_err());
    assert_eq!(Scene::ssz_decode(&bytes, false), Ok(s));
}

#[test]
fn unions_and_progressive_types_match_the_generic_codec() {
    fn check(bytes: &[u8], root: Root, schema: Schema) {
        let value = schema.decode(bytes).unwrap();
        assert_eq!(schema.encode(&value).unwrap(), bytes);
        assert_eq!(root, schema.hash_tree_root(&value).unwrap());
    }
    for (tag, s) in [(1, Shape::Point(Point { x: 3, y: 4 })), (2, Shape::Polygon(polygon()))] {
        let bytes = s.ssz_encode().unwrap();
        assert_eq!(bytes[0], tag);
        assert_eq!(Shape::ssz_decode(&bytes), Ok(s.clone()));
        check(&bytes, s.hash_tree_root().unwrap(), ex::schema_Shape(false));
    }
    for f in scene(0).figures {
        let bytes = f.ssz_encode().unwrap();
        assert_eq!(Figure::ssz_decode(&bytes), Ok(f.clone()));
        check(&bytes, f.hash_tree_root().unwrap(), ex::schema_Figure(false));
    }
    let path = scene(0).path;
    check(&path.ssz_encode().unwrap(), path.hash_tree_root().unwrap(), ex::schema_Path(false));
    let empty = Path(vec![]);
    check(&empty.ssz_encode().unwrap(), empty.hash_tree_root().unwrap(), ex::schema_Path(false));
    let record = scene(0).record;
    check(&record.ssz_encode().unwrap(), record.hash_tree_root().unwrap(), ex::schema_Record(false));
    // A progressive list hashes differently from a list of the same items.
    let plain = Schema::List(Box::new(ex::schema_Point(false)), 1024);
    let value = plain.decode(&path.ssz_encode().unwrap()).unwrap();
    assert_ne!(path.hash_tree_root().unwrap(), plain.hash_tree_root(&value).unwrap());
}

#[test]
fn a_union_refuses_what_the_generic_codec_refuses() {
    let good = Shape::Point(Point { x: 1, y: 2 }).ssz_encode().unwrap();
    for bad in [vec![], vec![0], vec![3, 0, 0], [vec![2], good[1..].to_vec()].concat(), good[..5].to_vec()] {
        assert!(Shape::ssz_decode(&bad).is_err(), "{bad:?}");
        assert!(ex::schema_Shape(false).decode(&bad).is_err(), "{bad:?}");
    }
}

#[test]
fn one_option_and_optional_unions_match_the_generic_codec() {
    fn check(bytes: &[u8], root: Root, schema: Schema) {
        let value = schema.decode(bytes).unwrap();
        assert_eq!(schema.encode(&value).unwrap(), bytes);
        assert_eq!(root, schema.hash_tree_root(&value).unwrap());
    }
    let only = Only::Point(Point { x: 5, y: 6 });
    let bytes = only.ssz_encode().unwrap();
    assert_eq!(bytes[0], 5);
    assert_eq!(Only::ssz_decode(&bytes), Ok(only.clone()));
    check(&bytes, only.hash_tree_root().unwrap(), ex::schema_Only(false));
    let lone = scene(0).lone;
    let bytes = lone.ssz_encode().unwrap();
    assert_eq!(Lone::ssz_decode(&bytes), Ok(lone.clone()));
    check(&bytes, lone.hash_tree_root().unwrap(), ex::schema_Lone(false));
    for m in [Maybe::Empty(NoneValue::new()), Maybe::Note(note())] {
        let bytes = m.ssz_encode().unwrap();
        assert_eq!(Maybe::ssz_decode(&bytes), Ok(m.clone()));
        check(&bytes, m.hash_tree_root().unwrap(), ex::schema_Maybe(false));
    }
    assert_eq!(Maybe::Empty(NoneValue::new()).ssz_encode().unwrap(), vec![0]);
    // A selector the union lacks, None with bytes after it, and no selector at all are refused, as the generic codec does.
    let good = only.ssz_encode().unwrap();
    for (bad, schema, ours) in [
        ([vec![1], good[1..].to_vec()].concat(), ex::schema_Only(false), Only::ssz_decode(&[vec![1], good[1..].to_vec()].concat()).is_err()),
        (vec![0, 0], ex::schema_Maybe(false), Maybe::ssz_decode(&[0, 0]).is_err()),
        (vec![], ex::schema_Maybe(false), Maybe::ssz_decode(&[]).is_err()),
    ] {
        assert!(ours, "{bad:?}");
        assert!(schema.decode(&bad).is_err(), "{bad:?}");
    }
}

#[test]
fn lists_and_vectors_of_progressive_items_match_the_generic_codec() {
    for minimal in [false, true] {
        let items = tagged(minimal);
        let list = Schema::List(Box::new(ex::schema_Tagged(minimal)), 8);
        let mut bytes = Vec::new();
        for t in &items {
            bytes.extend(t.ssz_encode(minimal).unwrap());
        }
        let value = list.decode(&bytes).unwrap();
        let mut s = scene(0);
        s.tagged = items.clone();
        s.flags = items[..2].to_vec();
        let whole = s.ssz_encode(minimal).unwrap();
        assert_eq!(Scene::ssz_decode(&whole, minimal).unwrap().tagged, items);
        // The list's root, from the scene's own fields, is the generic codec's.
        let scene_value = ex::schema_Scene(minimal).decode(&whole).unwrap();
        assert_eq!(s.hash_tree_root(minimal).unwrap(), ex::schema_Scene(minimal).hash_tree_root(&scene_value).unwrap());
        assert_eq!(list.encode(&value).unwrap(), bytes);
        // A wrong bit count in the other preset does not write.
        let mut wrong = scene(0);
        wrong.tagged = tagged(!minimal);
        assert!(wrong.ssz_encode(minimal).is_err());
        // A vector of the wrong length does not write either.
        let mut short = s.clone();
        short.corners.pop();
        assert!(short.ssz_encode(minimal).is_err());
        assert!(short.hash_tree_root(minimal).is_err());
        let vector = Schema::Vector(Box::new(ex::schema_Tagged(minimal)), 2);
        let mut two = Vec::new();
        for t in &items[..2] {
            two.extend(t.ssz_encode(minimal).unwrap());
        }
        let value = vector.decode(&two).unwrap();
        assert_eq!(vector.encode(&value).unwrap(), two);
    }
}

#[test]
fn unions_with_data_at_selector_zero_match_the_generic_codec() {
    fn check(bytes: &[u8], root: Root, schema: Schema) {
        let value = schema.decode(bytes).unwrap();
        assert_eq!(schema.encode(&value).unwrap(), bytes);
        assert_eq!(root, schema.hash_tree_root(&value).unwrap());
    }
    // Union[Point]: selector 0.
    let f = First::Point(Point { x: 3, y: 4 });
    let bytes = f.ssz_encode().unwrap();
    assert_eq!(bytes[0], 0);
    assert_eq!(First::ssz_decode(&bytes), Ok(f.clone()));
    check(&bytes, f.hash_tree_root().unwrap(), ex::schema_First(false));
    // Union[uint64, uint32].
    for (n, wire) in [(Number::Big(9), vec![0, 9, 0, 0, 0, 0, 0, 0, 0]), (Number::Small(7), vec![1, 7, 0, 0, 0])] {
        assert_eq!(n.ssz_encode().unwrap(), wire);
        assert_eq!(Number::ssz_decode(&wire), Ok(n.clone()));
        check(&wire, n.hash_tree_root().unwrap(), ex::schema_Number(false));
    }
    // A basic, a declared and a byte-array option.
    for m in [Mixed::Flag(true), Mixed::Note(note()), Mixed::Key([7; 48])] {
        let bytes = m.ssz_encode().unwrap();
        assert_eq!(Mixed::ssz_decode(&bytes), Ok(m.clone()));
        check(&bytes, m.hash_tree_root().unwrap(), ex::schema_Mixed(false));
    }
    // Refused as the generic codec refuses: a selector the union lacks, a short option, a bad bool.
    for (bad, ours, schema) in [
        (vec![1, 0, 0, 0, 0], First::ssz_decode(&[1, 0, 0, 0, 0]).is_err(), ex::schema_First(false)),
        (vec![0, 9, 0], Number::ssz_decode(&[0, 9, 0]).is_err(), ex::schema_Number(false)),
        (vec![0, 2], Mixed::ssz_decode(&[0, 2]).is_err(), ex::schema_Mixed(false)),
    ] {
        assert!(ours, "{bad:?}");
        assert!(schema.decode(&bad).is_err(), "{bad:?}");
    }
}

// tools/check-host.sh runs this once more with little memory: a plan for every item at once does not fit there.
#[test]
fn long_lists_of_small_items_hash_in_parts() {
    // Each one-byte transaction takes 25 hashes, for a list limit of 2^30 bytes.
    let mut block = busy_block(false);
    block.message.body.execution_payload.transactions = (0..32768).map(|i| Transaction(vec![i as u8])).collect();
    let schema = deneb::block(false);
    let bytes = block.ssz_encode(false).unwrap();
    let root = block.hash_tree_root(false).unwrap();
    assert_eq!(schema.unpack(&bytes).unwrap().hash_tree_root(), root);
    assert_eq!(schema.hash_tree_root(&schema.decode(&bytes).unwrap()).unwrap(), root);
    assert_eq!(borrowed::deneb::SignedBeaconBlockView::check(&bytes, false).unwrap().hash_tree_root(), root);
    // A record of one field in 256 slots, and a list of them within a list: parts within parts.
    let mut slots = vec![false; 256];
    slots[255] = true;
    let record = || Schema::Progressive(Box::new(Schema::Container(vec![Schema::Bool])), slots.clone());
    let records = Schema::List(Box::new(record()), 1 << 40);
    let item = |b| Value::Sequence(vec![Value::Bool(b)]);
    let long = Value::Sequence((0..16384).map(|i| item(i % 3 == 0)).collect());
    let kinds = [false, true].map(|b| record().hash_tree_root(&item(b)).unwrap());
    let root = list_root((0..16384).map(|i| kinds[(i % 3 == 0) as usize]).collect(), 40);
    assert_eq!(records.hash_tree_root(&long).unwrap(), root);
    let nested = Schema::List(Box::new(records), 4);
    let both = Value::Sequence(vec![Value::Sequence(vec![item(true)]), long]);
    assert_eq!(nested.hash_tree_root(&both).unwrap(), list_root(vec![list_root(vec![kinds[1]], 40), root], 2));
}

// It runs with little memory too: records of three fields in a struct, and a cached list's root through a shared reference.
/// 32,768 byte lists of one byte, whose trees are 25 levels deep each, and their root. All those trees at once take 80 MB.
fn tiny_lists() -> (Schema, Value, Root) {
    let mut one = [0; 32];
    one[0] = 1;
    let kinds = [[0; 32], one].map(|chunk| list_root(vec![chunk], 25));
    let value = Value::Sequence((0..32768).map(|i| Value::Bytes(vec![(i % 3 == 0) as u8])).collect());
    let root = list_root((0..32768).map(|i| kinds[(i % 3 == 0) as usize]).collect(), 40);
    (Schema::List(Box::new(Schema::ByteList(1 << 30)), 1 << 40), value, root)
}

#[test]
fn long_lists_of_tiny_lists_in_value_root() {
    let (schema, value, root) = tiny_lists();
    assert_eq!(schema.value_root(&value), Ok(root));
}

#[test]
fn long_lists_of_tiny_lists_with_a_hash() {
    let (schema, value, root) = tiny_lists();
    assert_eq!(schema.hash_tree_root_with(&value, &hashing::Sha256), Ok(root));
}

#[test]
fn long_lists_of_tiny_lists_over_chunks() {
    let (schema, value, root) = tiny_lists();
    assert_eq!(schema.hash_tree_root_chunked(&value, &chunked_toy::Wide::new(32)), Ok(root.to_vec()));
}

#[test]
fn long_lists_of_tiny_lists_in_a_tree() {
    let (schema, value, root) = tiny_lists();
    let tree = schema.tree(&value).unwrap();
    assert_eq!(tree.root(), root);
    // Item 3's chunks without its length, nodes 3 and 4 levels down on its left edge, and empty ones beside that edge.
    let item = schema.generalized_index(&[PathPart::Element(3)]).unwrap() << 1;
    for index in [2, item, item << 3, item << 4, item << 5 | 1, item << 5 | 16] {
        assert!(tree.prove(index).unwrap().verify(index, root), "{index}");
    }
}

#[test]
fn long_lists_of_tiny_lists_that_change() {
    let (schema, value, root) = tiny_lists();
    let mut rooted = schema.rooted(value).unwrap();
    rooted.set(32767, Value::Bytes(vec![7])).unwrap();
    assert_ne!(rooted.root(), root);
    rooted.set(32767, Value::Bytes(vec![(32767 % 3 == 0) as u8])).unwrap();
    assert_eq!(rooted.root(), root);
}

#[test]
fn long_lists_of_tiny_lists_in_a_union() {
    // A legacy union has no packed form.
    let (list, value, root) = tiny_lists();
    let schema = Schema::Union(vec![(0, list)]);
    assert_eq!(schema.hash_tree_root(&Value::Selected(0, Box::new(value))), Ok(sha256::pair(root, [0; 32])));
}

#[test]
fn long_lists_of_small_items_hash_in_parts_from_records() {
    use structs::electra::{ExecutionRequests, Validator, WithdrawalRequest};
    let n = 50_000u64;
    let request = |i: u64| WithdrawalRequest { source_address: [i as u8; 20], validator_pubkey: [1; 48], amount: i };
    let requests = ExecutionRequests { deposits: Vec::new(), withdrawals: (0..n).map(request).collect(), consolidations: Vec::new() };
    let many = preset::Preset::load(b"MAX_WITHDRAWAL_REQUESTS_PER_PAYLOAD: 1048576", &preset::Preset::MAINNET).unwrap();
    let bytes = requests.ssz_encode_with(&many).unwrap();
    let list = |fields, limit| Schema::List(Box::new(Schema::Container(fields)), limit);
    let schema = Schema::Container(vec![
        list(vec![Schema::ByteVector(48), Schema::ByteVector(32), Schema::Uint64, Schema::ByteVector(96), Schema::Uint64], 8192),
        list(vec![Schema::ByteVector(20), Schema::ByteVector(48), Schema::Uint64], 1 << 20),
        list(vec![Schema::ByteVector(20), Schema::ByteVector(48), Schema::ByteVector(48)], 2),
    ]);
    assert_eq!(schema.unpack(&bytes).unwrap().hash_tree_root(), requests.hash_tree_root_with(&many).unwrap());
    drop((requests, bytes));
    let validator = |i: u64| Validator {
        pubkey: [i as u8; 48], withdrawal_credentials: [1; 32], effective_balance: i, slashed: i % 3 == 0,
        activation_eligibility_epoch: 1, activation_epoch: 2, exit_epoch: i, withdrawable_epoch: u64::MAX,
    };
    let mut kept = cached::List::from_vec((0..n).map(validator).collect(), 1 << 40).unwrap();
    let root = kept.root();
    assert_eq!(kept.hash_tree_root(), root);
}

/// The root of a list of up to 2^depth items with these roots, a level at a time.
fn list_root(mut roots: Vec<Root>, depth: u32) -> Root {
    let mut count = [0; 32];
    count[..8].copy_from_slice(&(roots.len() as u64).to_le_bytes());
    let mut zero = [0; 32];
    for _ in 0..depth {
        roots = roots.chunks(2).map(|c| sha256::pair(c[0], *c.get(1).unwrap_or(&zero))).collect();
        zero = sha256::pair(zero, zero);
    }
    sha256::pair(roots[0], count)
}

// A run is 4096 validators, 16,384 balances or 131,072 flags, and one thread too hashes more than 16,384 validators in
// runs. So these lists end short of a run's end, at it and past it.
macro_rules! threaded_state {
    ($fork:ident, $schema:expr, $minimal:expr, $lens:expr) => {{
        let schema: Schema = $schema;
        let blank = schema.encode(&schema.default_value().unwrap()).unwrap();
        let mut state = structs::$fork::BeaconState::ssz_decode(&blank, $minimal).unwrap();
        let [validators, balances, scores, previous, current] = $lens;
        state.validators = (0..validators).map(|i| {
            let mut pubkey = [0; 48];
            pubkey[..8].copy_from_slice(&(i as u64).to_le_bytes());
            structs::$fork::Validator {
                pubkey, withdrawal_credentials: [i as u8; 32], effective_balance: i as u64 / 7, slashed: i % 3 == 0,
                activation_eligibility_epoch: 1, activation_epoch: 2, exit_epoch: i as u64, withdrawable_epoch: u64::MAX,
            }
        }).collect();
        state.balances = (0..balances).map(|i| i as u64 + 1).collect();
        state.inactivity_scores = (0..scores).map(|i| i as u64 * 3).collect();
        state.previous_epoch_participation = (0..previous).map(|i| i as u8 % 8).collect();
        state.current_epoch_participation = (0..current).map(|i| i as u8 % 5).collect();
        for (i, mix) in state.randao_mixes.iter_mut().enumerate() { mix[..8].copy_from_slice(&(i as u64).to_le_bytes()); }
        let root = schema.unpack(&state.ssz_encode($minimal).unwrap()).unwrap().hash_tree_root();
        for threads in [0, 1, 2, 3, 8, usize::MAX] {
            assert_eq!(state.hash_tree_root_threads($minimal, threads), Ok(root));
        }
        // A vector of the other preset's length: refused, as on one thread.
        state.randao_mixes.pop();
        assert_eq!(state.hash_tree_root_threads($minimal, 4), state.hash_tree_root($minimal));
        assert!(state.hash_tree_root_threads($minimal, 4).is_err());
    }};
}

#[test]
fn a_state_has_one_root_on_any_number_of_threads() {
    threaded_state!(deneb, deneb::state(true), true, [0, 1, 0, 2, 0]);
    threaded_state!(electra, forks::electra_beacon_state(true), true, [4097, 16384, 16385, 131072, 131073]);
    threaded_state!(fulu, forks::fulu_beacon_state(false), false, [20481, 40000, 4, 0, 300000]);
    threaded_state!(gloas, forks::gloas_beacon_state(false), false, [21846, 87381, 5, 131073, 700000]);
    threaded_state!(gloas, forks::gloas_beacon_state(true), true, [1, 0, 85, 1, 341]);
}

use flow_toy::Pieces;

/// A value through a sink and a source: the bytes of `ssz_encode`, no piece longer than `$most`, and for good, short, long and
/// damaged bytes what `ssz_decode` says.
macro_rules! streams {
    ($t:ty, $value:expr, $minimal:expr, $most:expr) => {{
        let value: $t = $value;
        let bytes = value.ssz_encode($minimal).unwrap();
        assert!(bytes.len() > 3 * 65536, "{} bytes go whole", bytes.len());
        let mut sink = Pieces { seen: vec![42], longest: 0 };
        value.ssz_write_to($minimal, &mut sink).unwrap();
        assert_eq!(sink.seen[1..], bytes);
        assert!(sink.longest <= $most, "a piece of {}", sink.longest);
        let mut more = bytes.clone();
        more.extend_from_slice(&[7; 5]);
        let mut source = &more[..];
        assert_eq!(<$t>::ssz_read_from(&mut source, bytes.len(), $minimal), Ok(value));
        assert_eq!(source, [7; 5]);
        assert!(<$t>::ssz_read_from(&mut &bytes[..bytes.len() - 1], bytes.len(), $minimal).is_err());
        for len in [0, 3, 70000, bytes.len() - 1, bytes.len() + 1] {
            assert_eq!(<$t>::ssz_read_from(&mut &more[..], len, $minimal).ok(), <$t>::ssz_decode(&more[..len], $minimal).ok());
        }
        // Damage in the header, where the offsets are, and then all over.
        for i in 0..160 {
            let at = if i < 120 { i * 5 } else { i * 7919 % bytes.len() };
            let kept = more[at];
            more[at] = if i % 3 == 0 { kept ^ 1 } else { kept.wrapping_add(4 + i as u8) };
            let whole = <$t>::ssz_decode(&more[..bytes.len()], $minimal).ok();
            assert_eq!(<$t>::ssz_read_from(&mut &more[..], bytes.len(), $minimal).ok(), whole, "byte {}", at);
            more[at] = kept;
        }
    }};
}

#[test]
fn structs_stream_as_they_encode() {
    for minimal in [false, true] {
        let mut block = busy_block(minimal);
        let deposit = block.message.body.deposits[0].clone();
        block.message.body.deposits = vec![deposit; 16];
        block.message.body.execution_payload.transactions = (0..900).map(|i| Transaction(vec![i as u8; i % 700])).collect();
        streams!(SignedBeaconBlock, block, minimal, 65536 + 1240);
        let (_, mut envelope) = gloas_block_and_envelope(minimal);
        envelope.message.payload.transactions = (0..40).map(|i| ProgressiveBytes(vec![i as u8; 50 + 160 * i * i])).collect();
        streams!(gloas::SignedExecutionPayloadEnvelope, envelope, minimal, 65536 + 50 + 160 * 39 * 39);
    }
    let schema = deneb::state(true);
    let mut state = structs::deneb::BeaconState::ssz_decode(&schema.encode(&schema.default_value().unwrap()).unwrap(), true).unwrap();
    state.validators = (0..2000u64).map(|i| structs::deneb::Validator {
        pubkey: [i as u8; 48], withdrawal_credentials: [1; 32], effective_balance: i, slashed: i % 2 == 0,
        activation_eligibility_epoch: 1, activation_epoch: 2, exit_epoch: i, withdrawable_epoch: u64::MAX,
    }).collect();
    state.balances = (0..2000).collect();
    state.inactivity_scores = (0..1999).collect();
    state.previous_epoch_participation = (0..2000).map(|i| i as u8).collect();
    let mut broken = state.clone();
    streams!(structs::deneb::BeaconState, state, true, 2 * 65536);
    // A value without an encoding leaves the sink alone.
    broken.randao_mixes.pop();
    let mut sink = Pieces { seen: vec![42], longest: 0 };
    assert!(broken.ssz_write_to(true, &mut sink).is_err());
    assert_eq!((sink.seen, sink.longest), (vec![42], 0));
}
