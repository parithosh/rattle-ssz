//! SHA-256 of pairs of nodes, by the fastest instructions that the processor turns out to have.
//!
//! TRUSTED, NOT PROVED. Only the crate that tools/package-crate.sh writes for rustc has this file; a Rattle build never
//! sees it. `pair`, `pairs`, `single` and `digests16` stand in front of the bodies of the same names in src/sha256.rt,
//! which Rattle proves and which this crate keeps as `proved_…`. They must return what those return. The tests below
//! compare them.
//!
//! | Processor has | One pair | Many pairs |
//! |---|---|---|
//! | AVX-512 (F and BW) | SHA extensions, or the proved body | `avx512.rs`: the instructions that Rattle proves |
//! | SHA extensions, on x86-64 or ARM64 | those | those, two pairs at a time |
//! | AVX2 | the proved body | eight lanes |
//! | none of these | the proved body | the proved body, a pair at a time |

use super::{Batch, K, Root, Word, proved_pair};
use std::sync::OnceLock;

#[cfg(target_arch = "x86_64")]
#[path = "avx512.rs"]
mod avx512;

/// The module with a kernel, `sha`, for this architecture's SHA extensions.
#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
use arm as native;
#[cfg(target_arch = "x86_64")]
use x86 as native;

/// What to use, out of what the processor has.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Cpu { sha: bool, avx512: bool, avx2: bool }

#[inline(always)]
fn cpu() -> Cpu {
    static CPU: OnceLock<Cpu> = OnceLock::new();
    *CPU.get_or_init(detect)
}

fn detect() -> Cpu {
    #[cfg(target_arch = "x86_64")]
    let cpu = Cpu {
        sha: is_x86_feature_detected!("sha") && is_x86_feature_detected!("ssse3") && is_x86_feature_detected!("sse4.1"),
        avx512: is_x86_feature_detected!("avx512f") && is_x86_feature_detected!("avx512bw"),
        avx2: is_x86_feature_detected!("avx2"),
    };
    #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
    let cpu = Cpu { sha: std::arch::is_aarch64_feature_detected!("sha2"), avx512: false, avx2: false };
    #[cfg(not(any(target_arch = "x86_64", all(target_arch = "aarch64", target_endian = "little"))))]
    let cpu = Cpu { sha: false, avx512: false, avx2: false };
    // For tests and benchmarks: RATTLE_SSZ_KERNELS=sha,avx512 leaves out what it doesn't name.
    #[cfg(feature = "pick-kernels")]
    if let Ok(names) = std::env::var("RATTLE_SSZ_KERNELS") {
        let on = |name| names.split(',').any(|n| n == name);
        return Cpu { sha: cpu.sha && on("sha"), avx512: cpu.avx512 && on("avx512"), avx2: cpu.avx2 && on("avx2") };
    }
    cpu
}

/// Whether batches go sixteen pairs at a time through `digests16`, and not eight through `pairs`.
#[inline(always)]
pub(crate) fn wide() -> bool { cpu().avx512 || cpu().sha }

/// The largest batch that takes less time one pair after another: from the time of each kernel, whose batches cost the
/// same however few pairs they hold. On an Ice Lake Xeon a pair takes 95 ns with the SHA extensions and 480 with the
/// proved body, sixteen take 790 with AVX-512 and 1220 with the SHA extensions, and eight take 720 with AVX2.
/// An Apple M6 runs independent pairs side by side by itself: 14 take 382 ns one after another and 454 as a batch, and a
/// full 16 take the same either way. No server ARM has been timed.
#[inline(always)]
pub(crate) fn singles() -> usize {
    match cpu() {
        Cpu { avx512: true, sha: true, .. } => 8,
        Cpu { avx512: true, .. } => 1,
        Cpu { sha: true, .. } => if cfg!(target_arch = "aarch64") { 15 } else { 12 },
        Cpu { avx2: true, .. } => 1,
        _ => 16,
    }
}

