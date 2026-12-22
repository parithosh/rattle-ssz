//! rattle-ssz's lists that keep their hashes, as fields of a client's types. `rattle_ssz::cached` has their limits in
//! the value; here the type has them. A clone shares its items and hashes with the original.
//!
//! The items are rattle-ssz's `Item`s: `u8`, `u64`, `bool`, `[u8; 32]`, its own records such as `Validator`, and what a
//! client implements it for. `tree_hash_root` uses the hashes that are kept but has only `&self`, so it can't keep more:
//! call `hash_tree_root`, which can, before taking the root of the whole value.

use crate::{Decode, DecodeError, Encode, Hash256, Hasher, Node, PackedEncoding, TreeHash, TreeHashType};
use rattle_ssz::cached::{self, Item};
use rattle_ssz::Error;
use std::ops::Deref;

macro_rules! list {
    ($(#[$doc:meta])* $name:ident, $kind:ident, $fixed:expr) => {
        $(#[$doc])*
        #[derive(Clone)]
        pub struct $name<T: Item, const N: usize>(cached::$name<T>);

        impl<T: Item, const N: usize> Deref for $name<T, N> {
            type Target = cached::$name<T>;
            fn deref(&self) -> &Self::Target { &self.0 }
        }
        // No `DerefMut`: it would let a list with another limit take this one's place.
        impl<T: Item, const N: usize> $name<T, N> {
            /// Lends one item for writing. The hashes above it are forgotten, whether or not it changes.
            pub fn get_mut(&mut self, i: usize) -> Option<&mut T> { self.0.get_mut(i) }
            /// Writes one item, if it is there. A write of an equal item forgets no hash.
            pub fn set(&mut self, i: usize, x: T) -> Result<(), Error> { self.0.set(i, x) }
            /// Replaces every item. What didn't change stays shared, with its hashes.
            pub fn assign(&mut self, items: &[T]) -> Result<(), Error> { self.0.assign(items) }
            /// The root, after which every hash is kept: the next root costs only what changed.
            pub fn hash_tree_root(&mut self) -> Hash256 { Hash256::from(self.0.hash_tree_root()) }
        }
        impl<T: Item, const N: usize> Encode for $name<T, N> {
            fn is_ssz_fixed_len() -> bool { $fixed }
            fn ssz_fixed_len() -> usize { if $fixed { N * T::width() } else { crate::BYTES_PER_LENGTH_OFFSET } }
            fn ssz_bytes_len(&self) -> usize { self.0.len() * T::width() }
            fn ssz_append(&self, buf: &mut Vec<u8>) {
                buf.extend_from_slice(&self.0.ssz_encode().unwrap_or_else(|e| panic!("this list has no encoding: {e}")))
            }
        }
        impl<T: Item, const N: usize> Decode for $name<T, N> {
            fn is_ssz_fixed_len() -> bool { $fixed }
            fn ssz_fixed_len() -> usize { <Self as Encode>::ssz_fixed_len() }
            fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
                cached::$name::ssz_decode(bytes, N).map($name).map_err(crate::decode::invalid)
            }
        }
        impl<T: Item, const N: usize> TreeHash for $name<T, N> {
            fn tree_hash_type() -> TreeHashType { TreeHashType::$kind }
            fn tree_hash_packed_encoding(&self) -> PackedEncoding { unreachable!("a list is never packed") }
            fn tree_hash_packing_factor() -> usize { unreachable!("a list is never packed") }
            fn tree_hash_root(&self) -> Hash256 { Hash256::from(self.0.root()) }
            fn tree_hash_node(&self, h: &mut Hasher) -> Node { h.leaf(self.0.root()) }
        }
    };
}
list!(
    /// A list of at most `N` items.
    List, List, false
);
list!(
    /// A vector of `N` items.
    Vector, Vector, true
);
list!(
    /// A progressive list (EIP-7916) of at most `N` items.
    ProgressiveList, List, false
);

impl<T: Item, const N: usize> List<T, N> {
    pub fn new() -> Self { List(cached::List::new(N)) }
    /// Adds an item at the end, unless the list is full.
    pub fn push(&mut self, x: T) -> Result<(), Error> { self.0.push(x) }
    pub fn from_slice(items: &[T]) -> Result<Self, Error> { cached::List::from_slice(items, N).map(List) }
}
impl<T: Item, const N: usize> Vector<T, N> {
    pub fn from_slice(items: &[T]) -> Result<Self, Error> {
        if items.len() != N { return Err(Error::Length); }
        cached::Vector::from_slice(items).map(Vector)
    }
}
impl<T: Item, const N: usize> ProgressiveList<T, N> {
    pub fn new() -> Self { ProgressiveList(cached::ProgressiveList::new(N)) }
    /// Adds an item at the end, unless the list is full.
    pub fn push(&mut self, x: T) -> Result<(), Error> { self.0.push(x) }
    pub fn from_slice(items: &[T]) -> Result<Self, Error> { cached::ProgressiveList::from_slice(items, N).map(ProgressiveList) }
}
impl<T: Item, const N: usize> Default for List<T, N> {
    fn default() -> Self { Self::new() }
}
impl<T: Item, const N: usize> Default for ProgressiveList<T, N> {
    fn default() -> Self { Self::new() }
}
