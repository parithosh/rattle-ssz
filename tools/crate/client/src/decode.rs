use crate::try_from_iter::TryFromIter;
use crate::{BYTES_PER_LENGTH_OFFSET, UnionSelector};
use alloy_primitives::{Address, Bloom, Bytes, FixedBytes, U128, U256};
use rattle_ssz::glue;
use smallvec::SmallVec;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::num::NonZeroUsize;
use std::sync::Arc;

/// Why bytes are not the encoding of a value. Whether they are is up to rattle-ssz's proved checks; these say more about
/// what was found, and where.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum DecodeError {
    /// The wrong number of bytes for the type.
    InvalidByteLength { len: usize, expected: usize },
    /// Too few bytes for an offset.
    InvalidLengthPrefix { len: usize, expected: usize },
    /// A byte that is not there.
    OutOfBoundsByte { i: usize },
    /// The first offset points into the fixed part.
    OffsetIntoFixedPortion(usize),
    /// The first offset points past the start of the variable part.
    OffsetSkipsVariableBytes(usize),
    /// An offset lies before the one before it.
    OffsetsAreDecreasing(usize),
    /// An offset lies past the end.
    OffsetOutOfBounds(usize),
    /// A list's first offset is not a multiple of an offset's length.
    InvalidListFixedBytesLen(usize),
    /// A type that takes no bytes, which SSZ does not have.
    ZeroLengthItem,
    /// Anything else that makes the bytes invalid.
    BytesInvalid(String),
    /// A union has no option at this selector.
    UnionSelectorInvalid(u8),
    /// No variant of a transparent enum accepts the bytes.
    NoMatchingVariant,
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use DecodeError::*;
        match self {
            InvalidByteLength { len, expected } => write!(f, "{len} bytes where {expected} were expected"),
            InvalidLengthPrefix { len, expected } => write!(f, "{len} bytes left for an offset of {expected}"),
            OutOfBoundsByte { i } => write!(f, "byte {i} is out of bounds"),
            OffsetIntoFixedPortion(o) => write!(f, "the first offset, {o}, points into the fixed part"),
            OffsetSkipsVariableBytes(o) => write!(f, "the first offset, {o}, skips bytes after the fixed part"),
            OffsetsAreDecreasing(o) => write!(f, "offset {o} is less than the one before it"),
            OffsetOutOfBounds(o) => write!(f, "offset {o} is out of bounds"),
            InvalidListFixedBytesLen(o) => write!(f, "a list's first offset, {o}, is not a positive multiple of 4"),
            ZeroLengthItem => write!(f, "an item type takes no bytes"),
            BytesInvalid(why) => write!(f, "invalid bytes: {why}"),
            UnionSelectorInvalid(s) => write!(f, "a union has no option {s}"),
            NoMatchingVariant => write!(f, "no variant accepts these bytes"),
        }
    }
}

impl std::error::Error for DecodeError {}

// Not a `From`: a client's `?` on this type infers it only while nothing else converts into it.
pub(crate) fn invalid(e: rattle_ssz::Error) -> DecodeError { DecodeError::BytesInvalid(e.to_string()) }

/// A type that SSZ bytes decode to.
pub trait Decode: Sized {
    /// Whether every value takes the same number of bytes.
    fn is_ssz_fixed_len() -> bool;

    /// The bytes that a value takes in a container's fixed part: its own, or an offset's.
    fn ssz_fixed_len() -> usize { BYTES_PER_LENGTH_OFFSET }

    /// The value whose encoding is exactly these bytes.
    fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError>;

    /// The items whose encodings these bytes are, one after another, for a type with a fixed length. The length is a
    /// multiple of the item's. For bytes this is one copy.
    #[doc(hidden)]
    fn ssz_read_items(bytes: &[u8]) -> Result<Vec<Self>, DecodeError> {
        let w = <Self as Decode>::ssz_fixed_len();
        let mut out = Vec::with_capacity((bytes.len() / w).min((1 << 20) / size_of::<Self>().max(1)));
        for item in bytes.chunks_exact(w) { out.push(Self::from_ssz_bytes(item)?); }
        Ok(out)
    }
}

