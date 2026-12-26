use crate::{Bitfield, Fixed, MAX_UNION_SELECTOR, Progressive, Variable};
use alloy_primitives::{Address, B256, Bloom, FixedBytes, U128, U256};
use rattle_ssz::Schema;
use rattle_ssz::glue::{self, Hasher, Node};
use smallvec::SmallVec;
use std::fmt;
use std::sync::Arc;
use typenum::Unsigned;

pub const BYTES_PER_CHUNK: usize = 32;
pub const HASHSIZE: usize = 32;
pub const SMALLVEC_SIZE: usize = 32;

pub type Hash256 = B256;
pub type PackedEncoding = SmallVec<[u8; SMALLVEC_SIZE]>;

/// What decides how a list hashes its items: basic ones are packed into chunks.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum TreeHashType {
    Basic,
    Vector,
    List,
    Container,
}

/// A type with a hash tree root.
pub trait TreeHash {
    fn tree_hash_type() -> TreeHashType;

    /// The bytes that a basic value takes in a chunk it shares.
    fn tree_hash_packed_encoding(&self) -> PackedEncoding;

    /// How many basic values share a chunk.
    fn tree_hash_packing_factor() -> usize;

    fn tree_hash_root(&self) -> Hash256;

    /// The root as a node of a larger tree, whose pairs are then hashed together. Derived types and lists give their whole
    /// tree here. The default is right for any type, but hashes it on its own.
    fn tree_hash_node(&self, hasher: &mut Hasher) -> Node { hasher.leaf(self.tree_hash_root().0) }

    /// The type's schema, if its encoding holds its values as the schema has them. Only for speed: lists that keep
    /// their hashes then hash a run of records together. The default knows the basic types, and derived containers
    /// know theirs. A byte vector with a trait written by hand can say `Some(Schema::ByteVector(n))`; a wrong schema
    /// gives wrong roots.
    fn tree_hash_schema() -> Option<Schema> {
        if Self::tree_hash_type() != TreeHashType::Basic { return None; }
        match Self::tree_hash_packing_factor() {
            32 => Some(Schema::Uint8),
            16 => Some(Schema::Uint16),
            8 => Some(Schema::Uint32),
            4 => Some(Schema::Uint64),
            2 => Some(Schema::Uint128),
            1 => Some(Schema::Uint256),
            _ => None,
        }
    }

    /// Appends basic values as they share chunks. For bytes this is one copy.
    #[doc(hidden)]
    fn tree_hash_pack(items: &[Self], out: &mut Vec<u8>) where Self: Sized {
        for x in items { out.extend_from_slice(&x.tree_hash_packed_encoding()); }
    }
}

/// A field's schema for the derive macro: `T`'s, or none where a field only reaches `TreeHash` through `Deref`, since its
/// own encoding may differ from what it hashes as. A method of the type comes before one of the trait `NoSchema`.
#[doc(hidden)]
pub struct SchemaOf<T: ?Sized>(pub std::marker::PhantomData<T>);

impl<T: TreeHash> SchemaOf<T> {
    pub fn schema(self) -> Option<Schema> { T::tree_hash_schema() }
}

#[doc(hidden)]
pub trait NoSchema {
    fn schema(&self) -> Option<Schema> { None }
}

impl<T: ?Sized> NoSchema for SchemaOf<T> {}

/// The root of a tree that `node` plans. `size` is about how many bytes the value has.
#[inline]
pub fn hash_root(size: usize, node: impl FnOnce(&mut Hasher) -> Node) -> Hash256 {
    let mut hasher = Hasher::new(size);
    let node = node(&mut hasher);
    FixedBytes(hasher.finish(node))
}

/// Basic values as chunks have them.
pub fn packed<T: TreeHash>(items: &[T]) -> Vec<u8> {
    let mut out = Vec::with_capacity(BYTES_PER_CHUNK / T::tree_hash_packing_factor() * items.len());
    T::tree_hash_pack(items, &mut out);
    out
}

/// A vector's items, under the tree for `limit` of them.
pub fn vector_node<T: TreeHash>(items: &[T], limit: usize, h: &mut Hasher) -> Node {
    if T::tree_hash_type() == TreeHashType::Basic {
        return h.bytes(&packed(items), limit.div_ceil(T::tree_hash_packing_factor()));
    }
    let nodes = h.nodes(items.iter(), |x, h| x.tree_hash_node(h));
    h.merkleize(&nodes, limit)
}

/// A list's items, under the tree for `limit` of them, and its length.
pub fn list_node<T: TreeHash>(items: &[T], limit: usize, h: &mut Hasher) -> Node {
    let node = vector_node(items, limit, h);
    h.mix_in_length(node, items.len())
}

