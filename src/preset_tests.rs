use super::*;
use crate::preset::Preset;
use crate::structs::fulu;

/// A bit vector over a preset file's own number, which tools/check-presets.sh tests more widely: 60 bits take 8 bytes, whose
/// upper 4 bits must be 0. The minimal preset has 32 bits.
#[test]
fn custom_bits_have_their_own_padding() {
    let preset = Preset::load(b"SYNC_COMMITTEE_SIZE: 60\n", &Preset::MINIMAL).unwrap();
    let mut bytes = vec![0u8; 8 + 96];
    bytes[7] = 0x0f;
    let sync = fulu::SyncAggregate::ssz_decode_with(&bytes, &preset).unwrap();
    assert_eq!(sync.ssz_encode_with(&preset).unwrap(), bytes);
    assert!(sync.ssz_encode(true).is_err() && sync.hash_tree_root(false).is_err());
    bytes[7] = 0x1f;
    assert!(fulu::SyncAggregate::ssz_decode_with(&bytes, &preset).is_err());
    assert!(Preset::load(b"SYNC_COMMITTEE_SIZE: 3\n", &Preset::MINIMAL).is_err());
}
