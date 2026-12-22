//! An allocator that counts. A binary that measures the heap installs it as its global allocator.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

pub struct Counting;

static NOW: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static TOTAL: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        TOTAL.fetch_add(l.size(), Relaxed);
        PEAK.fetch_max(NOW.fetch_add(l.size(), Relaxed) + l.size(), Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        NOW.fetch_sub(l.size(), Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}

/// Runs `f`, and gives the most bytes it held at once and all the bytes it asked for.
pub fn measure<X>(f: impl FnOnce() -> X) -> (X, usize, usize) {
    let (held, asked) = (NOW.load(Relaxed), TOTAL.load(Relaxed));
    PEAK.store(held, Relaxed);
    let x = f();
    (x, PEAK.load(Relaxed) - held, TOTAL.load(Relaxed) - asked)
}
