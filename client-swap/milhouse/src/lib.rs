//! milhouse's interface, as far as Lighthouse uses it, over the lists of rattle-ssz that keep their hashes
//! (`List`, `Vector` and `ProgressiveList` in its `cached` module).
//!
//! A write goes straight into our tree: there is no map of pending updates. `apply_updates`, which Lighthouse calls
//! before it takes a root, finds and keeps the hashes, because our lists can only keep them through `&mut`.
//!
//! `any_list.rs`, `serde.rs` and `context_deserialize.rs` are milhouse's own files, unchanged.

pub mod any_list;
#[cfg(feature = "context_deserialize")]
mod context_deserialize;
pub mod serde;

pub use any_list::{AnyList, AnyListIter, AnyListIterCow, AnyListMut, AnyListRef};
pub use interface_iter::{InterfaceIter, InterfaceIterCow};
/// milhouse itself, for items of variable size, which our lists don't take: phase0's pending attestations.
pub use upstream;
pub use upstream::{Error, UpdateMap, update_map};

pub mod interface_iter {
    pub use crate::{Iter as InterfaceIter, IterCow as InterfaceIterCow};
}
pub mod progressive_list {
    pub use crate::{Iter as ProgressiveListIter, IterCow as ProgressiveListIterCow};
}

use ::serde::{Deserialize, Deserializer, Serialize, Serializer};
use bytemuck::TransparentWrapper;
use rattle_ssz::cached::{self, Item};
use rattle_ssz::{Error as SszError, Root, Schema};
use ssz::{Decode, DecodeError, Encode, TryFromIter};
use std::cell::RefCell;
use std::fmt::{self, Debug};
use std::marker::PhantomData;
use std::ops::Deref;
use tree_hash::{Hash256, PackedEncoding, TreeHash, TreeHashType};
use typenum::Unsigned;
use update_map::MaxMap;
use vec_map::VecMap;

// ---- Items

/// What a list holds. The defaults go through the client's own `ssz` and `tree_hash` traits. Our `Item` can't be
/// implemented for a type of a third crate, such as `Hash256`, so this trait stands between, and `Held` carries it over.
pub trait Value: Encode + Decode + TreeHash + PartialEq + Clone {
    fn read(bytes: &[u8]) -> Result<Self, SszError> {
        // The reason is lost: `Item::read` has our error type.
        Self::from_ssz_bytes(bytes).map_err(|_| SszError::Type)
    }

    fn put(&self, out: &mut [u8]) {
        thread_local!(static BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) });
        BUF.with_borrow_mut(|buf| {
            buf.clear();
            self.ssz_append(buf);
            out.copy_from_slice(buf);
        })
    }

    fn raw(_items: &[Self]) -> Option<&[u8]> {
        None
    }

    fn root(&self) -> Root {
        self.tree_hash_root().0
    }

    fn parts() -> Option<Vec<Schema>> {
        None
    }
}

impl Value for u8 {
    fn raw(items: &[u8]) -> Option<&[u8]> {
        Some(items)
    }
}

impl Value for u64 {
    fn read(bytes: &[u8]) -> Result<u64, SszError> {
        <u64 as Item>::read(bytes)
    }
    fn put(&self, out: &mut [u8]) {
        out.copy_from_slice(&self.to_le_bytes());
    }
    #[cfg(target_endian = "little")]
    fn raw(items: &[u64]) -> Option<&[u8]> {
        Some(bytemuck::cast_slice(items))
    }
}

impl Value for Hash256 {
    fn read(bytes: &[u8]) -> Result<Hash256, SszError> {
        <Root as Item>::read(bytes).map(Hash256::from)
    }
    fn put(&self, out: &mut [u8]) {
        out.copy_from_slice(&self.0);
    }
    fn root(&self) -> Root {
        self.0
    }
}

impl<N: Unsigned> Value for ssz_types::FixedVector<u64, N> {}

/// A `Value` as an `Item`.
#[derive(TransparentWrapper)]
#[repr(transparent)]
struct Held<T>(T);

impl<T: Value> Item for Held<T> {
    fn width() -> usize {
        <T as Encode>::ssz_fixed_len()
    }
    fn basic() -> bool {
        matches!(T::tree_hash_type(), TreeHashType::Basic)
    }
    fn read(bytes: &[u8]) -> Result<Self, SszError> {
        T::read(bytes).map(Held)
    }
    fn put(&self, out: &mut [u8]) {
        self.0.put(out)
    }
    fn raw(items: &[Self]) -> Option<&[u8]> {
        T::raw(Held::peel_slice(items))
    }
    fn root(&self) -> Root {
        self.0.root()
    }
    fn parts() -> Option<Vec<Schema>> {
        T::parts()
    }
    fn copies(items: &[Self]) -> Vec<Self> {
        items.iter().map(|x| Held(x.0.clone())).collect()
    }
    fn same(&self, other: &Self) -> bool {
        self.0 == other.0
    }
    fn valid(&self) {}
}

