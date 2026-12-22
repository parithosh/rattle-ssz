#![no_main]
//! Consensus and example types: schema paths, native structs, libssz and the model on the same bytes.
libfuzzer_sys::fuzz_target!(init: ssz_fuzz::name_panics(), |data: &[u8]| ssz_fuzz::consensus::run(data));
