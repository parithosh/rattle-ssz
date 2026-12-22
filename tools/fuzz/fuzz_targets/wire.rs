#![no_main]
//! Raw wire bytes of the types in `consensus`, behind one byte that picks the type.
libfuzzer_sys::fuzz_target!(init: ssz_fuzz::name_panics(), |data: &[u8]| ssz_fuzz::consensus::wire(data));