#[inline]
pub(crate) fn pair(left: Root, right: Root) -> Root {
    #[cfg(any(target_arch = "x86_64", all(target_arch = "aarch64", target_endian = "little")))]
    if cpu().sha {
        // SAFETY: the processor has these instructions.
        return unsafe { native::sha([(&left, &right)]) }[0];
    }
    proved_pair(left, right)
}

/// `kw` is room that only the proved body needs.
#[inline]
pub(crate) fn single(left: &Root, right: &Root, _kw: &mut [u32; 64], _table: &[u32; 144], out: &mut Root) {
    *out = pair(*left, *right);
}

pub fn pairs(left: &[Root; 8], right: &[Root; 8], pad: &[Word; 64]) -> Batch {
    #[cfg(target_arch = "x86_64")]
    if cpu().avx2 {
        // SAFETY: the processor has these instructions.
        return unsafe { x86::eight(left, right) };
    }
    super::proved_pairs(left, right, pad)
}

/// `sched` is room, and holds the messages' schedules only after the AVX-512 kernel and the proved body.
pub(crate) fn digests16(rows: &[u8; 1024], sched: &mut [u32; 1024], start: &[u32; 128], pad: &[u32; 1024], tail: &[u32; 144], out: &mut [u8; 512]) {
    #[cfg(target_arch = "x86_64")]
    if cpu().avx512 {
        // SAFETY: the processor has these instructions, and the arrays have the lengths that they read and write.
        return unsafe { avx512::digests16(rows, sched, start, pad, tail, out) };
    }
    #[cfg(any(target_arch = "x86_64", all(target_arch = "aarch64", target_endian = "little")))]
    if cpu().sha {
        let (roots, _) = rows.as_chunks::<32>();
        for lane in (0..16).step_by(2) {
            // SAFETY: the processor has these instructions.
            let two = unsafe { native::sha([0, 2].map(|n| (&roots[2 * lane + n], &roots[2 * lane + n + 1]))) };
            super::put_root(out, 32 * slot(lane), &two[0]);
            super::put_root(out, 32 * slot(lane + 1), &two[1]);
        }
        return;
    }
    super::proved_digests16(rows, sched, start, pad, tail, out)
}

/// Where `digests16` leaves a lane's digest, counted in digests.
fn slot(lane: usize) -> usize { 4 * (lane % 4) + lane / 4 }

#[cfg(target_arch = "x86_64")]
mod x86 {
    use super::{Batch, K, Root, Word};
    use crate::sha256::{IV, TAIL16};
    use core::arch::x86_64::*;

    #[inline]
    #[target_feature(enable = "sse2")]
    fn load(words: &[u32], at: usize) -> __m128i {
        let four: &[u32; 4] = words[at..at + 4].try_into().unwrap();
        // SAFETY: `four` is sixteen bytes.
        unsafe { _mm_loadu_si128(four.as_ptr().cast()) }
    }

    /// Four rounds of every stream, whose state is a, b, e, f and c, d, g, h, the first of each in the highest lane.
    #[inline]
    #[target_feature(enable = "sha,ssse3,sse4.1")]
    fn four<const N: usize>(s: &mut [(__m128i, __m128i); N], kw: [__m128i; N]) {
        for n in 0..N {
            let (abef, cdgh) = s[n];
            let cdgh = _mm_sha256rnds2_epu32(cdgh, abef, kw[n]);
            s[n] = (_mm_sha256rnds2_epu32(abef, cdgh, _mm_shuffle_epi32::<0x0E>(kw[n])), cdgh);
        }
    }

