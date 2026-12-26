//! What src/cached/threads.rt uses of Rattle's `pool` crate (compiler/pool), for rustc. Trusted, not proved: in a proved
//! build, `map`'s contract is a theorem.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

pub struct Pool {
    threads: usize,
}

impl Pool {
    /// The caller of `map` is one of the `threads`.
    pub fn new(threads: usize) -> Pool {
        Pool { threads }
    }

    /// Calls `f` on each input, in any order and on any thread, and returns the outputs in order. Where the system
    /// refuses a thread, the others do its work.
    pub fn map<T: Sync, U: Send, F: Fn(&T) -> U + Sync>(&self, inputs: &[T], f: F) -> Vec<U> {
        let helpers = self.threads.min(inputs.len()).saturating_sub(1);
        if helpers == 0 {
            return inputs.iter().map(f).collect();
        }
        let next = AtomicUsize::new(0);
        let work = || {
            let mut done = Vec::new();
            loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                match inputs.get(i) {
                    Some(input) => done.push((i, f(input))),
                    None => return done,
                }
            }
        };
        let mut outputs = thread::scope(|scope| {
            let mut started = Vec::with_capacity(helpers);
            for _ in 0..helpers {
                match thread::Builder::new().spawn_scoped(scope, &work) {
                    Ok(handle) => started.push(handle),
                    Err(_) => break,
                }
            }
            let mut outputs = work();
            for handle in started {
                match handle.join() {
                    Ok(some) => outputs.extend(some),
                    Err(panic) => std::panic::resume_unwind(panic),
                }
            }
            outputs
        });
        outputs.sort_unstable_by_key(|(i, _)| *i);
        outputs.into_iter().map(|(_, output)| output).collect()
    }
}

/// What src/streaming.rt uses of Rattle's `std::algebra`: ghost state, which does nothing there either.
pub mod algebra {
    pub unsafe trait Algebra {}

    pub struct Element<A>(std::marker::PhantomData<A>);

    impl<A: Algebra> Element<A> {
        pub fn new() -> Self {
            Element(std::marker::PhantomData)
        }
    }
}