/// Our three lists where only reading and writing matters.
enum Read<'a, T: Value> {
    List(&'a cached::List<Held<T>>),
    Vector(&'a cached::Vector<Held<T>>),
    ProgressiveList(&'a cached::ProgressiveList<Held<T>>),
}

enum Write<'a, T: Value> {
    List(&'a mut cached::List<Held<T>>),
    Vector(&'a mut cached::Vector<Held<T>>),
    ProgressiveList(&'a mut cached::ProgressiveList<Held<T>>),
}

macro_rules! each {
    ($t:ident, $x:expr, $l:ident => $e:expr) => {
        match $x {
            $t::List($l) => $e,
            $t::Vector($l) => $e,
            $t::ProgressiveList($l) => $e,
        }
    };
}

// ---- Iterators and `Cow`

/// Our lists have no iterator, so each step walks down the tree again.
pub struct Iter<'a, T: Value, U = MaxMap<VecMap<T>>> {
    list: Read<'a, T>,
    index: usize,
    len: usize,
    _u: PhantomData<fn() -> U>,
}

impl<'a, T: Value, U> Iterator for Iter<'a, T, U> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let i = self.index;
        self.index += 1;
        each!(Read, &self.list, l => l.get(i)).map(|x| &x.0)
    }

    fn nth(&mut self, n: usize) -> Option<&'a T> {
        self.index = self.index.saturating_add(n);
        self.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.len.saturating_sub(self.index);
        (left, Some(left))
    }
}

impl<T: Value, U> ExactSizeIterator for Iter<'_, T, U> {}

impl<T: Value, U> Debug for Iter<'_, T, U> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Iter at {} of {}", self.index, self.len)
    }
}

/// A walk that may write. For numbers it takes `to_vec` and gives it back with `assign`, as our documentation advises:
/// `get_mut` costs a walk down the tree for each. Records are read one by one, since few of them change.
pub struct IterCow<'a, T: Value, U = MaxMap<VecMap<T>>> {
    list: Write<'a, T>,
    items: Option<Vec<Held<T>>>,
    written: bool,
    index: usize,
    _u: PhantomData<fn() -> U>,
}

impl<'a, T: Value, U> IterCow<'a, T, U> {
    fn new(list: Write<'a, T>, index: usize) -> Self {
        let items = Held::<T>::basic().then(|| each!(Write, &list, l => l.to_vec()));
        IterCow { list, items, written: false, index, _u: PhantomData }
    }

    pub fn next_cow(&mut self) -> Option<(usize, Cow<'_, T>)> {
        let i = self.index;
        self.index += 1;
        let cow = match &mut self.items {
            Some(items) => Cow::Lent(&mut items.get_mut(i)?.0, Some(&mut self.written)),
            None => match &mut self.list {
                Write::List(l) => Cow::new(Write::List(l), i)?,
                Write::Vector(l) => Cow::new(Write::Vector(l), i)?,
                Write::ProgressiveList(l) => Cow::new(Write::ProgressiveList(l), i)?,
            },
        };
        Some((i, cow))
    }
}

impl<T: Value, U> Drop for IterCow<'_, T, U> {
    fn drop(&mut self) {
        if let (true, Some(items)) = (self.written, &self.items) {
            each!(Write, &mut self.list, l => l.assign(items)).expect("the length is the list's own");
        }
    }
}

impl<T: Value, U> Debug for IterCow<'_, T, U> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "IterCow at {}", self.index)
    }
}

/// An item to read, and to write if need be. Reading it works on a copy, so that only a write forgets hashes.
pub enum Cow<'a, T: Value> {
    #[doc(hidden)]
    Copy(T, Option<Place<'a, T>>),
    #[doc(hidden)]
    Lent(&'a mut T, Option<&'a mut bool>),
}

#[doc(hidden)]
pub struct Place<'a, T: Value>(Write<'a, T>, usize);

impl<'a, T: Value> Place<'a, T> {
    fn lend(self) -> &'a mut T {
        let i = self.1;
        &mut each!(Write, self.0, l => l.get_mut(i)).expect("the item was read").0
    }
}

