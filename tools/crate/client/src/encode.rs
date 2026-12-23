use crate::BYTES_PER_LENGTH_OFFSET;
use alloy_primitives::{Address, Bloom, Bytes, FixedBytes, U128, U256};
use smallvec::SmallVec;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroUsize;
use std::sync::Arc;

/// A type with an SSZ encoding.
pub trait Encode {
    /// Whether every value takes the same number of bytes.
    fn is_ssz_fixed_len() -> bool;

    /// Appends the encoding, without the offset that a container writes for it.
    fn ssz_append(&self, buf: &mut Vec<u8>);

    /// The bytes that a value takes in a container's fixed part: its own, or an offset's.
    fn ssz_fixed_len() -> usize { BYTES_PER_LENGTH_OFFSET }

    /// The length of the encoding.
    fn ssz_bytes_len(&self) -> usize;

    /// The encoding.
    fn as_ssz_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(self.ssz_bytes_len());
        self.ssz_append(&mut buf);
        buf
    }

    /// Appends items one after another, as a list of a type with a fixed length has them. For bytes this is one copy.
    #[doc(hidden)]
    fn ssz_append_items(items: &[Self], buf: &mut Vec<u8>) where Self: Sized {
        for x in items { x.ssz_append(buf); }
    }

    /// Writes the encoding of a type with a fixed length into a slice of that length, for lists that keep their hashes.
    /// Only for speed: the default goes through a buffer.
    fn ssz_put(&self, out: &mut [u8]) {
        thread_local!(static BUF: Cell<Vec<u8>> = const { Cell::new(Vec::new()) });
        let mut buf = BUF.take();
        buf.clear();
        self.ssz_append(&mut buf);
        out.copy_from_slice(&buf);
        BUF.set(buf);
    }

    /// The encodings of these items one after another, if they lie in memory so. Only for speed: a client's wrapper of
    /// a number can cast here.
    fn ssz_raw(_items: &[Self]) -> Option<&[u8]> where Self: Sized { None }
}

/// `len` as an offset.
///
/// # Panics
/// Panics from 4 GiB on. Such a value has no encoding, and `ethereum_ssz` would write a wrong one.
pub fn encode_length(len: usize) -> [u8; BYTES_PER_LENGTH_OFFSET] {
    u32::try_from(len).expect("an SSZ value of 4 GiB or more has no encoding").to_le_bytes()
}

/// Writes a container in place: `field` for each field in order, then `body` for each in order again. The parts at
/// offsets go straight into the output, with no buffer of their own.
pub struct ContainerEncoder<'a> {
    buf: &'a mut Vec<u8>,
    base: usize,
    /// Where each offset goes.
    slots: SmallVec<[usize; 16]>,
    next: usize,
}

impl<'a> ContainerEncoder<'a> {
    #[inline]
    pub fn new(buf: &'a mut Vec<u8>) -> Self {
        let base = buf.len();
        ContainerEncoder { buf, base, slots: SmallVec::new(), next: 0 }
    }

    /// The field itself, or room for its offset.
    #[inline]
    pub fn field(&mut self, fixed: bool, append: impl FnOnce(&mut Vec<u8>)) {
        if fixed {
            append(self.buf);
        } else {
            self.slots.push(self.buf.len());
            self.buf.extend_from_slice(&[0; BYTES_PER_LENGTH_OFFSET]);
        }
    }

    /// The field at its offset, unless `field` wrote it.
    #[inline]
    pub fn body(&mut self, fixed: bool, append: impl FnOnce(&mut Vec<u8>)) {
        if fixed { return; }
        let at = self.slots[self.next];
        self.next += 1;
        let offset = encode_length(self.buf.len() - self.base);
        self.buf[at..at + BYTES_PER_LENGTH_OFFSET].copy_from_slice(&offset);
        append(self.buf);
    }
}

/// `ethereum_ssz`'s encoder, for encodings written by hand. `ContainerEncoder` does the same with one copy less.
pub struct SszEncoder<'a> {
    offset: usize,
    buf: &'a mut Vec<u8>,
    variable_bytes: Vec<u8>,
}

impl<'a> SszEncoder<'a> {
    pub fn container(buf: &'a mut Vec<u8>, num_fixed_bytes: usize) -> Self {
        buf.reserve(num_fixed_bytes);
        SszEncoder { offset: num_fixed_bytes, buf, variable_bytes: Vec::new() }
    }

    pub fn append<T: Encode>(&mut self, item: &T) {
        self.append_parameterized(T::is_ssz_fixed_len(), |buf| item.ssz_append(buf))
    }