    /// The hashes of `N` pairs, their rounds side by side.
    #[target_feature(enable = "sha,ssse3,sse4.1")]
    pub(super) fn sha<const N: usize>(pairs: [(&Root, &Root); N]) -> [Root; N] {
        let swap = _mm_set_epi8(12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3);
        // SAFETY: each root is thirty-two bytes.
        let mut w = pairs.map(|(l, r)| unsafe {
            [l.as_ptr(), l.as_ptr().add(16), r.as_ptr(), r.as_ptr().add(16)]
                .map(|p| _mm_shuffle_epi8(_mm_loadu_si128(p.cast()), swap))
        });
        let [a, b, c, d, e, f, g, h] = IV.map(|x| x as i32);
        let start = (_mm_set_epi32(a, b, e, f), _mm_set_epi32(c, d, g, h));
        let mut s = [start; N];
        // Written out, sixteen times four rounds, so that every vector stays in a register.
        macro_rules! groups {
            ($($i:literal)*) => {$(
                if $i >= 4 {
                    for n in 0..N {
                        let [w0, w1, w2, w3] = [w[n][$i % 4], w[n][($i + 1) % 4], w[n][($i + 2) % 4], w[n][($i + 3) % 4]];
                        let sum = _mm_add_epi32(_mm_sha256msg1_epu32(w0, w1), _mm_alignr_epi8::<4>(w3, w2));
                        w[n][$i % 4] = _mm_sha256msg2_epu32(sum, w3);
                    }
                }
                let k = load(&K, 4 * $i);
                four(&mut s, core::array::from_fn(|n| _mm_add_epi32(w[n][$i % 4], k)));
            )*};
        }
        groups!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15);
        let mid = s.map(|(x, y)| (_mm_add_epi32(x, start.0), _mm_add_epi32(y, start.1)));
        s = mid;
        macro_rules! padding {
            ($($i:literal)*) => {$( four(&mut s, [load(&TAIL16, 4 * $i); N]); )*};
        }
        padding!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15);
        core::array::from_fn(|n| {
            let abef = _mm_shuffle_epi32::<0x1B>(_mm_add_epi32(s[n].0, mid[n].0));
            let cdgh = _mm_shuffle_epi32::<0x1B>(_mm_add_epi32(s[n].1, mid[n].1));
            let mut out = [0; 32];
            // SAFETY: `out` is thirty-two bytes.
            unsafe {
                _mm_storeu_si128(out.as_mut_ptr().cast(), _mm_shuffle_epi8(_mm_unpacklo_epi64(abef, cdgh), swap));
                _mm_storeu_si128(out.as_mut_ptr().add(16).cast(), _mm_shuffle_epi8(_mm_unpackhi_epi64(abef, cdgh), swap));
            }
            out
        })
    }

    macro_rules! rotate {
        ($x:expr, $n:literal) => { _mm256_or_si256(_mm256_srli_epi32::<$n>($x), _mm256_slli_epi32::<{ 32 - $n }>($x)) };
    }
    macro_rules! xor3 {
        ($a:expr, $b:expr, $c:expr) => { _mm256_xor_si256(_mm256_xor_si256($a, $b), $c) };
    }

    #[inline]
    #[target_feature(enable = "avx2")]
    fn rounds(state: [__m256i; 8], kw: impl Fn(usize) -> __m256i) -> [__m256i; 8] {
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for i in 0..64 {
            let s1 = xor3!(rotate!(e, 6), rotate!(e, 11), rotate!(e, 25));
            let choice = _mm256_xor_si256(g, _mm256_and_si256(e, _mm256_xor_si256(f, g)));
            let t = _mm256_add_epi32(_mm256_add_epi32(h, kw(i)), _mm256_add_epi32(s1, choice));
            let s0 = xor3!(rotate!(a, 2), rotate!(a, 13), rotate!(a, 22));
            let most = _mm256_or_si256(_mm256_and_si256(a, b), _mm256_and_si256(c, _mm256_or_si256(a, b)));
            (h, g, f, e, d, c, b, a) = (g, f, e, _mm256_add_epi32(d, t), c, b, a, _mm256_add_epi32(t, _mm256_add_epi32(s0, most)));
        }
        let v = [a, b, c, d, e, f, g, h];
        core::array::from_fn(|i| _mm256_add_epi32(state[i], v[i]))
    }

    /// Word i of every row in vector i.
    #[inline]
    #[target_feature(enable = "avx2")]
    fn turn(rows: &[Root; 8]) -> [__m256i; 8] {
        let swap = _mm256_broadcastsi128_si256(_mm_set_epi8(12, 13, 14, 15, 8, 9, 10, 11, 4, 5, 6, 7, 0, 1, 2, 3));
        // SAFETY: each root is thirty-two bytes.
        let r = rows.each_ref().map(|r| _mm256_shuffle_epi8(unsafe { _mm256_loadu_si256(r.as_ptr().cast()) }, swap));
        let two: [_; 4] = core::array::from_fn(|i| (_mm256_unpacklo_epi32(r[2 * i], r[2 * i + 1]), _mm256_unpackhi_epi32(r[2 * i], r[2 * i + 1])));
        let quarter = |i: usize| [
            _mm256_unpacklo_epi64(two[i].0, two[i + 1].0), _mm256_unpackhi_epi64(two[i].0, two[i + 1].0),
            _mm256_unpacklo_epi64(two[i].1, two[i + 1].1), _mm256_unpackhi_epi64(two[i].1, two[i + 1].1),
        ];
        let (low, high) = (quarter(0), quarter(2));
        core::array::from_fn(|i| {
            if i < 4 { _mm256_permute2x128_si256::<0x20>(low[i], high[i]) } else { _mm256_permute2x128_si256::<0x31>(low[i - 4], high[i - 4]) }
        })
    }

    /// The hashes of eight pairs, a lane to each.
    #[target_feature(enable = "avx2")]
    pub(super) fn eight(left: &[Root; 8], right: &[Root; 8]) -> Batch {
        let zero = _mm256_setzero_si256();
        let mut w = [zero; 64];
        w[..8].copy_from_slice(&turn(left));
        w[8..16].copy_from_slice(&turn(right));
        for i in 16..64 {
            let (x, y) = (w[i - 15], w[i - 2]);
            let s0 = xor3!(rotate!(x, 7), rotate!(x, 18), _mm256_srli_epi32::<3>(x));
            let s1 = xor3!(rotate!(y, 17), rotate!(y, 19), _mm256_srli_epi32::<10>(y));
            w[i] = _mm256_add_epi32(_mm256_add_epi32(w[i - 16], w[i - 7]), _mm256_add_epi32(s0, s1));
        }
        let state = rounds(IV.map(|x| _mm256_set1_epi32(x as i32)), |i| _mm256_add_epi32(w[i], _mm256_set1_epi32(K[i] as i32)));
        let state = rounds(state, |i| _mm256_set1_epi32(TAIL16[i] as i32));
        state.map(|v| {
            let mut out = [0u32; 8];
            // SAFETY: `out` is thirty-two bytes.
            unsafe { _mm256_storeu_si256(out.as_mut_ptr().cast(), v) };
            Word::from_array(out)
        })
    }
}

