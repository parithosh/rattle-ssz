//! Trees in one table against the roots that no table makes, and packed records through streams.

use crate::hashing::Sha256;
use crate::merkle::ZERO_ROOTS;
use crate::structs::flow::{Sink, Source};
use crate::{Error, Root, Schema, Value, pair};

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// Which kinds of schema and value a case draws, each with probability one half.
const FEATURES: [&str; 10] = ["containers", "lists", "vectors", "basic runs", "bits", "byte lists", "progressive", "unions", "repeats", "zero hashes"];

struct Gen {
    rng: Rng,
    on: [bool; 10],
}

impl Gen {
    fn schema(&mut self, depth: u32) -> Schema {
        let pick = self.rng.below(12) as usize;
        if depth > 0 {
            match pick {
                0 | 1 if self.on[0] => {
                    let n = 1 + self.rng.below(5);
                    let fields = Schema::Container((0..n).map(|_| self.schema(depth - 1)).collect());
                    if !self.on[6] || self.rng.below(2) == 0 { return fields; }
                    let mut mask = vec![true; n as usize];
                    for _ in 0..self.rng.below(4) { mask.insert(self.rng.below(mask.len() as u64) as usize, false); }
                    return Schema::Progressive(Box::new(fields), mask);
                }
                2 | 3 if self.on[1] => return self.list(depth),
                4 if self.on[2] => return Schema::Vector(Box::new(self.schema(depth - 1)), 1 + self.rng.below(9) as usize),
                5 if self.on[7] => return Schema::CompatibleUnion(vec![(1, self.schema(depth - 1))]),
                6 if self.on[7] => return Schema::Union(vec![(0, self.schema(depth - 1)), (3, self.schema(depth - 1))]),
                _ => {}
            }
        }
        match pick {
            0 | 1 if self.on[3] => Schema::List(Box::new(Schema::Uint64), [5, 64, 1 << 40][self.rng.below(3) as usize]),
            2 if self.on[3] => Schema::Vector(Box::new(Schema::Uint16), 1 + self.rng.below(70) as usize),
            3 if self.on[4] => Schema::BitList([9, 600, 1 << 20][self.rng.below(3) as usize]),
            4 if self.on[4] => Schema::BitVector(1 + self.rng.below(600) as usize),
            5 if self.on[5] => Schema::ByteList([40, 1 << 30][self.rng.below(2) as usize]),
            6 if self.on[6] => Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint32), 1 << 20)), vec![]),
            7 | 8 => Schema::ByteVector(1 + self.rng.below(100) as usize),
            9 => Schema::Uint256,
            10 => Schema::Bool,
            _ => Schema::ByteVector(32),
        }
    }

    fn list(&mut self, depth: u32) -> Schema {
        let list = Schema::List(Box::new(self.schema(depth - 1)), [8, 100, 1 << 40][self.rng.below(3) as usize]);
        if self.on[6] && self.rng.below(2) == 0 { Schema::Progressive(Box::new(list), vec![]) } else { list }
    }

    fn bytes(&mut self, n: usize) -> Vec<u8> {
        if n == 32 && self.on[9] && self.rng.below(2) == 0 { return ZERO_ROOTS[self.rng.below(65) as usize].to_vec(); }
        // Runs of one byte, so that chunks repeat.
        let same = self.rng.below(3) == 0;
        let b = self.rng.below(3) as u8;
        (0..n).map(|_| if same { b } else { self.rng.below(256) as u8 }).collect()
    }

    fn items(&mut self, n: usize, of: &Schema) -> Value {
        let mut out: Vec<Value> = Vec::new();
        while out.len() < n {
            let old = if self.on[8] && !out.is_empty() && self.rng.below(3) > 0 { Some(self.rng.below(out.len() as u64) as usize) } else { None };
            // The very item again, or one with a part changed.
            let v = match old {
                Some(i) => {
                    let mut again = of.decode(&of.encode(&out[i]).unwrap()).unwrap();
                    if let (Value::Sequence(parts), Schema::Container(fields)) = (&mut again, of) {
                        let k = self.rng.below(parts.len() as u64) as usize;
                        if self.rng.below(2) == 0 { parts[k] = self.value(&fields[k]); }
                    }
                    again
                }
                None => self.value(of),
            };
            out.push(v);
        }
        Value::Sequence(out)
    }

    fn value(&mut self, s: &Schema) -> Value {
        match s {
            Schema::Bool => Value::Bool(self.rng.below(2) == 1),
            Schema::Uint16 => Value::Uint16(self.rng.below(3) as u16),
            Schema::Uint32 => Value::Uint32(self.rng.below(1 << 20) as u32),
            Schema::Uint64 => Value::Uint64(self.rng.below(4)),
            Schema::Uint256 => Value::Uint256(self.bytes(32).try_into().unwrap()),
            Schema::ByteVector(n) => Value::Bytes(self.bytes(*n)),
            Schema::ByteList(n) => { let k = self.rng.below(200.min(*n as u64 + 1)) as usize; Value::Bytes(self.bytes(k)) }
            Schema::BitVector(n) => Value::Bits((0..*n).map(|_| self.rng.below(4) == 0).collect()),
            Schema::BitList(n) => { let k = self.rng.below(700.min(*n as u64 + 1)); Value::Bits((0..k).map(|_| self.rng.below(4) == 0).collect()) }
            Schema::Container(fields) => Value::Sequence(fields.iter().map(|f| self.value(f)).collect()),
            Schema::Vector(of, n) => self.items(*n, of),
            Schema::List(of, n) => { let k = self.rng.below(20.min(*n as u64 + 1)) as usize; self.items(k, of) }
            Schema::Progressive(inner, _) => self.value(inner),
            Schema::Union(options) => { let (id, t) = &options[self.rng.below(options.len() as u64) as usize]; Value::Selected(*id, Box::new(self.value(t))) }
            Schema::CompatibleUnion(options) => { let (id, t) = &options[0]; Value::CompatibleSelected(*id, Box::new(self.value(t))) }
            _ => unreachable!(),
        }
    }
}