/// The bytes of each field of a container: proved, but for the wording of the error.
#[inline]
pub fn split_container<'a>(widths: &[Option<usize>], bytes: &'a [u8]) -> Result<Vec<&'a [u8]>, DecodeError> {
    glue::fields(widths, bytes).map_err(|e| explain(widths, bytes, e))
}

/// What `ethereum_ssz` would say of bytes that the proved check refused.
#[cold]
fn explain(widths: &[Option<usize>], bytes: &[u8], refusal: rattle_ssz::Error) -> DecodeError {
    use DecodeError::*;
    let (mut at, mut first, mut last) = (0, None, None);
    for width in widths {
        match width {
            Some(n) => {
                at += n;
                if at > bytes.len() { return InvalidByteLength { len: bytes.len(), expected: at }; }
            }
            None => {
                let o = match read_offset(&bytes[at..]) { Ok(o) => o, Err(e) => return e };
                if o > bytes.len() { return OffsetOutOfBounds(o); }
                if last.is_some_and(|l| l > o) { return OffsetsAreDecreasing(o); }
                first = first.or(Some(o));
                last = Some(o);
                at += BYTES_PER_LENGTH_OFFSET;
            }
        }
    }
    match first {
        Some(o) if o < at => OffsetIntoFixedPortion(o),
        Some(o) if o > at => OffsetSkipsVariableBytes(o),
        None if at != bytes.len() => InvalidByteLength { len: bytes.len(), expected: at },
        _ => invalid(refusal),
    }
}

/// `ethereum_ssz`'s decoder, for decodings written by hand: name each field's type in order, `build`, and take them.
pub struct SszDecoderBuilder<'a> {
    bytes: &'a [u8],
    widths: SmallVec<[Option<usize>; 16]>,
}

impl<'a> SszDecoderBuilder<'a> {
    pub fn new(bytes: &'a [u8]) -> Self { SszDecoderBuilder { bytes, widths: SmallVec::new() } }

    pub fn register_anonymous_variable_length_item(&mut self) -> Result<(), DecodeError> {
        self.register_type_parameterized(false, BYTES_PER_LENGTH_OFFSET)
    }

    pub fn register_type<T: Decode>(&mut self) -> Result<(), DecodeError> {
        self.register_type_parameterized(T::is_ssz_fixed_len(), T::ssz_fixed_len())
    }

    /// Always `Ok`: `build` checks the bytes.
    pub fn register_type_parameterized(&mut self, is_ssz_fixed_len: bool, ssz_fixed_len: usize) -> Result<(), DecodeError> {
        self.widths.push(is_ssz_fixed_len.then_some(ssz_fixed_len));
        Ok(())
    }

    pub fn build(self) -> Result<SszDecoder<'a>, DecodeError> {
        Ok(SszDecoder { items: split_container(&self.widths, self.bytes)?.into_iter() })
    }
}

/// The fields that an `SszDecoderBuilder` found.
pub struct SszDecoder<'a> {
    items: std::vec::IntoIter<&'a [u8]>,
}

impl<'a> SszDecoder<'a> {
    /// # Panics
    /// Panics if there are no more fields.
    pub fn decode_next<T: Decode>(&mut self) -> Result<T, DecodeError> { self.decode_next_with(T::from_ssz_bytes) }

    /// # Panics
    /// Panics if there are no more fields.
    pub fn decode_next_with<T, F: FnOnce(&'a [u8]) -> Result<T, DecodeError>>(&mut self, f: F) -> Result<T, DecodeError> {
        f(self.items.next().expect("no more fields were registered"))
    }
}

/// A union's selector and its value's bytes.
pub fn split_union_bytes(bytes: &[u8]) -> Result<(UnionSelector, &[u8]), DecodeError> {
    let (selector, body) = bytes.split_first().ok_or(DecodeError::OutOfBoundsByte { i: 0 })?;
    Ok((UnionSelector::new(*selector)?, body))
}

/// The offset at the start of `bytes`.
pub fn read_offset(bytes: &[u8]) -> Result<usize, DecodeError> {
    match bytes.first_chunk::<4>() {
        Some(b) => Ok(u32::from_le_bytes(*b) as usize),
        None => Err(DecodeError::InvalidLengthPrefix { len: bytes.len(), expected: BYTES_PER_LENGTH_OFFSET }),
    }
}