/// A progressive list's items, and its length.
pub fn progressive_list_node<T: TreeHash>(items: &[T], h: &mut Hasher) -> Node {
    let node = if T::tree_hash_type() == TreeHashType::Basic {
        h.progressive_bytes(&packed(items))
    } else {
        let nodes = h.nodes(items.iter(), |x, h| x.tree_hash_node(h));
        h.progressive(&nodes)
    };
    h.mix_in_length(node, items.len())
}

/// The root of `bytes` in chunks, under the tree for `minimum_leaf_count` of them.
pub fn merkle_root(bytes: &[u8], minimum_leaf_count: usize) -> Hash256 {
    if bytes.len() <= 32 && minimum_leaf_count <= 1 { return B256::right_padding_from(bytes); }
    if bytes.len() <= 64 && minimum_leaf_count <= 2 {
        let (l, r) = bytes.split_at(bytes.len().min(32));
        return FixedBytes(glue::pair(B256::right_padding_from(l).0, B256::right_padding_from(r).0));
    }
    hash_root(bytes.len(), |h| h.bytes(bytes, minimum_leaf_count))
}

/// `merkle_root`, by the name of `tree_hash`'s other function for it.
pub fn merkleize_padded(bytes: &[u8], min_leaves: usize) -> Hash256 { merkle_root(bytes, min_leaves) }

pub fn mix_in_length(root: &Hash256, length: usize) -> Hash256 {
    FixedBytes(glue::pair(root.0, B256::right_padding_from(&(length as u64).to_le_bytes()).0))
}

/// `None` if there is no such selector.
pub fn mix_in_selector(root: &Hash256, selector: u8) -> Option<Hash256> {
    (selector <= MAX_UNION_SELECTOR).then(|| FixedBytes(glue::pair(root.0, B256::right_padding_from(&[selector]).0)))
}

pub fn mix_in_active_fields(root: &Hash256, active_fields: [u8; BYTES_PER_CHUNK]) -> Hash256 {
    FixedBytes(glue::pair(root.0, active_fields))
}

/// The root of a bit field's bytes, under the tree for `N` bits.
pub fn bitfield_bytes_tree_hash_root<N: Unsigned>(bytes: &[u8]) -> Hash256 { merkle_root(bytes, N::to_usize().div_ceil(256)) }

/// Too many leaves for a `MerkleHasher`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    MaximumLeavesExceeded { max_leaves: usize },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Error::MaximumLeavesExceeded { max_leaves } = self;
        write!(f, "more leaves than the {max_leaves} that the tree has")
    }
}

impl std::error::Error for Error {}

/// Hashes bytes that come in pieces, for roots written by hand.
pub struct MerkleHasher {
    bytes: Vec<u8>,
    max_leaves: usize,
}

impl MerkleHasher {
    /// Room for `num_leaves` chunks, or the next power of two.
    pub fn with_leaves(num_leaves: usize) -> Self { MerkleHasher { bytes: Vec::new(), max_leaves: num_leaves.next_power_of_two() } }

    pub fn write(&mut self, bytes: &[u8]) -> Result<(), Error> {
        if (self.bytes.len() + bytes.len()).div_ceil(32) > self.max_leaves {
            return Err(Error::MaximumLeavesExceeded { max_leaves: self.max_leaves });
        }
        self.bytes.extend_from_slice(bytes);
        Ok(())
    }

    /// The root, with zeros for what was not written.
    pub fn finish(self) -> Result<Hash256, Error> { Ok(merkle_root(&self.bytes, self.max_leaves)) }
}

/// The same for EIP-7916's trees, which have no limit.
#[derive(Default)]
pub struct ProgressiveMerkleHasher {
    bytes: Vec<u8>,
}

impl ProgressiveMerkleHasher {
    pub fn new() -> Self { Self::default() }

    pub fn write(&mut self, bytes: &[u8]) -> Result<(), Error> {
        self.bytes.extend_from_slice(bytes);
        Ok(())
    }

    pub fn finish(self) -> Result<Hash256, Error> { Ok(hash_root(self.bytes.len(), |h| h.progressive_bytes(&self.bytes))) }
}

macro_rules! basic {
    ($($t:ty, $per:expr, |$x:ident| $bytes:expr;)*) => {$(
        impl TreeHash for $t {
            fn tree_hash_type() -> TreeHashType { TreeHashType::Basic }
            #[inline]
            fn tree_hash_packed_encoding(&self) -> PackedEncoding { let $x = self; PackedEncoding::from_slice(&$bytes) }
            fn tree_hash_packing_factor() -> usize { $per }
            #[inline]
            fn tree_hash_root(&self) -> Hash256 { let $x = self; B256::right_padding_from(&$bytes) }
            #[inline]
            fn tree_hash_pack(items: &[Self], out: &mut Vec<u8>) { for $x in items { out.extend_from_slice(&$bytes); } }
        }
    )*};
}
basic! {
    u16, 16, |x| x.to_le_bytes();
    u32, 8, |x| x.to_le_bytes();
    u64, 4, |x| x.to_le_bytes();
    u128, 2, |x| x.to_le_bytes();
    usize, 4, |x| (*x as u64).to_le_bytes();
    bool, 32, |x| [*x as u8];
    U128, 2, |x| x.to_le_bytes::<16>();
    U256, 1, |x| x.to_le_bytes::<32>();
}