impl<'a, T: Value> Cow<'a, T> {
    fn new(list: Write<'a, T>, i: usize) -> Option<Self> {
        let x = each!(Write, &list, l => l.get(i))?.0.clone();
        Some(Cow::Copy(x, Some(Place(list, i))))
    }

    pub fn into_mut(self) -> Result<&'a mut T, Error> {
        match self {
            Cow::Copy(_, place) => place.map(Place::lend).ok_or(Error::CowMissingEntry),
            Cow::Lent(x, written) => {
                if let Some(w) = written {
                    *w = true;
                }
                Ok(x)
            }
        }
    }

    pub fn make_mut(&mut self) -> Result<&mut T, Error> {
        if let Cow::Copy(_, place) = self {
            *self = Cow::Lent(place.take().ok_or(Error::CowMissingEntry)?.lend(), None);
        }
        match self {
            Cow::Lent(x, written) => {
                if let Some(w) = written {
                    **w = true;
                }
                Ok(x)
            }
            Cow::Copy(..) => Err(Error::CowMissingEntry),
        }
    }
}

impl<T: Value> Deref for Cow<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        match self {
            Cow::Copy(x, _) => x,
            Cow::Lent(x, _) => x,
        }
    }
}

// ---- Lists

/// `List[T, N]`. `U` was milhouse's map of pending updates; nothing uses it.
pub struct List<T: Value, N: Unsigned, U: UpdateMap<T> = MaxMap<VecMap<T>>> {
    ours: cached::List<Held<T>>,
    _n: PhantomData<fn() -> (N, U)>,
}

/// `Vector[T, N]`.
pub struct Vector<T: Value, N: Unsigned, U: UpdateMap<T> = MaxMap<VecMap<T>>> {
    ours: cached::Vector<Held<T>>,
    _n: PhantomData<fn() -> (N, U)>,
}

/// `ProgressiveList[T]`.
pub struct ProgressiveList<T: Value, U: UpdateMap<T> = MaxMap<VecMap<T>>> {
    ours: cached::ProgressiveList<Held<T>>,
    _n: PhantomData<fn() -> U>,
}

fn invalid(e: impl Debug) -> DecodeError {
    DecodeError::BytesInvalid(format!("{e:?}"))
}

