//! Which hash the processor suits. The packaged crate has this file in place of src/lanes.rs, whose choice is made when
//! the crate is built.

pub(crate) use crate::sha256::kernels::{singles, wide};