/// The items of a list of at most `max` of them, or of any number.
pub fn decode_list<T: Decode>(bytes: &[u8], max: Option<usize>) -> Result<Vec<T>, DecodeError> {
    if !T::is_ssz_fixed_len() { return decode_list_of_variable_length_items(bytes, max); }
    let w = T::ssz_fixed_len();
    if w == 0 { return Err(DecodeError::ZeroLengthItem); }
    if glue::count(Some(w), max.unwrap_or(usize::MAX), bytes).is_err() {
        return Err(if bytes.len() % w != 0 {
            DecodeError::InvalidByteLength { len: bytes.len() % w, expected: w }
        } else {
            DecodeError::BytesInvalid(format!("a list of {} items where at most {} fit", bytes.len() / w, max.unwrap_or(usize::MAX)))
        });
    }
    T::ssz_read_items(bytes)
}

/// The items of a list, whichever they are, into any collection.
fn read_list<T: Decode, C: FromIterator<T> + TryFromIter<T>>(bytes: &[u8]) -> Result<C, DecodeError> {
    if T::is_ssz_fixed_len() { Ok(decode_list::<T>(bytes, None)?.into_iter().collect()) } else { decode_list_of_variable_length_items(bytes, None) }
}

/// The items of a list whose items vary in length, at most `max_len` of them.
pub fn decode_list_of_variable_length_items<T: Decode, Container: TryFromIter<T>>(bytes: &[u8], max_len: Option<usize>) -> Result<Container, DecodeError> {
    let count = glue::count(None, max_len.unwrap_or(usize::MAX), bytes).map_err(|e| {
        match read_offset(bytes) {
            Err(e) => e,
            Ok(o) if o > bytes.len() => DecodeError::OffsetOutOfBounds(o),
            Ok(o) if o < 4 || o % 4 != 0 => DecodeError::InvalidListFixedBytesLen(o),
            Ok(o) if max_len.is_some_and(|max| o / 4 > max) => {
                DecodeError::BytesInvalid(format!("a list of {} items where at most {} fit", o / 4, max_len.unwrap()))
            }
            Ok(_) => invalid(e),
        }
    })?;
    let parts = split_container(&vec![None; count], bytes)?;
    let mut refused = None;
    let out = Container::try_from_iter(Items { parts: parts.into_iter(), refused: &mut refused, item: std::marker::PhantomData });
    if let Some(e) = refused { return Err(e); }
    out.map_err(|e| DecodeError::BytesInvalid(format!("the items don't fit their list: {e:?}")))
}

/// The items until one is refused.
struct Items<'a, 'b, T> {
    parts: std::vec::IntoIter<&'a [u8]>,
    refused: &'b mut Option<DecodeError>,
    item: std::marker::PhantomData<T>,
}

impl<T: Decode> Iterator for Items<'_, '_, T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        match T::from_ssz_bytes(self.parts.next()?) {
            Ok(x) => Some(x),
            Err(e) => { *self.refused = Some(e); self.parts = Vec::new().into_iter(); None }
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) { (0, Some(self.parts.len())) }
}

/// A decoding of exactly `N` bytes.
fn exact<const N: usize>(bytes: &[u8]) -> Result<[u8; N], DecodeError> {
    bytes.try_into().map_err(|_| DecodeError::InvalidByteLength { len: bytes.len(), expected: N })
}

macro_rules! fixed {
    ($(($($g:tt)*) $t:ty, $n:expr, |$b:ident| $value:expr;)*) => {$(
        impl<$($g)*> Decode for $t {
            #[inline(always)]
            fn is_ssz_fixed_len() -> bool { true }
            #[inline(always)]
            fn ssz_fixed_len() -> usize { $n }
            #[inline(always)]
            fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> { let $b = exact(bytes)?; $value }
        }
    )*};
}
fixed! {
    () u16, 2, |b| Ok(u16::from_le_bytes(b));
    () u32, 4, |b| Ok(u32::from_le_bytes(b));
    () u64, 8, |b| Ok(u64::from_le_bytes(b));
    () u128, 16, |b| Ok(u128::from_le_bytes(b));
    () usize, 8, |b| usize::try_from(u64::from_le_bytes(b)).map_err(|e| DecodeError::BytesInvalid(e.to_string()));
    () Address, 20, |b| Ok(Address::new(b));
    () Bloom, 256, |b| Ok(Bloom::new(b));
    () U256, 32, |b| Ok(U256::from_le_bytes::<32>(b));
    () U128, 16, |b| Ok(U128::from_le_bytes::<16>(b));
    (const N: usize) FixedBytes<N>, N, |b| Ok(FixedBytes(b));
    (const N: usize) [u8; N], N, |b| Ok(b);
}