    pub fn append_parameterized<F: Fn(&mut Vec<u8>)>(&mut self, is_ssz_fixed_len: bool, ssz_append: F) {
        if is_ssz_fixed_len {
            ssz_append(self.buf);
        } else {
            self.buf.extend_from_slice(&encode_length(self.offset + self.variable_bytes.len()));
            ssz_append(&mut self.variable_bytes);
        }
    }

    /// Must be called after the last `append`.
    pub fn finalize(&mut self) -> &mut Vec<u8> {
        self.buf.append(&mut self.variable_bytes);
        self.buf
    }
}

/// The length of a list with these items.
pub fn sequence_ssz_bytes_len<I: ExactSizeIterator<Item = T>, T: Encode>(iter: I) -> usize {
    let n = iter.len();
    if T::is_ssz_fixed_len() { T::ssz_fixed_len() * n } else { iter.map(|x| x.ssz_bytes_len()).sum::<usize>() + BYTES_PER_LENGTH_OFFSET * n }
}

/// Appends a list with these items.
pub fn sequence_ssz_append<I: ExactSizeIterator<Item = T>, T: Encode>(iter: I, buf: &mut Vec<u8>) {
    if T::is_ssz_fixed_len() {
        buf.reserve(T::ssz_fixed_len() * iter.len());
        for x in iter { x.ssz_append(buf); }
        return;
    }
    let base = buf.len();
    let n = iter.len();
    buf.resize(base + BYTES_PER_LENGTH_OFFSET * n, 0);
    for (i, x) in iter.enumerate() {
        let offset = encode_length(buf.len() - base);
        buf[base + 4 * i..base + 4 * i + 4].copy_from_slice(&offset);
        x.ssz_append(buf);
    }
}

/// Appends a list with these items, for lists that hold them side by side.
pub(crate) fn slice_ssz_append<T: Encode>(items: &[T], buf: &mut Vec<u8>) {
    if T::is_ssz_fixed_len() {
        buf.reserve(T::ssz_fixed_len() * items.len());
        T::ssz_append_items(items, buf);
    } else {
        sequence_ssz_append(items.iter(), buf)
    }
}

/// An encoding of one width: the width, and the bytes of `self`.
macro_rules! fixed {
    ($(($($g:tt)*) $t:ty, $n:expr, |$x:ident| $bytes:expr $(, $raw:item)*;)*) => {$(
        impl<$($g)*> Encode for $t {
            #[inline(always)]
            fn is_ssz_fixed_len() -> bool { true }
            #[inline(always)]
            fn ssz_fixed_len() -> usize { $n }
            #[inline(always)]
            fn ssz_bytes_len(&self) -> usize { $n }
            #[inline(always)]
            fn ssz_append(&self, buf: &mut Vec<u8>) { let $x = self; buf.extend_from_slice(&$bytes); }
            #[inline(always)]
            fn ssz_put(&self, out: &mut [u8]) { let $x = self; out.copy_from_slice(&$bytes); }
            $($raw)*
        }
    )*};
}
fixed! {
    () u16, 2, |x| x.to_le_bytes();
    () u32, 4, |x| x.to_le_bytes();
    () u64, 8, |x| x.to_le_bytes(),
        #[cfg(target_endian = "little")]
        fn ssz_raw(items: &[u64]) -> Option<&[u8]> { Some(bytemuck::cast_slice(items)) };
    () u128, 16, |x| x.to_le_bytes();
    () usize, 8, |x| (*x as u64).to_le_bytes();
    () NonZeroUsize, 8, |x| (x.get() as u64).to_le_bytes();
    () bool, 1, |x| [*x as u8];
    () Address, 20, |x| x.0.0;
    () Bloom, 256, |x| x.0.0;
    () U256, 32, |x| x.to_le_bytes::<32>();
    () U128, 16, |x| x.to_le_bytes::<16>();
    (const N: usize) FixedBytes<N>, N, |x| x.0;
    (const N: usize) [u8; N], N, |x| x[..];
}

impl Encode for u8 {
    #[inline(always)]
    fn is_ssz_fixed_len() -> bool { true }
    #[inline(always)]
    fn ssz_fixed_len() -> usize { 1 }
    #[inline(always)]
    fn ssz_bytes_len(&self) -> usize { 1 }
    #[inline(always)]
    fn ssz_append(&self, buf: &mut Vec<u8>) { buf.push(*self); }
    #[inline]
    fn ssz_append_items(items: &[u8], buf: &mut Vec<u8>) { buf.extend_from_slice(items); }
    #[inline(always)]
    fn ssz_put(&self, out: &mut [u8]) { out.copy_from_slice(&[*self]); }
    #[inline(always)]
    fn ssz_raw(items: &[u8]) -> Option<&[u8]> { Some(items) }
}

