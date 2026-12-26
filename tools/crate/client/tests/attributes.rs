//! What each attribute of the derive macros does, with expected bytes and roots worked out by hand.

extern crate rattle_ssz_client as ssz;
extern crate rattle_ssz_client as tree_hash;
use ssz::{DecodeError, Encode as _, Decode as _, Hash256, TreeHash as _, mix_in_active_fields, mix_in_selector};
use ssz_derive::{Decode, Encode, TreeHash};

fn both<T: ssz::Encode + ssz::Decode + PartialEq + std::fmt::Debug>(value: T, bytes: &[u8]) {
    assert_eq!(value.as_ssz_bytes(), bytes);
    assert_eq!(value.ssz_bytes_len(), bytes.len());
    assert_eq!(T::from_ssz_bytes(bytes).unwrap(), value);
}

fn chunk(n: u64) -> Hash256 { Hash256::right_padding_from(&n.to_le_bytes()) }
fn pair(a: Hash256, b: Hash256) -> Hash256 { ssz::merkle_root(&[a.0, b.0].concat(), 2) }

#[derive(Debug, Clone, PartialEq, Encode, Decode, TreeHash)]
struct Point { x: u64, y: u16 }

#[derive(Debug, Clone, PartialEq, Encode, Decode, TreeHash)]
struct Mixed<T: ssz::Encode + ssz::Decode + tree_hash::TreeHash> {
    a: u16,
    #[ssz(skip_serializing, skip_deserializing)]
    #[tree_hash(skip_hashing)]
    cache: Option<String>,
    point: T,
}

#[derive(Debug, PartialEq, Encode, Decode)]
struct Lists { a: Vec<u8>, b: u8, c: Vec<Vec<u8>> }

#[test]
fn containers() {
    both(Point { x: 1, y: 2 }, &[1, 0, 0, 0, 0, 0, 0, 0, 2, 0]);
    let m = Mixed { a: 7, cache: None, point: Point { x: 1, y: 2 } };
    both(m.clone(), &[7, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0]);
    // A skipped field changes neither the bytes nor the root.
    let cached = Mixed { cache: Some("kept".into()), ..m.clone() };
    assert_eq!(cached.as_ssz_bytes(), m.as_ssz_bytes());
    assert_eq!(cached.tree_hash_root(), pair(chunk(7), pair(chunk(1), chunk(2))));
    let lists = Lists { a: vec![5, 6], b: 9, c: vec![vec![], vec![1]] };
    both(lists, &[9, 0, 0, 0, 9, 11, 0, 0, 0, 5, 6, 8, 0, 0, 0, 8, 0, 0, 0, 1]);
}

#[test]
fn an_encoding_appends() {
    let mut buf = vec![0xff; 3];
    Lists { a: vec![5], b: 9, c: vec![] }.ssz_append(&mut buf);
    assert_eq!(buf, [0xff, 0xff, 0xff, 9, 0, 0, 0, 9, 10, 0, 0, 0, 5]);
}