/// Each node's hash is that of its children, as far down as there are any, and its branch shows it under the root.
fn sound(tree: &crate::Node, root: Root, i: u64, left: u32) -> bool {
    let here = tree.get(i).unwrap();
    if i > 1 && !tree.prove(i).unwrap().verify(i, root) { return false; }
    if left == 0 { return true; }
    match (tree.get(2 * i), tree.get(2 * i + 1)) {
        (Some(l), Some(r)) => pair(l, r) == here && sound(tree, root, 2 * i, left - 1) && sound(tree, root, 2 * i + 1, left - 1),
        (None, None) => true,
        _ => false,
    }
}

#[test]
fn trees_have_the_roots_of_their_values() {
    let mut drawn = 0;
    for seed in 1..=3000u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        let on = std::array::from_fn(|_| rng.below(1000) < 500);
        let mut g = Gen { rng, on };
        let features: Vec<_> = FEATURES.iter().zip(on).filter(|f| f.1).map(|f| f.0).collect();
        let schema = g.schema(4);
        // A draw may be no legal schema, such as a union of incompatible options.
        if schema.prepare().is_err() { continue; }
        let value = g.value(&schema);
        let tree = schema.tree(&value).unwrap_or_else(|e| panic!("seed {seed} {features:?}: {e:?}"));
        // `hash_tree_root_with` hashes as it walks the value and keeps no table.
        let root = schema.hash_tree_root_with(&value, &Sha256).unwrap();
        assert!(tree.root() == root && tree.root_with(&Sha256) == root, "seed {seed} {features:?}: root");
        assert!(sound(&tree, root, 1, 9), "seed {seed} {features:?}: a node");
        drawn += 1;
    }
    assert!(drawn > 2000, "{drawn}");
}

#[test]
fn a_tree_refuses_what_encode_does() {
    let schema = Schema::List(Box::new(Schema::Container(vec![Schema::Uint8, Schema::ByteList(2)])), 2);
    let item = |n: usize| Value::Sequence(vec![Value::Uint8(1), Value::Bytes(vec![7; n])]);
    assert!(schema.tree(&Value::Sequence(vec![item(2), item(0)])).is_ok());
    for bad in [Value::Sequence(vec![item(3)]), Value::Sequence(vec![item(1), item(1), item(1)]), Value::Uint8(1)] {
        assert_eq!(schema.tree(&bad).err(), schema.encode(&bad).err());
    }
    assert!(Schema::Vector(Box::new(Schema::Uint8), 0).tree(&Value::Sequence(vec![])).is_err());
}

/// A sink that remembers the longest piece.
struct Pieces(Vec<u8>, usize);

impl Sink for Pieces {
    fn put(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
        self.1 = self.1.max(bytes.len());
    }
}

#[test]
fn packed_records_through_streams() {
    let schema = Schema::Container(vec![
        Schema::Uint32,
        Schema::List(Box::new(Schema::ByteList(1 << 30)), 1 << 20),
        Schema::ByteVector(70_000),
        Schema::List(Box::new(Schema::Uint64), 1 << 30),
    ]);
    let value = Value::Sequence(vec![
        Value::Uint32(9),
        Value::Sequence((0..9_000).map(|i| Value::Bytes(vec![i as u8; i % 40])).chain([Value::Bytes(vec![3; 200_000])]).collect()),
        Value::Bytes((0..70_000).map(|i| i as u8).collect()),
        Value::Sequence((0..30_000).map(Value::Uint64).collect()),
    ]);
    let wire = schema.encode(&value).unwrap();
    let mut long = wire.clone();
    long.extend_from_slice(b"rest");
    let mut source = &long[..];
    let record = schema.unpack_from(&mut source, wire.len()).unwrap();
    assert!(source == b"rest" && record.encode() == wire);
    assert_eq!(record.hash_tree_root(), schema.hash_tree_root(&value).unwrap());
    let mut sink = Pieces(b"before".to_vec(), 0);
    record.write_to(&mut sink);
    assert!(sink.0[..6] == *b"before" && sink.0[6..] == wire[..]);
    // One field's bytes go past the buffer; the rest goes in pieces.
    assert_eq!(sink.1, 240_000);
    // A source that ends early, one byte too few, and a broken offset.
    assert_eq!(schema.unpack_from(&mut &wire[..wire.len() - 1], wire.len()).err(), Some(Error::Length));
    assert!(schema.unpack_from(&mut &wire[..], wire.len() - 1).is_err());
    let mut bad = wire.clone();
    bad[4] ^= 1;
    assert!(schema.unpack_from(&mut &bad[..], wire.len()).is_err());
    let _ = <&[u8] as Source>::fetch(&mut &wire[..], 0, &mut Vec::new());
}
