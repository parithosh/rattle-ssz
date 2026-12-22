#![no_main]
//! Expressions, presets, extended types and views, each against a second implementation.
libfuzzer_sys::fuzz_target!(|data: &[u8]| ssz_fuzz::extras::run(data));
