//! rattle-ssz's own structs as fields of a client's types. Everything goes to the struct's proved functions.
//!
//! A struct that is the same under both presets has the traits itself. The others need to know the preset: `Mainnet<T>`
//! and `Minimal<T>` say which.
//!
//! These structs have public `Vec`s, so a value can hold more items than its list may. Such a value has no encoding and
//! no root, and asking for either panics.

use crate::{Decode, DecodeError, Encode, Hash256, Hasher, Node, PackedEncoding, TreeHash, TreeHashType, hash_root};
use rattle_ssz::glue::Native;
use std::ops::{Deref, DerefMut};

fn size<T: Native>(x: &T, minimal: bool) -> usize {
    x.size(minimal).unwrap_or_else(|e| panic!("this {} has no encoding: {e}", std::any::type_name::<T>()))
}

macro_rules! traits {
    ([$($generics:tt)*] $t:ty, $native:ty, $minimal:expr, |$x:ident| $inner:expr, $wrap:expr) => {
        impl<$($generics)*> Encode for $t {
            fn is_ssz_fixed_len() -> bool { <$native>::width($minimal).is_some() }
            fn ssz_fixed_len() -> usize { <$native>::width($minimal).unwrap_or(crate::BYTES_PER_LENGTH_OFFSET) }
            fn ssz_bytes_len(&self) -> usize { let $x = self; size($inner, $minimal) }
            fn ssz_append(&self, buf: &mut Vec<u8>) {
                let $x = self;
                buf.reserve(size($inner, $minimal));
                $inner.write($minimal, buf)
            }
        }
        impl<$($generics)*> Decode for $t {
            fn is_ssz_fixed_len() -> bool { <$native>::width($minimal).is_some() }
            fn ssz_fixed_len() -> usize { <$native>::width($minimal).unwrap_or(crate::BYTES_PER_LENGTH_OFFSET) }
            fn from_ssz_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
                <$native>::read(bytes, $minimal).map($wrap).map_err(crate::decode::invalid)
            }
        }
        impl<$($generics)*> TreeHash for $t {
            fn tree_hash_type() -> TreeHashType { TreeHashType::Container }
            fn tree_hash_packed_encoding(&self) -> PackedEncoding { unreachable!("a container is never packed") }
            fn tree_hash_packing_factor() -> usize { unreachable!("a container is never packed") }
            fn tree_hash_root(&self) -> Hash256 { let $x = self; hash_root(size($inner, $minimal), |h| $inner.plan($minimal, h)) }
            fn tree_hash_node(&self, h: &mut Hasher) -> Node {
                let $x = self;
                size($inner, $minimal);
                $inner.plan($minimal, h)
            }
        }
    };
}

macro_rules! both {
    ($($fork:ident::$t:ident)*) => {$(
        traits!([] rattle_ssz::structs::$fork::$t, rattle_ssz::structs::$fork::$t, false, |x| x, |x| x);
    )*};
}
include!("native_types.rs");

macro_rules! preset {
    ($(#[$doc:meta])* $name:ident, $minimal:expr) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub struct $name<T>(pub T);

        impl<T> Deref for $name<T> {
            type Target = T;
            fn deref(&self) -> &T { &self.0 }
        }
        impl<T> DerefMut for $name<T> {
            fn deref_mut(&mut self) -> &mut T { &mut self.0 }
        }
        impl<T> From<T> for $name<T> {
            fn from(x: T) -> $name<T> { $name(x) }
        }
        traits!([T: Native] $name<T>, T, $minimal, |x| &x.0, $name);
    };
}
preset!(
    /// One of rattle-ssz's structs under the mainnet preset.
    Mainnet, false
);
preset!(
    /// One of rattle-ssz's structs under the minimal preset.
    Minimal, true
);
