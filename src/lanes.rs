//! Which way this build hashes a tree that has a level of more than eight pairs.

/// Whether this build runs the wide kernel's machine code. A build that doesn't keeps to the eight lanes, which are
/// faster than the kernel's body.
#[cfg(feature = "avx512")]
pub(crate) const WIDE: bool = true;
#[cfg(not(feature = "avx512"))]
pub(crate) const WIDE: bool = false;