#[derive(Debug, PartialEq, Encode, Decode)]
#[ssz(struct_behaviour = "transparent")]
struct Wrapped { inner: Vec<u8>, #[ssz(skip_serializing, skip_deserializing)] note: u8 }

#[derive(Debug, PartialEq, Encode, Decode)]
#[ssz(struct_behaviour = "transparent")]
struct New(#[ssz(skip_serializing, skip_deserializing)] u8, u64);

#[test]
fn transparent_structs() {
    both(Wrapped { inner: vec![1, 2], note: 0 }, &[1, 2]);
    both(New(0, 3), &[3, 0, 0, 0, 0, 0, 0, 0]);
    assert!(<New as ssz::Encode>::is_ssz_fixed_len() && !<Wrapped as ssz::Encode>::is_ssz_fixed_len());
}

#[derive(Debug, PartialEq, Encode, Decode, TreeHash)]
#[ssz(enum_behaviour = "union")]
#[tree_hash(enum_behaviour = "union")]
enum Union { A(Point), B(u8) }

#[derive(Debug, PartialEq, Encode, Decode, TreeHash)]
#[ssz(enum_behaviour = "compatible_union")]
#[tree_hash(enum_behaviour = "compatible_union")]
enum Compatible {
    #[ssz(selector = "4")]
    A(Point),
    #[tree_hash(selector = "2")]
    B(Point),
}

#[derive(Debug, PartialEq, Encode, Decode)]
#[ssz(enum_behaviour = "tag")]
enum Tag { X, Y }

#[derive(Debug, PartialEq, Encode, Decode, TreeHash)]
struct Fork1 { a: u64, #[ssz(with = "swapped")] #[tree_hash(skip_hashing)] list: Vec<u8> }
#[derive(Debug, PartialEq, Encode, Decode, TreeHash)]
struct Fork2 { a: u64, b: u64, #[tree_hash(skip_hashing)] list: Vec<u8> }

#[derive(Debug, PartialEq, Encode, Decode, TreeHash)]
#[ssz(enum_behaviour = "transparent")]
#[tree_hash(enum_behaviour = "transparent")]
enum Forked { One(Fork1), Two(Fork2) }

/// A codec for one field, as `ssz(with = …)` has it: the bytes backwards.
mod swapped {
    pub mod encode {
        pub fn is_ssz_fixed_len() -> bool { false }
        pub fn ssz_fixed_len() -> usize { 4 }
        pub fn ssz_bytes_len(x: &[u8]) -> usize { x.len() }
        pub fn ssz_append(x: &[u8], buf: &mut Vec<u8>) { buf.extend(x.iter().rev()) }
    }
    pub mod decode {
        pub fn is_ssz_fixed_len() -> bool { false }
        pub fn ssz_fixed_len() -> usize { 4 }
        pub fn from_ssz_bytes(b: &[u8]) -> Result<Vec<u8>, ssz::DecodeError> { Ok(b.iter().rev().copied().collect()) }
    }
}

#[test]
fn enums() {
    let p = || Point { x: 1, y: 2 };
    let root = p().tree_hash_root();
    both(Union::A(p()), &[0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0]);
    both(Union::B(9), &[1, 9]);
    assert_eq!(Union::A(p()).tree_hash_root(), mix_in_selector(&root, 0).unwrap());
    assert_eq!(Union::B(9).tree_hash_root(), mix_in_selector(&chunk(9), 1).unwrap());
    assert_eq!(Union::from_ssz_bytes(&[2, 9]), Err(DecodeError::UnionSelectorInvalid(2)));
    assert_eq!(Union::from_ssz_bytes(&[]), Err(DecodeError::OutOfBoundsByte { i: 0 }));
    both(Compatible::B(p()), &[2, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0]);
    assert_eq!(Compatible::A(p()).tree_hash_root(), mix_in_selector(&root, 4).unwrap());
    assert_eq!(Compatible::from_ssz_bytes(&[0]), Err(DecodeError::UnionSelectorInvalid(0)));
    both(Tag::Y, &[1]);
    assert_eq!(Tag::from_ssz_bytes(&[2]), Err(DecodeError::UnionSelectorInvalid(2)));
    assert!(Tag::from_ssz_bytes(&[1, 1]).is_err());
    // The first variant that accepts the bytes.
    both(Forked::One(Fork1 { a: 3, list: vec![1, 2] }), &[3, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 2, 1]);
    both(Forked::Two(Fork2 { a: 3, b: 4, list: vec![1, 2] }), &[3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0, 1, 2]);
    assert_eq!(Forked::Two(Fork2 { a: 3, b: 4, list: vec![] }).tree_hash_root(), pair(chunk(3), chunk(4)));
    assert_eq!(Forked::from_ssz_bytes(&[1]), Err(DecodeError::NoMatchingVariant));
}

#[derive(TreeHash)]
#[tree_hash(struct_behaviour = "progressive_container", active_fields(1, 0, 1))]
struct Sparse { a: u64, c: u64 }

#[test]
fn progressive_containers() {
    // EIP-7916's tree: one leaf, then a subtree of four, then zero.
    let zero = Hash256::ZERO;
    let four = pair(pair(zero, chunk(5)), pair(zero, zero));
    let root = pair(chunk(3), pair(four, zero));
    let mut active = [0; 32];
    active[0] = 0b101;
    assert_eq!(Sparse { a: 3, c: 5 }.tree_hash_root(), mix_in_active_fields(&root, active));
}

/// The limit decides which bytes are valid, and nothing else.
#[test]
fn a_progressive_bit_list_has_its_limit() {
    type Limited = ssz::LimitedProgressiveBitList<typenum::U300>;
    for n in [0, 1, 255, 256, 257, 299, 300] {
        let mut free = ssz::ProgressiveBitList::with_capacity(n);
        for i in (0..n).step_by(3) { free.set(i, true).unwrap(); }
        let limited = Limited::from_ssz_bytes(&free.as_ssz_bytes()).unwrap();
        assert_eq!(limited.len(), n);
        assert_eq!(limited.as_ssz_bytes(), free.as_ssz_bytes());
        assert_eq!(limited.tree_hash_root(), free.tree_hash_root());
    }
    assert!(Limited::from_ssz_bytes(&ssz::ProgressiveBitList::with_capacity(301).as_ssz_bytes()).is_err());
    assert!(Limited::with_capacity(301).is_err());
}

/// Hashes as a u64 through `Deref`, and encodes as four bytes, most significant first.
#[derive(Debug, Clone, PartialEq)]
struct Index(u64);
impl std::ops::Deref for Index {
    type Target = u64;
    fn deref(&self) -> &u64 { &self.0 }
}
impl ssz::Encode for Index {
    fn is_ssz_fixed_len() -> bool { true }
    fn ssz_fixed_len() -> usize { 4 }
    fn ssz_bytes_len(&self) -> usize { 4 }
    fn ssz_append(&self, buf: &mut Vec<u8>) { buf.extend((self.0 as u32).to_be_bytes()) }
}

#[derive(TreeHash, Encode, Clone, PartialEq, Debug)]
struct Duty { slot: u64, index: Index }
#[derive(TreeHash)]
struct Boxed { slot: u64, duty: Box<Duty> }
#[derive(TreeHash)]
#[tree_hash(struct_behaviour = "progressive_container", active_fields(1))]
struct Progressive { index: Index }
#[derive(TreeHash)]
#[tree_hash(enum_behaviour = "union")]
enum Choice { Boxed(Box<Duty>) }

#[test]
fn fields_hash_through_deref() {
    let duty = Duty { slot: 1, index: Index(5) };
    let root = pair(chunk(1), chunk(5));
    assert_eq!(duty.tree_hash_root(), root);
    assert_eq!(Boxed { slot: 2, duty: Box::new(duty.clone()) }.tree_hash_root(), pair(chunk(2), root));
    assert_eq!(Progressive { index: Index(5) }.tree_hash_root(), mix_in_active_fields(&pair(chunk(5), chunk(0)), chunk(1).0));
    assert_eq!(Choice::Boxed(Box::new(duty)).tree_hash_root(), mix_in_selector(&root, 0).unwrap());
    // Its encoding isn't what it hashes as, so no list may hash it from its bytes.
    assert!(<Duty as ssz::TreeHash>::tree_hash_schema().is_none());
    assert!(<Point as ssz::TreeHash>::tree_hash_schema().is_some());
}

#[test]
fn errors_say_what_is_wrong() {
    let e = |bytes: &[u8]| Lists::from_ssz_bytes(bytes).unwrap_err();
    assert_eq!(e(&[9, 0]), DecodeError::InvalidLengthPrefix { len: 2, expected: 4 });
    assert_eq!(e(&[4, 0, 0, 0]), DecodeError::InvalidByteLength { len: 4, expected: 5 });
    assert_eq!(e(&[8, 0, 0, 0, 9, 9, 0, 0, 0]), DecodeError::OffsetIntoFixedPortion(8));
    assert_eq!(e(&[10, 0, 0, 0, 9, 10, 0, 0, 0, 1]), DecodeError::OffsetSkipsVariableBytes(10));
    assert_eq!(e(&[10, 0, 0, 0, 9, 9, 0, 0, 0, 1]), DecodeError::OffsetsAreDecreasing(9));
    assert_eq!(e(&[9, 0, 0, 0, 9, 99, 0, 0, 0]), DecodeError::OffsetOutOfBounds(99));
    assert_eq!(Point::from_ssz_bytes(&[1; 11]).unwrap_err(), DecodeError::InvalidByteLength { len: 11, expected: 10 });
    assert_eq!(Vec::<u16>::from_ssz_bytes(&[1; 3]).unwrap_err(), DecodeError::InvalidByteLength { len: 1, expected: 2 });
    let boxed: Box<dyn std::error::Error + Send + Sync> = Box::new(e(&[9, 0, 0, 0, 9, 99, 0, 0, 0]).clone());
    assert_eq!(boxed.to_string(), "offset 99 is out of bounds");
}
