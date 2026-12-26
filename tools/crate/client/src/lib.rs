//! SSZ for a client's own types, over rattle-ssz's proved functions.
//!
//! The traits and macros have the names, signatures and attributes of `ethereum_ssz` and `tree_hash`, so that a client
//! ported from those keeps its structs. The derived code names the traits as `ssz::…` and `tree_hash::…`, so give this
//! crate both names in the root of each crate that derives them:
//!
//! ```ignore
//! extern crate rattle_ssz_client as ssz;
//! extern crate rattle_ssz_client as tree_hash;
//! use rattle_ssz_derive::{Decode, Encode, TreeHash};
//! ```
//!
//! A client whose dependencies use `ethereum_ssz` and `tree_hash` too can instead put this crate in their place for the
//! whole build, with the packages of those names in client-swap/shims and `[patch.crates-io]`.
//!
//! # What is proved, and what is not
//!
//! **Nothing in this crate is proved.** It calls these functions of rattle-ssz, which are proved in Rattle:
//!
//! | For | Proved |
//! |---|---|
//! | A container with a field of varying size | Splitting its bytes: the header, each offset, and that no byte is left over |
//! | A list | Its item count against its limit, and the split of items of varying size |
//! | Bit lists and bit vectors | Which bytes are one |
//! | Hashing | Packing, padding, merkleization (plain and progressive), length mix-ins, and that the order of hashing doesn't change the root |
//!
//! Trusted here and in rattle-ssz-derive, and tested against the proved structs:
//!
//! - that a derived type's fields are visited in order, each with its own type;
//! - the encoder: fields in place, offsets, then the parts at offsets;
//! - a container or list item whose fields all have one width: its length is checked, and its bytes are cut in order;
//! - the numbers, byte arrays and booleans, and how each fills a chunk;
//! - the bit field types, which are `ethereum_ssz`'s own;
//! - anything a client implements by hand.

mod bitfield;
#[cfg(feature = "context_deserialize")]
mod context_deserialize;
mod decode;
mod encode;
mod hash;
pub mod legacy;
mod native;
pub mod cached;
mod try_from_iter;
mod union_selector;

pub use bitfield::bitvector_dynamic::{BitVectorDynamic, Dynamic};
pub use bitfield::limited::LimitedProgressiveBitList;
pub use bitfield::progressive::{Progressive, ProgressiveBitList};
#[doc(hidden)]
pub use bitfield::{BitList, BitVector, Bitfield, BitfieldBehaviour, Error as BitfieldError, Fixed, Variable};
pub use decode::{
    Decode, DecodeError, SszDecoder, SszDecoderBuilder, decode_list, decode_list_of_variable_length_items, read_offset,
    split_container, split_union_bytes,
};
pub use encode::{ContainerEncoder, Encode, SszEncoder, encode_length, sequence_ssz_append, sequence_ssz_bytes_len};
#[doc(hidden)]
pub use hash::{NoSchema, SchemaOf};
pub use hash::{
    BYTES_PER_CHUNK, Error, HASHSIZE, Hash256, MerkleHasher, PackedEncoding, ProgressiveMerkleHasher, SMALLVEC_SIZE, TreeHash,
    TreeHashType, bitfield_bytes_tree_hash_root, hash_root, list_node, merkle_root, merkleize_padded, mix_in_active_fields,
    mix_in_length, mix_in_selector, packed, progressive_list_node, vector_node,
};
pub use native::{Mainnet, Minimal};
pub use rattle_ssz::Schema;
pub use rattle_ssz::glue::{Hasher, Node};
pub use try_from_iter::TryFromIter;
pub use union_selector::UnionSelector;

/// The bytes of an offset.
pub const BYTES_PER_LENGTH_OFFSET: usize = 4;
/// The largest offset.
pub const MAX_LENGTH_VALUE: usize = u32::MAX as usize;
/// The bytes of a union's selector.
pub const BYTES_PER_UNION_SELECTOR: usize = 1;
/// The largest selector.
pub const MAX_UNION_SELECTOR: u8 = 127;

/// `val.as_ssz_bytes()`.
pub fn ssz_encode<T: Encode>(val: &T) -> Vec<u8> { val.as_ssz_bytes() }
