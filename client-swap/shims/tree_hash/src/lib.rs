//! `tree_hash`'s names over rattle-ssz-client, so that a client and its dependencies change over with one
//! `[patch.crates-io]`.

pub use rattle_ssz_client::{
    BYTES_PER_CHUNK, Error, Error as ProgressiveMerkleHasherError, HASHSIZE, Hash256, Hasher, MAX_UNION_SELECTOR, MerkleHasher,
    Node, PackedEncoding, ProgressiveMerkleHasher, SMALLVEC_SIZE, Schema, TreeHash, TreeHashType, hash_root, list_node, merkle_root,
    merkleize_padded, mix_in_active_fields, mix_in_length, mix_in_selector, packed, progressive_list_node, vector_node,
};

#[doc(hidden)]
pub use rattle_ssz_client::{NoSchema, SchemaOf};

pub mod impls {
    pub use rattle_ssz_client::bitfield_bytes_tree_hash_root;
}