/// What the three have in common.
macro_rules! common {
    ([$($g:tt)*] $list:ty, $variant:ident) => {
        impl<$($g)*> $list {
            fn wrap(ours: cached::$variant<Held<T>>) -> Self {
                Self { ours, _n: PhantomData }
            }

            pub fn new(vec: Vec<T>) -> Result<Self, Error> {
                Self::from_held(&Held::wrap_slice(&vec))
            }

            pub fn try_from_iter(iter: impl IntoIterator<Item = T>) -> Result<Self, Error> {
                Self::new(iter.into_iter().collect())
            }

            pub fn len(&self) -> usize {
                self.ours.len()
            }

            pub fn is_empty(&self) -> bool {
                self.len() == 0
            }

            pub fn get(&self, index: usize) -> Option<&T> {
                self.ours.get(index).map(|x| &x.0)
            }

            pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
                self.ours.get_mut(index).map(|x| &mut x.0)
            }

            pub fn get_cow(&mut self, index: usize) -> Option<Cow<'_, T>> {
                Cow::new(Write::$variant(&mut self.ours), index)
            }

            pub fn to_vec(&self) -> Vec<T> {
                self.ours.to_vec().into_iter().map(|x| x.0).collect()
            }

            pub fn iter(&self) -> Iter<'_, T, U> {
                self.iter_at(0)
            }

            fn iter_at(&self, index: usize) -> Iter<'_, T, U> {
                Iter { list: Read::$variant(&self.ours), index, len: self.len(), _u: PhantomData }
            }

            pub fn iter_from(&self, index: usize) -> Result<Iter<'_, T, U>, Error> {
                self.check(index)?;
                Ok(self.iter_at(index))
            }

            pub fn iter_cow(&mut self) -> IterCow<'_, T, U> {
                IterCow::new(Write::$variant(&mut self.ours), 0)
            }

            pub fn iter_cow_from(&mut self, index: usize) -> Result<IterCow<'_, T, U>, Error> {
                self.check(index)?;
                Ok(IterCow::new(Write::$variant(&mut self.ours), index))
            }

            fn check(&self, index: usize) -> Result<(), Error> {
                if index <= self.len() { Ok(()) } else { Err(Error::OutOfBoundsIterFrom { index, len: self.len() }) }
            }

            /// Writes are never pending.
            pub fn has_pending_updates(&self) -> bool {
                false
            }

            /// Finds and keeps the hashes. Lighthouse calls this before it takes a root through `&self`.
            pub fn apply_updates(&mut self) -> Result<(), Error> {
                self.ours.hash_tree_root();
                Ok(())
            }

            /// Shares with `base` what is equal. `assign` does it, but only between lists of one length.
            pub fn rebase_on(&mut self, base: &Self) -> Result<(), Error> {
                if self.len() == base.len() {
                    let mut ours = base.ours.clone();
                    ours.assign(&self.ours.to_vec()).expect("the lengths are equal");
                    ours.hash_tree_root();
                    self.ours = ours;
                }
                Ok(())
            }
        }

        impl<$($g)*> Clone for $list {
            fn clone(&self) -> Self {
                Self::wrap(self.ours.clone())
            }
        }

        impl<$($g)*> PartialEq for $list {
            fn eq(&self, other: &Self) -> bool {
                self.len() == other.len() && self.iter().eq(other.iter())
            }
        }

        impl<$($g)*> Debug for $list where T: Debug {
            fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.debug_list().entries(self.iter()).finish()
            }
        }

        impl<'a, $($g)*> IntoIterator for &'a $list {
            type Item = &'a T;
            type IntoIter = Iter<'a, T, U>;

            fn into_iter(self) -> Self::IntoIter {
                self.iter()
            }
        }

        impl<$($g)*> Serialize for $list where T: Serialize {
            fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.collect_seq(self)
            }
        }

        impl<$($g)*> TryFrom<Vec<T>> for $list {
            type Error = Error;

            fn try_from(vec: Vec<T>) -> Result<Self, Error> {
                Self::new(vec)
            }
        }

        impl<$($g)*> TryFromIter<T> for $list {
            type Error = Error;

            fn try_from_iter<I: IntoIterator<Item = T>>(iter: I) -> Result<Self, Error> {
                Self::try_from_iter(iter)
            }
        }

        impl<$($g)*> TreeHash for $list {
            fn tree_hash_type() -> TreeHashType {
                if matches!(stringify!($variant), "Vector") { TreeHashType::Vector } else { TreeHashType::List }
            }

            fn tree_hash_packed_encoding(&self) -> PackedEncoding {
                unreachable!("a list is never packed")
            }

            fn tree_hash_packing_factor() -> usize {
                unreachable!("a list is never packed")
            }

            fn tree_hash_root(&self) -> Hash256 {
                self.ours.root().into()
            }
        }
    };
}

common!([T: Value, N: Unsigned, U: UpdateMap<T>] List<T, N, U>, List);
common!([T: Value, N: Unsigned, U: UpdateMap<T>] Vector<T, N, U>, Vector);
common!([T: Value, U: UpdateMap<T>] ProgressiveList<T, U>, ProgressiveList);

impl<T: Value, N: Unsigned, U: UpdateMap<T>> List<T, N, U> {
    fn from_held(items: &[Held<T>]) -> Result<Self, Error> {
        cached::List::from_slice(items, N::to_usize()).map(Self::wrap).map_err(|_| Error::BuilderFull)
    }

    pub fn empty() -> Self {
        Self::wrap(cached::List::new(N::to_usize()))
    }

    pub fn repeat(elem: T, n: usize) -> Result<Self, Error> {
        Self::new(vec![elem; n])
    }

    pub fn push(&mut self, value: T) -> Result<(), Error> {
        self.ours.push(Held(value)).map_err(|_| Error::ListFull { len: self.len() })
    }

    /// Our lists have no such operation: this builds the list again.
    pub fn pop_front(&mut self, n: usize) -> Result<(), Error> {
        self.check(n)?;
        if n > 0 {
            *self = Self::from_held(&self.ours.to_vec()[n..])?;
        }
        Ok(())
    }
}

impl<T: Value, N: Unsigned, U: UpdateMap<T>> Vector<T, N, U> {
    fn from_held(items: &[Held<T>]) -> Result<Self, Error> {
        let wrong = Error::WrongVectorLength { len: items.len(), expected: N::to_usize() };
        if items.len() != N::to_usize() {
            return Err(wrong);
        }
        cached::Vector::from_slice(items).map(Self::wrap).map_err(|_| wrong)
    }

    pub fn from_elem(elem: T) -> Result<Self, Error> {
        Self::new(vec![elem; N::to_usize()])
    }
}

impl<T: Value, U: UpdateMap<T>> ProgressiveList<T, U> {
    fn from_held(items: &[Held<T>]) -> Result<Self, Error> {
        cached::ProgressiveList::from_slice(items, usize::MAX).map(Self::wrap).map_err(|_| Error::BuilderFull)
    }

