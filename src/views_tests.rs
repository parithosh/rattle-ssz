use super::*;
use crate::view_names::{deneb_beacon_state, deneb_signed_beacon_block, electra_beacon_state, electra_signed_beacon_block};
use crate::views::{project, reencode, Names};

/// Whether the names follow the schema's shape: one name per container field, items under lists and vectors.
fn aligned(names: &Names, schema: &Schema) -> bool {
    match (names, schema) {
        (Names::Leaf, _) => true,
        (Names::Fields(ns), Schema::Container(fs)) => ns.len() == fs.len() && ns.iter().zip(fs).all(|(n, f)| aligned(&n.1, f)),
        (Names::Items(n), Schema::List(item, _) | Schema::Vector(item, _)) => aligned(n, item),
        _ => false,
    }
}

/// A valid value with every part set from `seed`, lists holding up to two items.
fn sample(schema: &Schema, seed: &mut u64) -> Value {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let s = *seed >> 33;
    match schema {
        Schema::Bool => Value::Bool(s % 2 == 1),
        Schema::Uint8 => Value::Uint8(s as u8),
        Schema::Uint16 => Value::Uint16(s as u16),
        Schema::Uint32 => Value::Uint32(s as u32),
        Schema::Uint64 => Value::Uint64(s),
        Schema::Uint128 => Value::Uint128(s as u128),
        Schema::Uint256 => Value::Uint256([s as u8; 32]),
        Schema::ByteVector(n) => Value::Bytes((0..*n).map(|i| (s as usize + i) as u8).collect()),
        Schema::ByteList(n) => Value::Bytes((0..(*n).min(3)).map(|i| (s as usize + i) as u8).collect()),
        Schema::BitVector(n) => Value::Bits((0..*n).map(|i| (s as usize + i) % 3 == 0).collect()),
        Schema::BitList(n) => Value::Bits((0..(*n).min(5)).map(|i| (s as usize + i) % 2 == 0).collect()),
        Schema::Vector(item, n) => Value::Sequence((0..*n).map(|_| sample(item, seed)).collect()),
        Schema::List(item, n) => Value::Sequence((0..(*n).min(2)).map(|_| sample(item, seed)).collect()),
        Schema::Container(fields) => Value::Sequence(fields.iter().map(|f| sample(f, seed)).collect()),
        _ => panic!("sample: unsupported schema"),
    }
}

fn field<'a>(names: &Names, value: &'a Value, name: &str) -> &'a Value {
    let (Names::Fields(ns), Value::Sequence(vs)) = (names, value) else { panic!() };
    &vs[ns.iter().position(|n| n.0 == name.as_bytes()).unwrap()]
}

#[test]
fn views_names_follow_schemas() {
    for minimal in [true, false] {
        assert!(aligned(&deneb_beacon_state(), &crate::deneb::state(minimal)));
        assert!(aligned(&deneb_signed_beacon_block(), &crate::deneb::block(minimal)));
        assert!(aligned(&electra_beacon_state(), &crate::forks::electra_beacon_state(minimal)));
        assert!(aligned(&electra_signed_beacon_block(), &crate::forks::electra_signed_beacon_block(minimal)));
    }
}

#[test]
fn views_state_deneb_to_electra_and_back() {
    let deneb = crate::deneb::state(true);
    let electra = crate::forks::electra_beacon_state(true);
    let value = sample(&deneb, &mut 7);
    let bytes = deneb.encode(&value).unwrap();

    let moved = project(&deneb_beacon_state(), &value, &electra, &electra_beacon_state()).unwrap();
    for name in ["slot", "fork", "validators", "balances", "latest_execution_payload_header", "historical_summaries"] {
        assert_eq!(field(&electra_beacon_state(), &moved, name), field(&deneb_beacon_state(), &value, name), "{name}");
    }
    // Electra's new fields start at their defaults.
    assert_eq!(field(&electra_beacon_state(), &moved, "deposit_requests_start_index"), &Value::Uint64(0));
    assert_eq!(field(&electra_beacon_state(), &moved, "pending_deposits"), &Value::Sequence(vec![]));
    assert!(electra.hash_tree_root(&moved).is_ok());

    // Electra keeps every Deneb field with its shape, so the round trip gives the same bytes.
    let forward = reencode(&deneb, &deneb_beacon_state(), &bytes, &electra, &electra_beacon_state()).unwrap();
    assert_eq!(forward, electra.encode(&moved).unwrap());
    let back = reencode(&electra, &electra_beacon_state(), &forward, &deneb, &deneb_beacon_state()).unwrap();
    assert_eq!(back, bytes);
}

