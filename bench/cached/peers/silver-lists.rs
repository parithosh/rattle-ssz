use silver_state_hashing::{B256, HashFormat, SharedList, SszScalar, TreeSpec};
use std::time::Instant;

#[cfg(feature = "mimalloc")]
#[global_allocator]
static ALLOC: mimalloc::MiMalloc = mimalloc::MiMalloc;

struct Balances;
impl TreeSpec for Balances { type Val = u64; type Page = [B256; 16]; const SSZ_LIMIT: usize = 1 << 40; }
struct Flags;
impl TreeSpec for Flags { type Val = u8; type Page = [B256; 256]; const SSZ_LIMIT: usize = 1 << 40; }

const N: usize = 2_425_626;
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) }
    fn below(&mut self, n: usize) -> usize { (self.next() >> 24) as usize % n }
}
fn ms(t: Instant) -> f64 { t.elapsed().as_nanos() as f64 / 1e6 }
fn show(name: &str, mut v: Vec<f64>) {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("{:<34} {:>9.4} ms  ({:.4} to {:.4})", name, v[v.len() / 2], v[0], v[v.len() * 3 / 4]);
}
fn round<C: TreeSpec, F: Fn(u64) -> C::Val>(name: &str, base: &SharedList<C>, k: usize, rounds: usize, f: F) {
    let mut r = Rng(0x9e37_79b9_7f4a_7c15);
    let mut cur = base.clone();
    let mut v = Vec::new();
    let mut w = Vec::new();
    for _ in 0..rounds {
        let at: Vec<(usize, u64)> = (0..k).map(|i| (if k == N { i } else { r.below(N) }, r.next())).collect();
        let mut next = cur.clone();
        let t = Instant::now();
        for (i, x) in at.iter() { next.set(*i, f(*x)).unwrap(); }
        w.push(ms(t));
        next.commit();
        next.hash_root();
        v.push(ms(t));
        cur = next;
    }
    show(name, v);
    show("  of which writes", w);
    println!("{:02x?}", &cur.hash_root()[..4]);
}

fn build<C: TreeSpec>(name: &str, items: &[C::Val]) -> SharedList<C> where C::Val: SszScalar {
    let mut v = Vec::new();
    for _ in 0..7 { let t = Instant::now(); let l = SharedList::<C>::new(items, HashFormat::Fixed).unwrap(); std::hint::black_box(l.hash_root()); v.push(ms(t)); }
    show(name, v);
    SharedList::new(items, HashFormat::Fixed).unwrap()
}

fn main() {
    let mut r = Rng(1);
    let b: Vec<u64> = (0..N).map(|_| 32_000_000_000 + r.next() % 1_000_000).collect();
    let p: Vec<u8> = (0..N).map(|_| (r.next() % 8) as u8).collect();
    let bl = build::<Balances>("build and root, balances", &b);
    round("1 balance", &bl, 1, 301, |x| 32_000_000_000 + x % 1_000_000);
    round("529 balances", &bl, 529, 51, |x| 32_000_000_000 + x % 1_000_000);
    round("all balances", &bl, N, 9, |x| 32_000_000_000 + x % 1_000_000);
    let pl = build::<Flags>("build and root, participation", &p);
    round("21,322 flags", &pl, 21_322, 51, |x| (x % 8) as u8);
}