    pub fn empty() -> Self {
        Self::wrap(cached::ProgressiveList::new(usize::MAX))
    }

    pub fn push(&mut self, value: T) -> Result<(), Error> {
        self.ours.push(Held(value)).map_err(|_| Error::ListFull { len: self.len() })
    }

    pub fn pop_front(&mut self, n: usize) -> Result<(), Error> {
        self.check(n)?;
        if n > 0 {
            *self = Self::from_held(&self.ours.to_vec()[n..])?;
        }
        Ok(())
    }
}

impl<T: Value, N: Unsigned, U: UpdateMap<T>> Default for List<T, N, U> {
    fn default() -> Self {
        Self::empty()
    }
}

impl<T: Value + Default, N: Unsigned, U: UpdateMap<T>> Default for Vector<T, N, U> {
    fn default() -> Self {
        Self::from_elem(T::default()).expect("a vector has items")
    }
}

impl<T: Value, U: UpdateMap<T>> Default for ProgressiveList<T, U> {
    fn default() -> Self {
        Self::empty()
    }
}

impl<T: Value, N: Unsigned, U: UpdateMap<T>> TryFrom<List<T, N, U>> for Vector<T, N, U> {
    type Error = Error;

    fn try_from(list: List<T, N, U>) -> Result<Self, Error> {
        Self::from_held(&list.ours.to_vec())
    }
}

impl<T: Value, N: Unsigned, U: UpdateMap<T>> From<Vector<T, N, U>> for List<T, N, U> {
    fn from(vector: Vector<T, N, U>) -> Self {
        Self::from_held(&vector.ours.to_vec()).expect("the limit is the vector's length")
    }
}

impl<'de, T: Value + Deserialize<'de>, N: Unsigned, U: UpdateMap<T>> Deserialize<'de> for List<T, N, U> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_seq(serde::ListVisitor::default())
    }
}

impl<'de, T: Value + Deserialize<'de>, N: Unsigned, U: UpdateMap<T>> Deserialize<'de> for Vector<T, N, U> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::new(Vec::deserialize(deserializer)?).map_err(::serde::de::Error::custom)
    }
}

impl<'de, T: Value + Deserialize<'de>, U: UpdateMap<T>> Deserialize<'de> for ProgressiveList<T, U> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_seq(serde::ProgressiveListVisitor::default())
    }
}

// ---- SSZ

/// The two lists; `$limit` is the most items.
macro_rules! variable {
    ([$($g:tt)*] $list:ty, $ours:ident, $limit:expr) => {
        impl<$($g)*> Encode for $list {
            fn is_ssz_fixed_len() -> bool {
                false
            }
            fn ssz_bytes_len(&self) -> usize {
                <T as Encode>::ssz_fixed_len() * self.len()
            }
            fn ssz_append(&self, buf: &mut Vec<u8>) {
                // Our encoder makes its own buffer, so the bytes are copied once more.
                buf.extend_from_slice(&self.ours.ssz_encode().expect("a list in memory is under 4 GiB"));
            }
        }

        impl<$($g)*> Decode for $list {
            fn is_ssz_fixed_len() -> bool {
                false
            }
            fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
                cached::$ours::ssz_decode(bytes, $limit).map(Self::wrap).map_err(invalid)
            }
        }
    };
}

variable!([T: Value, N: Unsigned, U: UpdateMap<T>] List<T, N, U>, List, N::to_usize());
variable!([T: Value, U: UpdateMap<T>] ProgressiveList<T, U>, ProgressiveList, usize::MAX);

impl<T: Value, N: Unsigned, U: UpdateMap<T>> Encode for Vector<T, N, U> {
    fn is_ssz_fixed_len() -> bool {
        true
    }
    fn ssz_fixed_len() -> usize {
        <T as Encode>::ssz_fixed_len() * N::to_usize()
    }
    fn ssz_bytes_len(&self) -> usize {
        <Self as Encode>::ssz_fixed_len()
    }
    fn ssz_append(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.ours.ssz_encode().expect("a vector in memory is under 4 GiB"));
    }
}

impl<T: Value, N: Unsigned, U: UpdateMap<T>> Decode for Vector<T, N, U> {
    fn is_ssz_fixed_len() -> bool {
        true
    }
    fn ssz_fixed_len() -> usize {
        <T as Decode>::ssz_fixed_len() * N::to_usize()
    }
    fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        cached::Vector::ssz_decode(bytes, N::to_usize()).map(Self::wrap).map_err(invalid)
    }
}