impl TreeHash for u8 {
    fn tree_hash_type() -> TreeHashType { TreeHashType::Basic }
    fn tree_hash_packed_encoding(&self) -> PackedEncoding { PackedEncoding::from_slice(&[*self]) }
    fn tree_hash_packing_factor() -> usize { 32 }
    fn tree_hash_root(&self) -> Hash256 { B256::right_padding_from(&[*self]) }
    fn tree_hash_pack(items: &[u8], out: &mut Vec<u8>) { out.extend_from_slice(items); }
}

/// What every type but a basic one says of packing.
macro_rules! not_packed {
    ($kind:ident) => {
        fn tree_hash_type() -> TreeHashType { TreeHashType::$kind }
        fn tree_hash_packed_encoding(&self) -> PackedEncoding { unreachable!("only basic types are packed") }
        fn tree_hash_packing_factor() -> usize { unreachable!("only basic types are packed") }
    };
}

macro_rules! byte_vectors {
    ($(($($g:tt)*) $t:ty, $n:expr, |$x:ident| $bytes:expr;)*) => {$(
        impl<$($g)*> TreeHash for $t {
            not_packed!(Vector);
            #[inline]
            fn tree_hash_root(&self) -> Hash256 { let $x = self; merkle_root($bytes, $n.div_ceil(32)) }
            #[inline]
            fn tree_hash_node(&self, h: &mut Hasher) -> Node { let $x = self; h.bytes($bytes, $n.div_ceil(32)) }
            fn tree_hash_schema() -> Option<Schema> { Some(Schema::ByteVector($n)) }
        }
    )*};
}
byte_vectors! {
    (const N: usize) [u8; N], N, |x| x;
    (const N: usize) FixedBytes<N>, N, |x| x.as_slice();
    () Address, 20usize, |x| x.as_slice();
    () Bloom, 256usize, |x| x.as_slice();
}

macro_rules! through {
    ($($t:ty),*) => {$(
        impl<T: TreeHash> TreeHash for $t {
            fn tree_hash_type() -> TreeHashType { T::tree_hash_type() }
            fn tree_hash_packed_encoding(&self) -> PackedEncoding { T::tree_hash_packed_encoding(self) }
            fn tree_hash_packing_factor() -> usize { T::tree_hash_packing_factor() }
            fn tree_hash_root(&self) -> Hash256 { T::tree_hash_root(self) }
            fn tree_hash_node(&self, h: &mut Hasher) -> Node { T::tree_hash_node(self, h) }
            fn tree_hash_schema() -> Option<Schema> { T::tree_hash_schema() }
        }
    )*};
}
through!(Arc<T>, &T);

impl<N: Unsigned + Clone> TreeHash for Bitfield<Variable<N>> {
    not_packed!(List);
    fn tree_hash_root(&self) -> Hash256 { mix_in_length(&bitfield_bytes_tree_hash_root::<N>(self.as_slice()), self.len()) }
    fn tree_hash_node(&self, h: &mut Hasher) -> Node {
        let node = h.bytes(self.as_slice(), N::to_usize().div_ceil(256));
        h.mix_in_length(node, self.len())
    }
}

impl<N: Unsigned + Clone> TreeHash for Bitfield<Fixed<N>> {
    not_packed!(Vector);
    fn tree_hash_root(&self) -> Hash256 { bitfield_bytes_tree_hash_root::<N>(self.as_slice()) }
    fn tree_hash_node(&self, h: &mut Hasher) -> Node { h.bytes(self.as_slice(), N::to_usize().div_ceil(256)) }
}

impl TreeHash for Bitfield<Progressive> {
    not_packed!(List);
    fn tree_hash_root(&self) -> Hash256 { hash_root(self.as_slice().len(), |h| self.tree_hash_node(h)) }
    fn tree_hash_node(&self, h: &mut Hasher) -> Node {
        progressive_bits(self.as_slice(), self.len(), h)
    }
}

/// The node of a progressive bit list of `len` bits in these bytes.
pub(crate) fn progressive_bits(bytes: &[u8], len: usize, h: &mut Hasher) -> Node {
    // An empty one still holds a byte.
    let node = h.progressive_bytes(if len == 0 { &[] } else { bytes });
    h.mix_in_length(node, len)
}
