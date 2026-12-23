use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;
use types::*;

struct Count;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { LIVE.fetch_add(l.size(), Relaxed); CALLS.fetch_add(1, Relaxed); unsafe { System.alloc(l) } }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { LIVE.fetch_sub(l.size(), Relaxed); CALLS.fetch_sub(1, Relaxed); unsafe { System.dealloc(p, l) } }
}
#[global_allocator]
static A: Count = Count;

type E = MainnetEthSpec;
fn ms(t: Instant) -> f64 { t.elapsed().as_nanos() as f64 / 1e6 }
fn median(mut v: Vec<f64>) -> f64 { v.sort_by(|a, b| a.partial_cmp(b).unwrap()); v[v.len() / 2] }

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let spec = E::default_spec();
    let pre = std::fs::read(format!("{dir}/state.ssz")).unwrap();
    let post = std::fs::read(format!("{dir}/post.ssz")).unwrap();
    println!("threads {}", rayon::current_num_threads());
    let (mut dec, mut first) = (vec![], vec![]);
    for _ in 0..3 {
        let t = Instant::now(); let mut s = BeaconState::<E>::from_ssz_bytes(&pre, &spec).unwrap(); dec.push(ms(t));
        let t = Instant::now(); black_box(s.update_tree_hash_cache().unwrap()); first.push(ms(t));
    }
    println!("decode {:.1} ms, first root {:.1} ms", median(dec), median(first));
    let m0 = LIVE.load(Relaxed); let c0 = CALLS.load(Relaxed);
    let mut a = BeaconState::<E>::from_ssz_bytes(&pre, &spec).unwrap();
    a.update_tree_hash_cache().unwrap();
    println!("whole state: {} bytes live in {} blocks", LIVE.load(Relaxed) - m0, CALLS.load(Relaxed) - c0);
    let n = a.validators().len();
    let mut b = BeaconState::<E>::from_ssz_bytes(&post, &spec).unwrap();
    let want = b.update_tree_hash_cache().unwrap();
    macro_rules! diff { ($f:ident) => { { let (x, y): (Vec<_>, Vec<_>) = (a.$f().iter().cloned().collect(), b.$f().iter().cloned().collect());
        y.into_iter().enumerate().filter(|(i, v)| x.get(*i) != Some(v)).collect::<Vec<_>>() } } }
    macro_rules! diffp { ($f:ident) => { { let (x, y): (Vec<_>, Vec<_>) = (a.$f().unwrap().iter().cloned().collect(), b.$f().unwrap().iter().cloned().collect());
        y.into_iter().enumerate().filter(|(i, v)| x.get(*i) != Some(v)).collect::<Vec<_>>() } } }
    let d_b = diff!(balances); let d_r = diff!(randao_mixes); let d_br = diff!(block_roots); let d_sr = diff!(state_roots);
    let d_c = diffp!(current_epoch_participation); let d_p = diffp!(previous_epoch_participation);
    println!("balances {}, current participation {}, previous {}", d_b.len(), d_c.len(), d_p.len());
    let mut same = vec![]; for _ in 0..200 { let t = Instant::now(); black_box(a.update_tree_hash_cache().unwrap()); same.push(ms(t)); }
    println!("unchanged root {:.1} us", 1000.0 * median(same));
    let mut cl = vec![]; for _ in 0..200 { let t = Instant::now(); let c = black_box(a.clone()); cl.push(ms(t)); drop(c); }
    println!("clone {:.1} us", 1000.0 * median(cl));
    let (mut w, mut h) = (vec![], vec![]);
    for _ in 0..15 {
        // The post state's small fields, with the large lists still the old ones.
        let mut c = b.clone();
        c.as_fulu_mut().unwrap().balances = a.as_fulu().unwrap().balances.clone(); c.as_fulu_mut().unwrap().randao_mixes = a.as_fulu().unwrap().randao_mixes.clone();
        c.as_fulu_mut().unwrap().block_roots = a.as_fulu().unwrap().block_roots.clone(); c.as_fulu_mut().unwrap().state_roots = a.as_fulu().unwrap().state_roots.clone();
        c.as_fulu_mut().unwrap().current_epoch_participation = a.as_fulu().unwrap().current_epoch_participation.clone();
        c.as_fulu_mut().unwrap().previous_epoch_participation = a.as_fulu().unwrap().previous_epoch_participation.clone();
        c.as_fulu_mut().unwrap().validators = a.as_fulu().unwrap().validators.clone();
        c.as_fulu_mut().unwrap().inactivity_scores = a.as_fulu().unwrap().inactivity_scores.clone();
        let t = Instant::now();
        for (i, v) in &d_b { *c.balances_mut().get_mut(*i).unwrap() = *v; }
        for (i, v) in &d_r { *c.randao_mixes_mut().get_mut(*i).unwrap() = *v; }
        for (i, v) in &d_br { *c.block_roots_mut().get_mut(*i).unwrap() = *v; }
        for (i, v) in &d_sr { *c.state_roots_mut().get_mut(*i).unwrap() = *v; }
        for (i, v) in &d_c { *c.current_epoch_participation_mut().unwrap().get_mut(*i).unwrap() = *v; }
        for (i, v) in &d_p { *c.previous_epoch_participation_mut().unwrap().get_mut(*i).unwrap() = *v; }
        w.push(ms(t));
        let t = Instant::now(); let r = c.update_tree_hash_cache().unwrap(); h.push(ms(t));
        assert_eq!(r, want);
    }
    { // One more state, a block later: only the lists that changed.
        let (m, k) = (LIVE.load(Relaxed), CALLS.load(Relaxed));
        let mut c = a.clone();
        for (i, v) in &d_b { *c.balances_mut().get_mut(*i).unwrap() = *v; }
        for (i, v) in &d_c { *c.current_epoch_participation_mut().unwrap().get_mut(*i).unwrap() = *v; }
        c.update_tree_hash_cache().unwrap();
        println!("a state one block later: {} more bytes in {} blocks", LIVE.load(Relaxed) - m, CALLS.load(Relaxed) - k);
    }
    println!("one block: writes {:.2} ms, root {:.2} ms", median(w), median(h));
    // 75,000 validators at scattered places, as `scattered` in ../src/main.rs writes them.
    let (mut w, mut h, mut b2, mut root) = (vec![], vec![], vec![], Hash256::ZERO);
    for _ in 0..15 {
        let mut c = a.clone();
        let t = Instant::now();
        for i in 0..75_000usize { c.validators_mut().get_mut(i * 2_654_435_761 % n).unwrap().effective_balance += 1_000_000_000; }
        w.push(ms(t));
        let u = Instant::now(); root = c.update_tree_hash_cache().unwrap(); h.push(ms(u)); b2.push(ms(t));
    }
    println!("75,000 validators: writes {:.2} ms, root {:.2} ms, both {:.2} ms, root {root:?}", median(w), median(h), median(b2));
    let mut e = a.clone();
    let t = Instant::now(); for i in 0..n { *e.balances_mut().get_mut(i).unwrap() += 1; } let w = ms(t);
    let t = Instant::now(); e.update_tree_hash_cache().unwrap(); println!("every balance: write {:.1} ms, root {:.1} ms", w, ms(t));
    // Memory of one list: what is freed when its last owner goes.
    macro_rules! freed { ($name:literal, $get:expr) => { { let (m, c) = (LIVE.load(Relaxed), CALLS.load(Relaxed)); $get; println!("{}: {:.1} bytes an item, {} blocks", $name, (m - LIVE.load(Relaxed)) as f64 / n as f64, c - CALLS.load(Relaxed)); } } }
    drop(e);
    freed!("validators", a.as_fulu_mut().unwrap().validators = Default::default());
    freed!("balances", a.as_fulu_mut().unwrap().balances = Default::default());
    freed!("inactivity scores", a.as_fulu_mut().unwrap().inactivity_scores = Default::default());
    freed!("current participation", a.as_fulu_mut().unwrap().current_epoch_participation = Default::default());
}
