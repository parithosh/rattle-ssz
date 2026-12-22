use super::*;
use crate::expr::{deneb_block, deneb_constants, deneb_state, eval, load_preset, lookup, Line, Shape};

fn constants(pairs: &[(&str, u64)]) -> Vec<(Vec<u8>, u64)> {
    pairs.iter().map(|(n, v)| (n.as_bytes().to_vec(), *v)).collect()
}

fn same_schema(a: &Schema, b: &Schema) -> bool {
    use Schema::*;
    let all = |x: &[Schema], y: &[Schema]| x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same_schema(p, q));
    let options = |x: &[(u8, Schema)], y: &[(u8, Schema)]| {
        x.len() == y.len() && x.iter().zip(y).all(|(p, q)| p.0 == q.0 && same_schema(&p.1, &q.1))
    };
    match (a, b) {
        (Bool, Bool) | (Uint8, Uint8) | (Uint16, Uint16) | (Uint32, Uint32) | (Uint64, Uint64)
        | (Uint128, Uint128) | (Uint256, Uint256) | (None, None) => true,
        (ByteVector(m), ByteVector(n)) | (ByteList(m), ByteList(n)) | (BitVector(m), BitVector(n))
        | (BitList(m), BitList(n)) => m == n,
        (Vector(x, m), Vector(y, n)) | (List(x, m), List(y, n)) => m == n && same_schema(x, y),
        (Container(x), Container(y)) => all(x, y),
        (Progressive(x, m), Progressive(y, n)) => m == n && same_schema(x, y),
        (Union(x), Union(y)) | (CompatibleUnion(x), CompatibleUnion(y)) => options(x, y),
        _ => false,
    }
}

use crate::preset_files::{MAINNET, MINIMAL};

fn preset(files: &[&[u8]]) -> Vec<(Vec<u8>, u64)> {
    let mut table = deneb_constants();
    for file in files {
        assert_eq!(load_preset(file, &mut table), 0);
    }
    table
}

#[test]
fn expr_precedence_and_order() {
    let none = constants(&[]);
    let cases: &[(&str, u64)] = &[
        ("1+2*3", 7),
        ("(1+2)*3", 9),
        ("10-3-2", 5),
        ("100/10/5", 2),
        ("7/2*2", 6),
        ("2*(3+4)*5", 70),
        ("  ( 8 )  ", 8),
        ("\t1\r+ 1 ", 2),
        ("18446744073709551615", u64::MAX),
        ("18446744073709551614+1", u64::MAX),
        ("0-0", 0),
        ("007", 7),
    ];
    for (text, want) in cases {
        assert_eq!(eval(text.as_bytes(), &none), Some(*want), "{text}");
    }
}

#[test]
fn expr_refusals() {
    let table = constants(&[("A", 4), ("B", 0)]);
    for text in [
        "", " ", "1+", "+1", "(1", "1)", "()", "1 2", "1**2", "-1", "2-3", "A/B", "1/0",
        "18446744073709551616", "18446744073709551615+1", "4294967296*4294967296", "C", "A+C", "1.5", "0x10",
        "A B", "a",
    ] {
        assert_eq!(eval(text.as_bytes(), &table), None, "{text:?}");
    }
}

#[test]
fn expr_names() {
    let table = constants(&[("SLOTS_PER_EPOCH", 32), ("EPOCHS_PER_HISTORICAL_VECTOR", 65536), ("X_1", 3), ("SLOTS_PER_EPOCH", 8)]);
    // A later entry hides an earlier one.
    assert_eq!(lookup(b"SLOTS_PER_EPOCH", &table), Some(8));
    assert_eq!(eval(b"(EPOCHS_PER_HISTORICAL_VECTOR*SLOTS_PER_EPOCH)/8", &table), Some(65536));
    assert_eq!(eval(b"X_1*X_1", &table), Some(9));
    assert_eq!(eval(b"_", &table), None);
}

#[test]
fn expr_deep_and_long() {
    let none = constants(&[]);
    let depth = 2000;
    let nested = format!("{}1{}", "(".repeat(depth), ")".repeat(depth));
    assert_eq!(eval(nested.as_bytes(), &none), Some(1));
    let long = vec!["1"; 200_000].join("+");
    assert_eq!(eval(long.as_bytes(), &none), Some(200_000));
    let spaced = format!("{}5{}", " ".repeat(1 << 20), " ".repeat(1 << 20));
    assert_eq!(eval(spaced.as_bytes(), &none), Some(5));
}

