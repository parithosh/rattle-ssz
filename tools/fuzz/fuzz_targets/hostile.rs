#![no_main]
//! Long, repetitive wire bytes under a budget of heap and stack.
#[global_allocator]
static ALLOCATOR: ssz_fuzz::heap::Counting = ssz_fuzz::heap::Counting;
libfuzzer_sys::fuzz_target!(init: { ssz_fuzz::name_panics(); ssz_fuzz::hostile::limit_stack() }, |data: &[u8]| ssz_fuzz::hostile::run(data));