impl Decode for u8 {
    #[inline(always)]
    fn is_ssz_fixed_len() -> bool { true }
    #[inline(always)]
    fn ssz_fixed_len() -> usize { 1 }
    #[inline(always)]
    fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> { exact::<1>(bytes).map(|b| b[0]) }
    #[inline]
    fn ssz_read_items(bytes: &[u8]) -> Result<Vec<u8>, DecodeError> { Ok(bytes.to_vec()) }
}

impl Decode for bool {
    fn is_ssz_fixed_len() -> bool { true }
    fn ssz_fixed_len() -> usize { 1 }
    fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let [b] = exact(bytes)?;
        rattle_ssz::decode_bool(bytes).map_err(|_| DecodeError::BytesInvalid(format!("Out-of-range for boolean: {b}")))
    }
}

impl Decode for NonZeroUsize {
    fn is_ssz_fixed_len() -> bool { true }
    fn ssz_fixed_len() -> usize { 8 }
    fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        NonZeroUsize::new(usize::from_ssz_bytes(bytes)?).ok_or_else(|| DecodeError::BytesInvalid("NonZeroUsize cannot be zero.".into()))
    }
}

impl Decode for Bytes {
    fn is_ssz_fixed_len() -> bool { false }
    fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> { Ok(bytes.to_vec().into()) }
}

/// A union of nothing, at selector 0, and `T`, at 1.
impl<T: Decode> Decode for Option<T> {
    fn is_ssz_fixed_len() -> bool { false }
    fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        let (selector, body) = split_union_bytes(bytes)?;
        match selector.into() {
            0u8 if body.is_empty() => Ok(None),
            0u8 => Err(DecodeError::InvalidByteLength { len: body.len(), expected: 0 }),
            1u8 => T::from_ssz_bytes(body).map(Some),
            other => Err(DecodeError::UnionSelectorInvalid(other)),
        }
    }
}

impl<T: Decode> Decode for Arc<T> {
    fn is_ssz_fixed_len() -> bool { T::is_ssz_fixed_len() }
    fn ssz_fixed_len() -> usize { T::ssz_fixed_len() }
    fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> { T::from_ssz_bytes(bytes).map(Arc::new) }
}

impl<T: Decode> Decode for Vec<T> {
    fn is_ssz_fixed_len() -> bool { false }
    fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> { decode_list(bytes, None) }
}

impl<T: Decode, const N: usize> Decode for SmallVec<[T; N]> {
    fn is_ssz_fixed_len() -> bool { false }
    fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> { read_list(bytes) }
}

impl<K: Decode + Ord, V: Decode> Decode for BTreeMap<K, V> {
    fn is_ssz_fixed_len() -> bool { false }
    fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> { read_list(bytes) }
}

impl<T: Decode + Ord> Decode for BTreeSet<T> {
    fn is_ssz_fixed_len() -> bool { false }
    fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> { read_list(bytes) }
}

macro_rules! tuples {
    ($(($($t:ident)+))*) => {$(
        impl<$($t: Decode),+> Decode for ($($t,)+) {
            fn is_ssz_fixed_len() -> bool { $($t::is_ssz_fixed_len())&&+ }
            fn ssz_fixed_len() -> usize {
                if <Self as Decode>::is_ssz_fixed_len() { 0 $(+ $t::ssz_fixed_len())+ } else { BYTES_PER_LENGTH_OFFSET }
            }
            fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
                let mut b = SszDecoderBuilder::new(bytes);
                $(b.register_type::<$t>()?;)+
                let mut d = b.build()?;
                Ok(($(d.decode_next::<$t>()?,)+))
            }
        }
    )*};
}
tuples! {
    (A B) (A B C) (A B C D) (A B C D E) (A B C D E F) (A B C D E F G) (A B C D E F G H) (A B C D E F G H I)
    (A B C D E F G H I J) (A B C D E F G H I J K) (A B C D E F G H I J K L)
}