#[test]
fn expr_nesting_limit() {
    let nested = |depth: usize| [vec![b'('; depth], b"1".to_vec(), vec![b')'; depth]].concat();
    assert_eq!(eval(&nested(2000), &[]), Some(1));
    assert_eq!(eval(&nested(2001), &[]), None);
    // Parentheses that close make room again, and those side by side do not nest.
    let wide = [nested(2000), b"+".to_vec(), nested(2000)].concat();
    assert_eq!(eval(&wide, &[]), Some(2));
    assert_eq!(eval(vec!["(1)"; 5000].join("+").as_bytes(), &[]), Some(5000));
}

#[test]
fn expr_long_lines_do_not_overflow() {
    use crate::expr::load_config;
    let n = 1 << 20;
    let value = |c: u8| [b"A: ".to_vec(), vec![c; n]].concat();
    assert_eq!(eval(&vec![b'('; n], &[]), None);
    assert_eq!(eval(&[vec![b'0'; n], b"12".to_vec()].concat(), &[]), Some(12));
    for load in [load_preset, load_config] {
        let mut table = Vec::new();
        assert_eq!(load(&value(b'('), &mut table), 1);
        assert_eq!(load(&value(b'0'), &mut table), 0);
        assert_eq!(table, vec![(b"A".to_vec(), 0)]);
    }
    // A long name, and a table of many constants whose first entry is the one asked for.
    let name = vec![b'A'; n];
    assert_eq!(eval(&name, &[(name.clone(), 7)]), Some(7));
    let table: Vec<_> = (0..n as u64).map(|i| (format!("A{i}").into_bytes(), i)).collect();
    assert_eq!(lookup(b"A0", &table), Some(0));
}

#[test]
fn preset_lines() {
    let mut table = constants(&[("BASE", 10)]);
    let text = b"# comment\n\nA: 2 # two\n  B : A*BASE\nC: 'mainnet'\nD: 0x01\nE: 99999999999999999999\nF:\n3: 4\nG 5\nBASE: 1\nH: BASE";
    assert_eq!(load_preset(text, &mut table), 6);
    assert_eq!(lookup(b"A", &table), Some(2));
    assert_eq!(lookup(b"B", &table), Some(20));
    assert_eq!(lookup(b"H", &table), Some(1));
    assert_eq!(lookup(b"C", &table), None);
    assert!(matches!(crate::expr::read_line(b"  # only a comment", &table), Line::Blank));
    assert!(matches!(crate::expr::read_line(b"X: 1 +", &table), Line::Bad));
    assert!(matches!(crate::expr::read_line(b"X: 1 + 1\r", &table), Line::Entry(_, 2)));
    let mut empty = Vec::new();
    assert_eq!(load_preset(b"", &mut empty), 0);
    assert!(empty.is_empty());
}

#[test]
fn preset_deneb_matches_fixed_schemas() {
    for (files, minimal) in [(&MAINNET, false), (&MINIMAL, true)] {
        let table = preset(files);
        let state = deneb_state().resolve(&table).unwrap();
        let block = deneb_block().resolve(&table).unwrap();
        assert!(same_schema(&state, &crate::deneb::state(minimal)));
        assert!(same_schema(&block, &crate::deneb::block(minimal)));
        let value = state.default_value().unwrap();
        assert_eq!(state.hash_tree_root(&value), crate::deneb::state(minimal).hash_tree_root(&value));
    }
}

#[test]
fn preset_devnet_override() {
    let mut table = preset(&MINIMAL);
    assert_eq!(load_preset(b"SLOTS_PER_HISTORICAL_ROOT: 2 * SLOTS_PER_EPOCH\nMAX_BLOB_COMMITMENTS_PER_BLOCK: 6\n", &mut table), 0);
    let state = deneb_state().resolve(&table).unwrap();
    let Schema::Container(fields) = &state else { panic!() };
    assert!(matches!(fields[5], Schema::Vector(_, 16)));
    // A size that is missing from the table leaves the schema unresolved.
    assert!(deneb_state().resolve(&deneb_constants()).is_none());
    assert!(Shape::ByteList(b"1/0".to_vec()).resolve(&table).is_none());
}

