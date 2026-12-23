//! rattle-ssz's lists that keep their hashes, as fields of a client's types. `rattle_ssz::cached` has their limits in
//! the value; here the type has them. A clone shares its items and hashes with the original.
//!
//! The items are rattle-ssz's `Item`s: `u8`, `u64`, `bool`, `[u8; 32]`, and its own records such as `Validator`. For a
//! client's own type of one width, `rattle_ssz_client::list_item!(Validator)` makes it one through its derived traits.
//! For a type of a third crate, which Rust doesn't allow that for, there is `Held`. `tree_hash_root` uses the hashes that are kept but has only `&self`, so it can't keep more:
//! call `hash_tree_root`, which can, before taking the root of the whole value.

use crate::{Decode, DecodeError, Encode, Hash256, Hasher, Node, PackedEncoding, TreeHash, TreeHashType};
use bytemuck::TransparentWrapper;
pub use rattle_ssz::Error as SszError;
use rattle_ssz::cached;
pub use rattle_ssz::cached::Item;
use rattle_ssz::{Error, Schema};
use std::ops::Deref;

/// Makes a client's own types items of cached lists: `list_item!(Validator, Builder)`. Each has a fixed length, and
/// `Encode`, `Decode`, `TreeHash`, `Clone` and `PartialEq`. TRUSTED: that those agree with each other.
#[macro_export]
macro_rules! list_item {
    ($($t:ty),* $(,)?) => {$( $crate::list_item!(@ [] $t, $t, |x| x, |x| x, |items| items); )*};
    // The type, what it holds, and how to go between the two.
    (@ [$($g:tt)*] $t:ty, $inner:ty, |$x:ident| $of:expr, $wrap:expr, |$items:ident| $peel:expr) => {
        impl<$($g)*> $crate::cached::Item for $t {
            fn width() -> usize {
                assert!(<$inner as $crate::Encode>::is_ssz_fixed_len(), "an item of a cached list has a fixed length");
                <$inner as $crate::Encode>::ssz_fixed_len()
            }
            fn basic() -> bool { <$inner as $crate::TreeHash>::tree_hash_type() == $crate::TreeHashType::Basic }
            fn read(bytes: &[u8]) -> Result<Self, $crate::cached::SszError> {
                <$inner as $crate::Decode>::from_ssz_bytes(bytes).map($wrap).map_err(|_| $crate::cached::SszError::Type)
            }
            fn put(&self, out: &mut [u8]) { let $x = self; <$inner as $crate::Encode>::ssz_put($of, out) }
            fn raw($items: &[Self]) -> Option<&[u8]> { <$inner as $crate::Encode>::ssz_raw($peel) }
            fn root(&self) -> [u8; 32] { let $x = self; <$inner as $crate::TreeHash>::tree_hash_root($of).0 }
            fn parts() -> Option<Vec<$crate::Schema>> { $crate::cached::parts::<$inner>() }
            fn copies(items: &[Self]) -> Vec<Self> { items.to_vec() }
            fn same(&self, other: &Self) -> bool { self == other }
            fn valid(&self) {}
        }
    };
}

/// An item of any type that has the traits.
#[derive(Clone, PartialEq, Debug, TransparentWrapper)]
#[repr(transparent)]
pub struct Held<T>(pub T);
list_item!(@ [T: Encode + Decode + TreeHash + Clone + PartialEq] Held<T>, T, |x| &x.0, Held, |items| Held::peel_slice(items));

/// The schemas of a record's fields, if there are a power of two of them and each is a number or bytes: what the proved
/// lists can hash a run of together.
#[doc(hidden)]
pub fn parts<T: Encode + TreeHash>() -> Option<Vec<Schema>> {
    let Some(Schema::Container(fields)) = T::tree_hash_schema() else { return None };
    let mut width = 0;
    for field in &fields {
        width += match field {
            Schema::Uint8 => 1,
            Schema::Uint16 => 2,
            Schema::Uint32 => 4,
            Schema::Uint64 => 8,
            Schema::Uint128 => 16,
            Schema::Uint256 => 32,
            Schema::ByteVector(n) => *n,
            _ => return None,
        };
    }
    assert_eq!(width, T::ssz_fixed_len(), "{}: the schema and the encoding differ", std::any::type_name::<T>());
    fields.len().is_power_of_two().then_some(fields)
}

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
            /// The items in order.
            pub fn iter(&self) -> impl Iterator<Item = &T> {
                let mut at = 0;
                std::iter::from_fn(move || {
                    let run = self.0.run(at);
                    at += run.len();
                    (!run.is_empty()).then_some(run)
                }).flatten()
            }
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
    /// Takes the items without copying them.
    pub fn from_vec(items: Vec<T>) -> Result<Self, Error> { cached::List::from_vec(items, N).map(List) }
    /// Takes the first `n` items off, if there are as many. The tree is built again.
    pub fn pop_front(&mut self, n: usize) -> Result<(), Error> { self.0.pop_front(n) }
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
    /// Takes the items without copying them.
    pub fn from_vec(items: Vec<T>) -> Result<Self, Error> { cached::ProgressiveList::from_vec(items, N).map(ProgressiveList) }
    /// Takes the first `n` items off, if there are as many. The tree is built again.
    pub fn pop_front(&mut self, n: usize) -> Result<(), Error> { self.0.pop_front(n) }
}
impl<T: Item, const N: usize> Default for List<T, N> {
    fn default() -> Self { Self::new() }
}
impl<T: Item, const N: usize> Default for ProgressiveList<T, N> {
    fn default() -> Self { Self::new() }
}