#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
mod arm {
    use super::{K, Root};
    use crate::sha256::{IV, TAIL16};
    use core::arch::aarch64::*;

    #[inline]
    #[target_feature(enable = "neon")]
    fn load(words: &[u32], at: usize) -> uint32x4_t {
        let four: &[u32; 4] = words[at..at + 4].try_into().unwrap();
        // SAFETY: `four` is sixteen bytes.
        unsafe { vld1q_u32(four.as_ptr()) }
    }

    /// Four rounds of every stream, whose state is a to d and e to h, the first of each in the lowest lane.
    #[inline]
    #[target_feature(enable = "neon,sha2")]
    fn four<const N: usize>(s: &mut [(uint32x4_t, uint32x4_t); N], kw: [uint32x4_t; N]) {
        for n in 0..N {
            let (abcd, efgh) = s[n];
            s[n] = (vsha256hq_u32(abcd, efgh, kw[n]), vsha256h2q_u32(efgh, abcd, kw[n]));
        }
    }

    /// The hashes of `N` pairs, their rounds side by side.
    #[target_feature(enable = "neon,sha2")]
    pub(super) fn sha<const N: usize>(pairs: [(&Root, &Root); N]) -> [Root; N] {
        // SAFETY: each root is thirty-two bytes.
        let mut w = pairs.map(|(l, r)| unsafe {
            [l.as_ptr(), l.as_ptr().add(16), r.as_ptr(), r.as_ptr().add(16)]
                .map(|p| vreinterpretq_u32_u8(vrev32q_u8(vld1q_u8(p))))
        });
        let start = (load(&IV, 0), load(&IV, 4));
        let mut s = [start; N];
        // Written out, sixteen times four rounds, so that every vector stays in a register.
        macro_rules! groups {
            ($($i:literal)*) => {$(
                if $i >= 4 {
                    for n in 0..N {
                        let [w0, w1, w2, w3] = [w[n][$i % 4], w[n][($i + 1) % 4], w[n][($i + 2) % 4], w[n][($i + 3) % 4]];
                        w[n][$i % 4] = vsha256su1q_u32(vsha256su0q_u32(w0, w1), w2, w3);
                    }
                }
                let k = load(&K, 4 * $i);
                four(&mut s, core::array::from_fn(|n| vaddq_u32(w[n][$i % 4], k)));
            )*};
        }
        groups!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15);
        let mid = s.map(|(x, y)| (vaddq_u32(x, start.0), vaddq_u32(y, start.1)));
        s = mid;
        macro_rules! padding {
            ($($i:literal)*) => {$( four(&mut s, [load(&TAIL16, 4 * $i); N]); )*};
        }
        padding!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15);
        core::array::from_fn(|n| {
            let mut out = [0; 32];
            // SAFETY: `out` is thirty-two bytes.
            unsafe {
                vst1q_u8(out.as_mut_ptr(), vrev32q_u8(vreinterpretq_u8_u32(vaddq_u32(s[n].0, mid[n].0))));
                vst1q_u8(out.as_mut_ptr().add(16), vrev32q_u8(vreinterpretq_u8_u32(vaddq_u32(s[n].1, mid[n].1))));
            }
            out
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pairs from a fixed seed, and the edges: all zeros, all ones, and a single bit in each place.
    fn cases() -> Vec<[u8; 64]> {
        let mut seed = 0x9e3779b97f4a7c15u64;
        let mut next = || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; seed as u8 };
        let mut all = vec![[0; 64], [0xff; 64]];
        for bit in 0..512 { let mut c = [0; 64]; c[bit / 8] = 1 << (bit % 8); all.push(c); }
        while all.len() < 4096 { all.push(core::array::from_fn(|_| next())); }
        all
    }

    fn halves(c: &[u8; 64]) -> (Root, Root) { (c[..32].try_into().unwrap(), c[32..].try_into().unwrap()) }

    fn expect(c: &[u8; 64]) -> Root { let (l, r) = halves(c); proved_pair(l, r) }

    #[test]
    fn the_proved_pair_is_sha256() {
        // sha256 of sixty-four zero bytes, from FIPS 180-4 by way of the consensus specs' zero hashes.
        let want = [0xf5, 0xa5, 0xfd, 0x42, 0xd1, 0x6a, 0x20, 0x30, 0x27, 0x98, 0xef, 0x6e, 0xd3, 0x09, 0x97, 0x9b,
            0x43, 0x00, 0x3d, 0x23, 0x20, 0xd9, 0xf0, 0xe8, 0xea, 0x98, 0x31, 0xa9, 0x27, 0x59, 0xfb, 0x4b];
        assert_eq!(proved_pair([0; 32], [0; 32]), want);
    }

    #[test]
    fn the_chosen_kernels_agree_with_the_proved_bodies() {
        let cases = cases();
        for c in &cases {
            let (l, r) = halves(c);
            assert_eq!(pair(l, r), expect(c));
            assert_eq!(crate::pair(l, r), crate::proved_pair(l, r));
            assert_eq!(crate::sha256::hash1(&l, &r, &mut [0; 64]), expect(c));
        }
        for eight in cases.chunks_exact(8) {
            let (l, r) = (core::array::from_fn(|j| halves(&eight[j]).0), core::array::from_fn(|j| halves(&eight[j]).1));
            let pad = crate::sha256::padding();
            assert_eq!(pairs(&l, &r, &pad), crate::sha256::proved_pairs(&l, &r, &pad));
        }
        for sixteen in cases.chunks_exact(16) {
            let rows: [u8; 1024] = sixteen.as_flattened().try_into().unwrap();
            let run = |f: fn(&[u8; 1024], &mut [u32; 1024], &[u32; 128], &[u32; 1024], &[u32; 144], &mut [u8; 512])| {
                let mut out = [0; 512];
                f(&rows, &mut [7; 1024], &crate::sha256::START16, &crate::sha256::PADDING16, &crate::sha256::TAIL16, &mut out);
                out
            };
            let out = run(digests16);
            assert_eq!(out, run(crate::sha256::proved_digests16));
            for (j, c) in sixteen.iter().enumerate() { assert_eq!(crate::sha256::slot_root(&out, j), expect(c)); }
        }
    }

    /// The kernel for the SHA extensions, whichever kernels the crate has chosen.
    #[test]
    #[cfg(any(target_arch = "x86_64", all(target_arch = "aarch64", target_endian = "little")))]
    fn the_sha_kernel_agrees_with_the_proved_pair() {
        #[cfg(target_arch = "x86_64")]
        let has = is_x86_feature_detected!("sha");
        #[cfg(target_arch = "aarch64")]
        let has = std::arch::is_aarch64_feature_detected!("sha2");
        if !has { return; }
        for two in cases().chunks_exact(2) {
            let ((a, b), (c, d)) = (halves(&two[0]), halves(&two[1]));
            assert_eq!(unsafe { native::sha([(&a, &b), (&c, &d)]) }, [expect(&two[0]), expect(&two[1])]);
            assert_eq!(unsafe { native::sha([(&a, &b)]) }, [expect(&two[0])]);
        }
    }

    /// The other kernels that this processor can run.
    #[test]
    #[cfg(target_arch = "x86_64")]
    fn the_wide_kernels_agree_with_the_proved_pair() {
        let cases = cases();
        if is_x86_feature_detected!("avx2") {
            for eight in cases.chunks_exact(8) {
                let (l, r) = (core::array::from_fn(|j| halves(&eight[j]).0), core::array::from_fn(|j| halves(&eight[j]).1));
                let got = crate::sha256::extract_all(&unsafe { x86::eight(&l, &r) });
                assert_eq!(got, core::array::from_fn(|j| expect(&eight[j])));
            }
        }
        if is_x86_feature_detected!("avx512f") && is_x86_feature_detected!("avx512bw") {
            for sixteen in cases.chunks_exact(16) {
                let rows: [u8; 1024] = sixteen.as_flattened().try_into().unwrap();
                let (mut sched, mut out, mut proved, mut proved_out) = ([7; 1024], [0; 512], [9; 1024], [0; 512]);
                unsafe { avx512::digests16(&rows, &mut sched, &crate::sha256::START16, &crate::sha256::PADDING16, &crate::sha256::TAIL16, &mut out) };
                crate::sha256::proved_digests16(&rows, &mut proved, &crate::sha256::START16, &crate::sha256::PADDING16, &crate::sha256::TAIL16, &mut proved_out);
                assert_eq!((sched, out), (proved, proved_out));
            }
        }
    }
}
