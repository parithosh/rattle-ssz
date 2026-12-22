//! Borrowed views: everything that a view's getters give, as a value of the model.

use crate::model::{self, T, V};
use crate::{check, hex};
use ssz::borrowed::*;

/// What a getter gives, read through getters alone.
pub trait Look {
    fn look(&self, minimal: bool) -> V;
}

impl Look for u8 { fn look(&self, _: bool) -> V { V::Uint(vec![*self]) } }
impl Look for u64 { fn look(&self, _: bool) -> V { V::Uint(self.to_le_bytes().to_vec()) } }
impl Look for bool { fn look(&self, _: bool) -> V { V::Bool(*self) } }
impl Look for U256<'_> { fn look(&self, _: bool) -> V { V::Uint(self.as_bytes().to_vec()) } }
impl<const N: usize> Look for [u8; N] { fn look(&self, _: bool) -> V { V::Bytes(self.to_vec()) } }
impl<const S: usize, const L: usize> Look for Bytes<'_, S, L> { fn look(&self, _: bool) -> V { V::Bytes(self.as_bytes().to_vec()) } }
impl<const S: usize, const L: usize> Look for ByteList<'_, S, L> { fn look(&self, _: bool) -> V { V::Bytes(self.as_bytes().to_vec()) } }

fn bits(t: T, bytes: &[u8]) -> V {
    let v = model::decode(&t, bytes);
    check!(BORROW_VALUE, v.is_some(), "{t:?} reads as {}", hex(bytes));
    v.unwrap()
}

impl<const S: usize, const L: usize> Look for BitVector<'_, S, L> {
    fn look(&self, minimal: bool) -> V { bits(T::BitVector(if minimal { S } else { L }), self.as_bytes()) }
}
impl<const S: usize, const L: usize> Look for BitList<'_, S, L> {
    fn look(&self, minimal: bool) -> V { bits(T::BitList(if minimal { S } else { L }), self.as_bytes()) }
}
impl<'a, X: At<'a> + Look, const S: usize, const L: usize> Look for List<'a, X, S, L> {
    fn look(&self, minimal: bool) -> V {
        let n = self.len();
        check!(BORROW_END, self.is_empty() == (n == 0), "a list of {n} is_empty {}", self.is_empty());
        for i in [n, n + 1, usize::MAX / 4 + 1, usize::MAX] { check!(BORROW_END, self.get(i).is_none(), "item {i} of {n}"); }
        V::Seq((0..n).map(|i| self.get(i).expect("an item").look(minimal)).collect())
    }
}
impl<'a, X: At<'a> + Look, const S: usize, const L: usize> Look for Vector<'a, X, S, L> {
    fn look(&self, minimal: bool) -> V {
        let n = self.len();
        for i in [n, n + 1, usize::MAX / 4 + 1, usize::MAX] { check!(BORROW_END, self.get(i).is_none(), "item {i} of {n}"); }
        V::Seq((0..n).map(|i| self.get(i).expect("an item").look(minimal)).collect())
    }
}
impl<K: Listy + Copy + Look> Look for Prog<K> { fn look(&self, minimal: bool) -> V { self.inner().look(minimal) } }

macro_rules! container {
    ($fork:ident $fields:ident $($get:ident)*) => {
        impl<'a> Look for View<'a, ssz::borrowed::$fork::$fields> {
            fn look(&self, minimal: bool) -> V { V::Seq(vec![$(self.$get().look(minimal)),*]) }
        }
    };
}
ssz::each_view!(container);
