//! Eight lanes of `u32` in plain Rust, for stable compilers: the part of `core::simd::u32x8` that the proved bodies use.
//! TRUSTED: the proofs are about `core::simd::u32x8`, and nothing proves that this does the same.
use core::ops::{Add, BitAnd, BitXor, Index, Not, Shl, Shr};

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C, align(32))]
pub struct u32x8([u32; 8]);

impl u32x8 {
    #[inline(always)]
    pub fn splat(x: u32) -> Self { Self([x; 8]) }
    #[inline(always)]
    pub fn from_array(a: [u32; 8]) -> Self { Self(a) }
    #[inline(always)]
    pub fn to_array(self) -> [u32; 8] { self.0 }
    #[inline(always)]
    pub fn from_slice(s: &[u32]) -> Self { Self(s[..8].try_into().unwrap()) }
    #[inline(always)]
    pub fn copy_to_slice(self, s: &mut [u32]) { s[..8].copy_from_slice(&self.0) }
}

macro_rules! ops {
    ($($t:ident $f:ident |$a:ident, $b:ident| $e:expr;)*) => {$(
        impl $t for u32x8 {
            type Output = Self;
            #[inline(always)]
            fn $f(self, o: Self) -> Self {
                Self(core::array::from_fn(|i| { let ($a, $b) = (self.0[i], o.0[i]); $e }))
            }
        }
    )*};
}
ops! {
    Add add |a, b| a.wrapping_add(b);
    BitAnd bitand |a, b| a & b;
    BitXor bitxor |a, b| a ^ b;
    Shl shl |a, b| a.wrapping_shl(b);
    Shr shr |a, b| a.wrapping_shr(b);
}

impl Not for u32x8 {
    type Output = Self;
    #[inline(always)]
    fn not(self) -> Self { Self(self.0.map(|x| !x)) }
}

impl Index<usize> for u32x8 {
    type Output = u32;
    #[inline(always)]
    fn index(&self, i: usize) -> &u32 { &self.0[i] }
}
