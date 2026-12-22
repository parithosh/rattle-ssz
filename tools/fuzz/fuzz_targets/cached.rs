#![no_main]
//! Cached lists, vectors and states against plain ones, with edits interleaved across clones.
libfuzzer_sys::fuzz_target!(init: ssz_fuzz::name_panics(), |data: &[u8]| ssz_fuzz::cached::run(data));
