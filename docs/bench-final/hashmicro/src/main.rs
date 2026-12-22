// Time of libssz's two-to-one hash: one pair alone, and a layer of 4096 pairs, per hash. Also the core's clock,
// from a chain of dependent adds (one cycle each).
use libssz_merkle::{Node, Sha256Hasher, Sha2Hasher};
use std::{hint::black_box, time::Instant};
fn best(n: u64, mut f: impl FnMut()) -> f64 {
    let mut t: Vec<f64> = (0..15).map(|_| { let s = Instant::now(); f(); s.elapsed().as_nanos() as f64 / n as f64 }).collect();
    t.sort_by(f64::total_cmp);
    t[7]
}
fn main() {
    let a: Vec<Node> = (0..8192u32).map(|i| { let mut n = [7u8; 32]; n[..4].copy_from_slice(&i.to_le_bytes()); n }).collect();
    let mut out = vec![[0u8; 32]; 4096];
    let zero = [0u8; 32];
    let one = best(200_000, || { let mut x = a[0]; for _ in 0..200_000 { x = Sha2Hasher.hash_pair(black_box(&x), &a[1]); } black_box(x); });
    let layer = best(4096 * 50, || for _ in 0..50 { Sha2Hasher.hash_layer(black_box(&a), &mut out, &zero); black_box(&out); });
    let clock = best(100_000_000, || { let mut x = 1u64; for _ in 0..100_000_000u64 { x = black_box_add(x); } black_box(x); });
    println!("hash_pair {one:.1} ns, hash_layer {layer:.1} ns per hash, clock {:.2} GHz", 1.0 / clock);
}
#[inline(always)]
fn black_box_add(x: u64) -> u64 { let mut y = x; unsafe { std::arch::asm!("add {0}, 1", inout(reg) y, options(nomem, nostack)); } y }
