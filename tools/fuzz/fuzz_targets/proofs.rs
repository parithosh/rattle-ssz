#![no_main]
//! Generalized indices and proof verification on arbitrary requests and proofs.
libfuzzer_sys::fuzz_target!(init: ssz_fuzz::name_panics(), |data: &[u8]| ssz_fuzz::proofs::run(data));
