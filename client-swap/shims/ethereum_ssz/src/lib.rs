//! `ethereum_ssz`'s names over rattle-ssz-client, so that a client and its dependencies change over with one
//! `[patch.crates-io]`.

pub use rattle_ssz_client::{
    BYTES_PER_LENGTH_OFFSET, BYTES_PER_UNION_SELECTOR, BitList, BitVector, BitVectorDynamic, Bitfield, BitfieldBehaviour,
    BitfieldError, ContainerEncoder, Decode, DecodeError, Dynamic, Encode, Fixed, LimitedProgressiveBitList, MAX_LENGTH_VALUE, MAX_UNION_SELECTOR,
    Progressive, ProgressiveBitList, SszDecoder, SszDecoderBuilder, SszEncoder, TryFromIter, UnionSelector, Variable,
    cached, decode_list, decode_list_of_variable_length_items, encode_length, four_byte_option_impl, legacy, read_offset,
    sequence_ssz_append, sequence_ssz_bytes_len, split_container, split_union_bytes, ssz_encode,
};