#[test]
fn views_block_across_forks() {
    let deneb = crate::deneb::block(true);
    let electra = crate::forks::electra_signed_beacon_block(true);
    let mut value = sample(&deneb, &mut 11);
    let bytes = deneb.encode(&value).unwrap();
    // Electra allows one attester slashing a block, Deneb two: the second does not fit the Electra view.
    assert_eq!(reencode(&deneb, &deneb_signed_beacon_block(), &bytes, &electra, &electra_signed_beacon_block()), Err(Error::Length));
    let Value::Sequence(parts) = &mut value else { panic!() };
    let Value::Sequence(block) = &mut parts[0] else { panic!() };
    let Value::Sequence(body) = &mut block[4] else { panic!() };
    let Value::Sequence(slashings) = &mut body[4] else { panic!() };
    slashings.pop();
    let bytes = deneb.encode(&value).unwrap();
    let forward = reencode(&deneb, &deneb_signed_beacon_block(), &bytes, &electra, &electra_signed_beacon_block()).unwrap();
    let back = reencode(&electra, &electra_signed_beacon_block(), &forward, &deneb, &deneb_signed_beacon_block()).unwrap();
    assert_eq!(back, bytes);

    // An Electra block whose attestation bits outgrow Deneb's limit does not fit the Deneb view.
    let mut big = sample(&electra, &mut 5);
    let Value::Sequence(parts) = &mut big else { panic!() };
    let Value::Sequence(block) = &mut parts[0] else { panic!() };
    let Value::Sequence(body) = &mut block[4] else { panic!() };
    let Value::Sequence(attestations) = &mut body[5] else { panic!() };
    let Value::Sequence(attestation) = &mut attestations[0] else { panic!() };
    attestation[0] = Value::Bits(vec![true; 3000]);
    let electra_bytes = electra.encode(&big).unwrap();
    let projected = project(&electra_signed_beacon_block(), &big, &deneb, &deneb_signed_beacon_block()).unwrap();
    let refused = deneb.encode(&projected).unwrap_err();
    assert_eq!(reencode(&electra, &electra_signed_beacon_block(), &electra_bytes, &deneb, &deneb_signed_beacon_block()), Err(refused));
}

#[test]
fn views_by_name() {
    let names = |list: &[&str]| Names::Fields(list.iter().map(|n| (n.as_bytes().to_vec(), Names::Leaf)).collect());
    let value = Value::Sequence(vec![Value::Uint8(1), Value::Uint16(2), Value::Uint32(3)]);
    // Moved, dropped and added fields.
    let to = Schema::Container(vec![Schema::Uint32, Schema::Uint8, Schema::Uint64]);
    assert_eq!(
        project(&names(&["a", "b", "c"]), &value, &to, &names(&["c", "a", "d"])),
        Some(Value::Sequence(vec![Value::Uint32(3), Value::Uint8(1), Value::Uint64(0)]))
    );
    // A missing field without a default, and names that do not follow the target's shape.
    let union = Schema::Container(vec![Schema::CompatibleUnion(vec![(1, Schema::Uint8)])]);
    assert_eq!(project(&names(&["a", "b", "c"]), &value, &union, &names(&["z"])), None);
    assert_eq!(project(&names(&["a", "b", "c"]), &value, &to, &names(&["c"])), None);
    assert_eq!(project(&Names::Leaf, &value, &to, &names(&["c", "a", "d"])), None);
    // A leaf goes over as it is; the target's encoder judges it.
    assert_eq!(project(&Names::Leaf, &value, &Schema::Uint8, &Names::Leaf), Some(Value::Sequence(vec![Value::Uint8(1), Value::Uint16(2), Value::Uint32(3)])));
}

