//! EIP-7916's `ProgressiveBitList` with a limit, as the consensus specs declare them: Gloas's `AggregationBits` and
//! `CellsBitList`. The limit doesn't change the encoding or the root. It changes which bytes are valid.

use super::BitList;
use crate::{Decode, DecodeError, Encode, Hash256, Hasher, Node, PackedEncoding, TreeHash, TreeHashType, hash_root};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::ops::{Deref, DerefMut};
use typenum::Unsigned;

/// A progressive bit list of at most `N` bits. It is a `BitList<N>` with another tree, and derefs to one.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct LimitedProgressiveBitList<N: Unsigned + Clone>(pub BitList<N>);

impl<N: Unsigned + Clone> LimitedProgressiveBitList<N> {
    /// `num_bits` bits, all `false`, or an error past the limit.
    pub fn with_capacity(num_bits: usize) -> Result<Self, super::Error> { BitList::with_capacity(num_bits).map(Self) }
}

impl<N: Unsigned + Clone> Deref for LimitedProgressiveBitList<N> {
    type Target = BitList<N>;
    fn deref(&self) -> &BitList<N> { &self.0 }
}

impl<N: Unsigned + Clone> DerefMut for LimitedProgressiveBitList<N> {
    fn deref_mut(&mut self) -> &mut BitList<N> { &mut self.0 }
}

impl<N: Unsigned + Clone> From<BitList<N>> for LimitedProgressiveBitList<N> {
    fn from(bits: BitList<N>) -> Self { Self(bits) }
}

impl<N: Unsigned + Clone> Encode for LimitedProgressiveBitList<N> {
    fn is_ssz_fixed_len() -> bool { false }
    fn ssz_bytes_len(&self) -> usize { self.0.ssz_bytes_len() }
    fn ssz_append(&self, buf: &mut Vec<u8>) { self.0.ssz_append(buf) }
}

impl<N: Unsigned + Clone> Decode for LimitedProgressiveBitList<N> {
    fn is_ssz_fixed_len() -> bool { false }
    fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> { BitList::from_ssz_bytes(bytes).map(Self) }
}

impl<N: Unsigned + Clone> TreeHash for LimitedProgressiveBitList<N> {
    fn tree_hash_type() -> TreeHashType { TreeHashType::List }
    fn tree_hash_packed_encoding(&self) -> PackedEncoding { unreachable!("only basic types are packed") }
    fn tree_hash_packing_factor() -> usize { unreachable!("only basic types are packed") }
    fn tree_hash_root(&self) -> Hash256 { hash_root(self.0.as_slice().len(), |h| self.tree_hash_node(h)) }
    fn tree_hash_node(&self, h: &mut Hasher) -> Node { crate::hash::progressive_bits(self.0.as_slice(), self.0.len(), h) }
}

impl<N: Unsigned + Clone> Serialize for LimitedProgressiveBitList<N> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { self.0.serialize(serializer) }
}

impl<'de, N: Unsigned + Clone> Deserialize<'de> for LimitedProgressiveBitList<N> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> { BitList::deserialize(deserializer).map(Self) }
}

#[cfg(feature = "arbitrary")]
impl<N: 'static + Unsigned + Clone> arbitrary::Arbitrary<'_> for LimitedProgressiveBitList<N> {
    fn arbitrary(u: &mut arbitrary::Unstructured<'_>) -> arbitrary::Result<Self> { BitList::arbitrary(u).map(Self) }
}