#[test]
fn shape_arrays_per_dimension() {
    use crate::expr::Dim;
    let table = constants(&[("MAX_ROWS", 16), ("WIDTH", 4)]);
    // [[u64; WIDTH * 8]; ≤ MAX_ROWS]
    let shape = Shape::array(Shape::Exact(Schema::Uint64), vec![Dim::List(b"MAX_ROWS".to_vec()), Dim::Vector(b"WIDTH*8".to_vec())]);
    let want = Schema::List(Box::new(Schema::Vector(Box::new(Schema::Uint64), 32)), 16);
    assert!(same_schema(&shape.resolve(&table).unwrap(), &want));
    // Three dimensions over byte lists: [[[ByteList ≤ 2]; 3]; ≤ 5]
    let bytes = Shape::array(
        Shape::ByteList(b"2".to_vec()),
        vec![Dim::List(b"5".to_vec()), Dim::Vector(b"3".to_vec())],
    );
    let want = Schema::List(Box::new(Schema::Vector(Box::new(Schema::ByteList(2)), 3)), 5);
    assert!(same_schema(&bytes.resolve(&table).unwrap(), &want));
    assert!(same_schema(&Shape::array(Shape::Exact(Schema::Bool), vec![]).resolve(&table).unwrap(), &Schema::Bool));
    assert!(Shape::array(Shape::Exact(Schema::Bool), vec![Dim::List(b"MISSING".to_vec())]).resolve(&table).is_none());
}

#[test]
fn config_files_hex_and_quotes() {
    use crate::expr::{config_value, load_config};
    use crate::preset_files::{MAINNET_CONFIG, MINIMAL_CONFIG};
    let none = constants(&[("A", 3)]);
    for (text, want) in [
        ("0x04000000", Some(0x0400_0000u64)), ("0X1f", Some(31)), (" 0xffffffffffffffff ", Some(u64::MAX)),
        ("0x10000000000000000", None), ("0x", None), ("0xg1", None), ("0x1 2", None),
        ("'12'", Some(12)), ("\"0x10\" ", Some(16)), ("'A*2'", Some(6)), ("'mainnet'", None), ("'12", None), ("'1' x", None),
        ("7", Some(7)), ("A+1", Some(4)), ("", None),
    ] {
        assert_eq!(config_value(text.as_bytes(), &none), want, "{text:?}");
    }
    for (file, deneb_version, seconds) in [(MAINNET_CONFIG, 0x0400_0000, 12), (MINIMAL_CONFIG, 0x0400_0001, 6)] {
        let mut table = Vec::new();
        let skipped = load_config(file, &mut table);
        assert_eq!(lookup(b"DENEB_FORK_VERSION", &table), Some(deneb_version));
        assert_eq!(lookup(b"SECONDS_PER_SLOT", &table), Some(seconds));
        assert_eq!(lookup(b"TERMINAL_BLOCK_HASH", &table), Some(0));
        // The quoted names and the 20-byte deposit contract address do not read as numbers.
        assert_eq!(lookup(b"PRESET_BASE", &table), None);
        assert_eq!(lookup(b"DEPOSIT_CONTRACT_ADDRESS", &table), None);
        assert!(skipped >= 3 && skipped < 10, "{skipped}");
        // load_preset still skips what it skipped before.
        let mut plain = Vec::new();
        assert!(load_preset(file, &mut plain) > skipped);
    }
}

#[test]
fn long_files_load_in_one_pass() {
    use crate::expr::load_config;
    // Reading each name's value off the whole table would be about 10^9 comparisons.
    let count = 1u64 << 15;
    let mut text = String::from("N0: 1\n");
    for i in 1..count {
        text += &format!("N{i}: N{} + 1\n", i - 1);
    }
    for load in [load_preset, load_config] {
        let start = std::time::Instant::now();
        let mut table = constants(&[("N0", 7)]);
        assert_eq!(load(text.as_bytes(), &mut table), 0);
        assert_eq!(table.last().unwrap().1, count);
        // A later entry hides an earlier one.
        assert_eq!(load(b"N5: N0\nN0: N5 + 1\nN5: N0 + N5", &mut table), 0);
        assert_eq!(lookup(b"N5", &table), Some(3));
        assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
    }
}
