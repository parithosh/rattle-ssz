#![no_main]
//! Random types, values and wire bytes through every path, against the independent model.
libfuzzer_sys::fuzz_target!(|data: &[u8]| ssz_fuzz::checks::random_schema(data));