impl Encode for Bytes {
    fn is_ssz_fixed_len() -> bool { false }
    fn ssz_bytes_len(&self) -> usize { self.0.len() }
    fn ssz_append(&self, buf: &mut Vec<u8>) { buf.extend_from_slice(&self.0); }
}

macro_rules! through {
    ($($t:ty),*) => {$(
        impl<T: Encode> Encode for $t {
            fn is_ssz_fixed_len() -> bool { T::is_ssz_fixed_len() }
            fn ssz_fixed_len() -> usize { T::ssz_fixed_len() }
            fn ssz_append(&self, buf: &mut Vec<u8>) { T::ssz_append(self, buf) }
            fn ssz_bytes_len(&self) -> usize { T::ssz_bytes_len(self) }
            fn ssz_put(&self, out: &mut [u8]) { T::ssz_put(self, out) }
        }
    )*};
}
through!(Arc<T>, &T);

/// A union of nothing, at selector 0, and `T`, at 1.
impl<T: Encode> Encode for Option<T> {
    fn is_ssz_fixed_len() -> bool { false }
    fn ssz_append(&self, buf: &mut Vec<u8>) {
        match self {
            None => buf.push(0),
            Some(x) => { buf.push(1); x.ssz_append(buf); }
        }
    }
    fn ssz_bytes_len(&self) -> usize { 1 + self.as_ref().map_or(0, |x| x.ssz_bytes_len()) }
}

impl<T: Encode> Encode for Vec<T> {
    fn is_ssz_fixed_len() -> bool { false }
    fn ssz_bytes_len(&self) -> usize { sequence_ssz_bytes_len(self.iter()) }
    fn ssz_append(&self, buf: &mut Vec<u8>) { slice_ssz_append(self, buf) }
}

impl<T: Encode, const N: usize> Encode for SmallVec<[T; N]> {
    fn is_ssz_fixed_len() -> bool { false }
    fn ssz_bytes_len(&self) -> usize { sequence_ssz_bytes_len(self.iter()) }
    fn ssz_append(&self, buf: &mut Vec<u8>) { slice_ssz_append(self, buf) }
}

impl<K: Encode + Ord, V: Encode> Encode for BTreeMap<K, V> {
    fn is_ssz_fixed_len() -> bool { false }
    fn ssz_bytes_len(&self) -> usize { sequence_ssz_bytes_len(self.iter()) }
    fn ssz_append(&self, buf: &mut Vec<u8>) { sequence_ssz_append(self.iter(), buf) }
}

impl<T: Encode + Ord> Encode for BTreeSet<T> {
    fn is_ssz_fixed_len() -> bool { false }
    fn ssz_bytes_len(&self) -> usize { sequence_ssz_bytes_len(self.iter()) }
    fn ssz_append(&self, buf: &mut Vec<u8>) { sequence_ssz_append(self.iter(), buf) }
}

macro_rules! tuples {
    ($(($($i:tt $t:ident)+))*) => {$(
        impl<$($t: Encode),+> Encode for ($($t,)+) {
            fn is_ssz_fixed_len() -> bool { $($t::is_ssz_fixed_len())&&+ }
            fn ssz_fixed_len() -> usize {
                if <Self as Encode>::is_ssz_fixed_len() { 0 $(+ $t::ssz_fixed_len())+ } else { BYTES_PER_LENGTH_OFFSET }
            }
            fn ssz_bytes_len(&self) -> usize {
                0 $(+ $t::ssz_fixed_len() + if $t::is_ssz_fixed_len() { 0 } else { self.$i.ssz_bytes_len() })+
            }
            fn ssz_append(&self, buf: &mut Vec<u8>) {
                let mut e = ContainerEncoder::new(buf);
                $(e.field($t::is_ssz_fixed_len(), |b| self.$i.ssz_append(b));)+
                $(e.body($t::is_ssz_fixed_len(), |b| self.$i.ssz_append(b));)+
            }
        }
    )*};
}
tuples! {
    (0 A 1 B)
    (0 A 1 B 2 C)
    (0 A 1 B 2 C 3 D)
    (0 A 1 B 2 C 3 D 4 E)
    (0 A 1 B 2 C 3 D 4 E 5 F)
    (0 A 1 B 2 C 3 D 4 E 5 F 6 G)
    (0 A 1 B 2 C 3 D 4 E 5 F 6 G 7 H)
    (0 A 1 B 2 C 3 D 4 E 5 F 6 G 7 H 8 I)
    (0 A 1 B 2 C 3 D 4 E 5 F 6 G 7 H 8 I 9 J)
    (0 A 1 B 2 C 3 D 4 E 5 F 6 G 7 H 8 I 9 J 10 K)
    (0 A 1 B 2 C 3 D 4 E 5 F 6 G 7 H 8 I 9 J 10 K 11 L)
}