#[test]
fn views_strict() {
    use crate::views::{covers, project_strict};
    let deneb = crate::deneb::state(true);
    let electra = crate::forks::electra_beacon_state(true);
    let value = sample(&deneb, &mut 3);
    // Electra adds fields that a Deneb state lacks, so the strict view refuses; the other way it agrees with project.
    assert!(!covers(&deneb_beacon_state(), &electra_beacon_state()));
    assert_eq!(project_strict(&deneb_beacon_state(), &value, &electra, &electra_beacon_state()), None);
    let moved = project(&deneb_beacon_state(), &value, &electra, &electra_beacon_state()).unwrap();
    assert!(covers(&electra_beacon_state(), &deneb_beacon_state()));
    assert_eq!(
        project_strict(&electra_beacon_state(), &moved, &deneb, &deneb_beacon_state()),
        project(&electra_beacon_state(), &moved, &deneb, &deneb_beacon_state())
    );
    assert_eq!(project_strict(&electra_beacon_state(), &moved, &deneb, &deneb_beacon_state()), Some(value));
    // A missing name deep inside: the fork's `epoch` renamed in the target.
    let names = |list: &[&str]| Names::Fields(list.iter().map(|n| (n.as_bytes().to_vec(), Names::Leaf)).collect());
    let nested = |inner: Names| Names::Fields(vec![(b"fork".to_vec(), inner)]);
    assert!(covers(&nested(names(&["a", "epoch"])), &nested(names(&["epoch"]))));
    assert!(!covers(&nested(names(&["a", "epoch"])), &nested(names(&["era"]))));
}

#[test]
fn views_reencode_strict() {
    use crate::views::reencode_strict;
    let deneb = crate::deneb::state(true);
    let electra = crate::forks::electra_beacon_state(true);
    let value = sample(&deneb, &mut 9);
    let bytes = deneb.encode(&value).unwrap();
    assert_eq!(reencode_strict(&deneb, &deneb_beacon_state(), &bytes, &electra, &electra_beacon_state()), Err(Error::Type));
    let forward = reencode(&deneb, &deneb_beacon_state(), &bytes, &electra, &electra_beacon_state()).unwrap();
    assert_eq!(reencode_strict(&electra, &electra_beacon_state(), &forward, &deneb, &deneb_beacon_state()), Ok(bytes));
}

#[test]
fn views_of_progressive_containers() {
    use crate::views::{project_view, reencode_strict, reencode_view};
    let leaves = |list: &[&str]| -> Vec<(Vec<u8>, Names)> { list.iter().map(|n| (n.as_bytes().to_vec(), Names::Leaf)).collect() };
    let progressive = |fields: Vec<Schema>, mask: Vec<bool>| Schema::Progressive(Box::new(Schema::Container(fields)), mask);
    let list = |item: Schema| Schema::Progressive(Box::new(Schema::List(Box::new(item), usize::MAX)), vec![]);
    // A later fork's item keeps slots 0 and 2, in a progressive list inside a progressive container.
    let old = progressive(vec![Schema::Uint8, Schema::Uint16, Schema::Uint32], vec![true, true, true]);
    let new = progressive(vec![Schema::Uint8, Schema::Uint32], vec![true, false, true]);
    let from = progressive(vec![Schema::Uint64, list(old)], vec![true, true]);
    let to = progressive(vec![list(new), Schema::Uint64], vec![false, true, false, true]);
    let item = |names: &[&str]| Names::Items(Box::new(Names::Fields(leaves(names))));
    let from_names = Names::Fields(vec![(b"slot".to_vec(), Names::Leaf), (b"items".to_vec(), item(&["a", "b", "c"]))]);
    let to_names = Names::Fields(vec![(b"items".to_vec(), item(&["a", "c"])), (b"slot".to_vec(), Names::Leaf)]);
    let value = Value::Sequence(vec![
        Value::Uint64(9),
        Value::Sequence(vec![Value::Sequence(vec![Value::Uint8(1), Value::Uint16(2), Value::Uint32(3)])]),
    ]);
    let want = Value::Sequence(vec![
        Value::Sequence(vec![Value::Sequence(vec![Value::Uint8(1), Value::Uint32(3)])]),
        Value::Uint64(9),
    ]);
    assert_eq!(project_view(&from_names, &value, &to, &to_names), Some(want));
    let bytes = from.encode(&value).unwrap();
    // offset 12, slot 9, then the one item.
    let out = vec![12, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 1, 3, 0, 0, 0];
    assert_eq!(reencode_view(&from, &from_names, &bytes, &to, &to_names), Ok(out));
    // The strict view of plain containers alone does not reach it, and a missing field is still refused.
    assert_eq!(reencode_strict(&from, &from_names, &bytes, &to, &to_names), Err(Error::Type));
    let extra = Names::Fields(vec![(b"items".to_vec(), item(&["a", "z"])), (b"slot".to_vec(), Names::Leaf)]);
    assert_eq!(reencode_view(&from, &from_names, &bytes, &to, &extra), Err(Error::Type));
}

// EIP-8016's rules by name, each with a pair that keeps it and a pair that breaks it.
#[test]
fn compatibility_by_name() {
    let names = |list: &[&str]| Names::Fields(list.iter().map(|n| (n.as_bytes().to_vec(), Names::Leaf)).collect());
    let two = |a: Schema, b: Schema| Schema::Container(vec![a, b]);
    let point = || two(Schema::Uint64, Schema::ByteVector(4));
    let bytes = || two(Schema::Uint64, Schema::Vector(Box::new(Schema::Uint8), 4));
    let epoch = || names(&["epoch", "root"]);
    // Containers: the same names in the same order, and compatible types.
    assert!(point().compatible_by_name(&epoch(), &bytes(), &epoch()));
    assert!(!point().compatible_by_name(&epoch(), &point(), &names(&["slot", "root"])));
    assert!(!point().compatible_by_name(&epoch(), &two(Schema::Uint32, Schema::ByteVector(4)), &epoch()));
    assert!(!point().compatible_by_name(&epoch(), &Schema::Container(vec![Schema::Uint64]), &names(&["epoch"])));
    // Names count below a list and a vector too.
    let list = |s: Schema| Schema::List(Box::new(s), 8);
    let of = |n: Names| Names::Items(Box::new(n));
    assert!(list(point()).compatible_by_name(&of(epoch()), &list(bytes()), &of(epoch())));
    assert!(!list(point()).compatible_by_name(&of(epoch()), &list(point()), &of(names(&["epoch", "hash"]))));
    assert!(!list(point()).compatible_by_name(&of(epoch()), &Schema::List(Box::new(point()), 9), &of(epoch())));
    // Progressive containers (EIP-7495): `[1, 0, 1]` has fields at slots 0 and 2.
    let laid = |m: &[bool], fields: Vec<Schema>| Schema::Progressive(Box::new(Schema::Container(fields)), m.to_vec());
    let square = || laid(&[true, false, true], vec![Schema::Uint16, Schema::Uint8]);
    let circle = || laid(&[false, true, true], vec![Schema::Uint16, Schema::Uint8]);
    assert!(square().compatible_by_name(&names(&["side", "color"]), &circle(), &names(&["radius", "color"])));
    // One slot with two names, one name at two slots, and one slot with two types.
    assert!(!square().compatible_by_name(&names(&["side", "color"]), &circle(), &names(&["radius", "colour"])));
    assert!(!square().compatible_by_name(&names(&["side", "color"]), &circle(), &names(&["side", "color"])));
    assert!(!square().compatible_by_name(&names(&["side", "color"]), &laid(&[false, true, true], vec![Schema::Uint16, Schema::Uint16]), &names(&["radius", "color"])));
    // A union: every option of one against every option of the other.
    let union = |a: Schema, b: Schema| Schema::CompatibleUnion(vec![(1, a), (2, b)]);
    let options = |a: Names, b: Names| Names::Fields(vec![(b"1".to_vec(), a), (b"2".to_vec(), b)]);
    let shapes = || options(names(&["side", "color"]), names(&["radius", "color"]));
    assert!(union(square(), circle()).compatible_by_name(&shapes(), &union(circle(), square()), &options(names(&["radius", "color"]), names(&["side", "color"]))));
    assert!(!union(square(), circle()).compatible_by_name(&shapes(), &union(square(), circle()), &options(names(&["side", "color"]), names(&["radius", "colour"]))));
    // The beacon states of two forks differ in their fields; each is compatible with itself.
    let (deneb, electra) = (crate::deneb::state(true), crate::forks::electra_beacon_state(true));
    assert!(deneb.compatible_by_name(&deneb_beacon_state(), &crate::deneb::state(true), &deneb_beacon_state()));
    assert!(!deneb.compatible_by_name(&deneb_beacon_state(), &electra, &electra_beacon_state()));
}
