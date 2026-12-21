//! The measurement from bench/src/main.rs, shared by every competitor binary so
//! that arguments, validation, the doubling loop and the output line match it.

use std::hint::black_box;
use std::time::Instant;

pub struct Args {
    pub dir: String,
    pub case: String,
    pub expected: [u8; 32],
    pub operation: Option<String>,
}

/// `<res dir> <case> <htr hex> [op]`, parsed as bench/src/main.rs does.
pub fn args() -> Args {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap();
    let case = args.next().unwrap();
    let hex = args.next().unwrap();
    let mut expected = [0u8; 32];
    assert_eq!(hex.len(), 64);
    for i in 0..32 {
        expected[i] = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap();
    }
    Args { dir, case, expected, operation: args.next() }
}

/// The loop from bench/src/main.rs, unchanged.
pub fn measure<T, F: FnMut() -> T>(name: &str, mut run: F) -> T {
    let mut count = 1u64;
    loop {
        let start = Instant::now();
        let mut last = black_box(run());
        for _ in 1..count {
            last = black_box(run());
        }
        let nanos = start.elapsed().as_nanos() as u64;
        if nanos >= 1_000_000_000 {
            println!("{} {} {} ns/op", name, count, nanos / count);
            return last;
        }
        count *= 2;
    }
}

/// The same doubling loop for values that cache hash tree roots inside
/// themselves. Every call to `run` gets a value made by `fresh` that has never
/// been hashed, and only `run` is timed: `fresh` and dropping the value happen
/// with the clock stopped.
pub fn measure_fresh<V, T, S: FnMut() -> V, F: FnMut(&V) -> T>(
    name: &str,
    mut fresh: S,
    mut run: F,
) -> T {
    let mut count = 1u64;
    loop {
        let mut nanos = 0u64;
        let mut last = None;
        for _ in 0..count {
            let value = fresh();
            let start = Instant::now();
            let result = black_box(run(black_box(&value)));
            nanos += start.elapsed().as_nanos() as u64;
            last = Some(result);
            drop(value);
        }
        if nanos >= 1_000_000_000 {
            println!("{} {} {} ns/op", name, count, nanos / count);
            return last.unwrap();
        }
        count *= 2;
    }
}

/// How a library handles one fixture type.
pub struct Library<V, D, E, R> {
    /// Bytes to the library's native value.
    pub decode: D,
    /// The value to a new buffer.
    pub encode: E,
    /// The root the suite commits to (the message's root for blocks).
    pub root: R,
    /// True when the value caches roots, so HashTreeRoot must hash a value
    /// that was decoded afresh for each call.
    pub caches_roots: bool,
    pub _value: std::marker::PhantomData<V>,
}

pub fn library<V, D, E, R>(decode: D, encode: E, root: R, caches_roots: bool) -> Library<V, D, E, R>
where
    D: Fn(&[u8]) -> V,
    E: Fn(&V) -> Vec<u8>,
    R: Fn(&V) -> [u8; 32],
{
    Library { decode, encode, root, caches_roots, _value: std::marker::PhantomData }
}

/// Validate the fixture, then measure the requested operation, as
/// bench/src/main.rs does.
pub fn run<V, D, E, R>(args: &Args, library: Library<V, D, E, R>)
where
    D: Fn(&[u8]) -> V,
    E: Fn(&V) -> Vec<u8>,
    R: Fn(&V) -> [u8; 32],
{
    let Library { decode, encode, root, caches_roots, .. } = library;
    let expected = args.expected;
    let input = std::fs::read(format!("{}/{}.ssz", args.dir, args.case)).unwrap();
    let packed = decode(&input);
    assert_eq!(encode(&packed), input);
    assert_eq!(root(&packed), expected);
    println!("{} validated {} bytes", args.case, input.len());
    if let Some(operation) = &args.operation {
        match operation.as_str() {
            "Unmarshal" => {
                let result = measure(operation, || decode(black_box(&input)));
                assert_eq!(root(&result), expected);
            }
            "Marshal" => {
                let result = measure(operation, || encode(black_box(&packed)));
                assert_eq!(result, input);
            }
            "HashTreeRoot" => {
                // `packed` was hashed during validation above.
                drop(packed);
                let result = if caches_roots {
                    measure_fresh(operation, || decode(&input), |value| root(value))
                } else {
                    let packed = decode(&input);
                    measure(operation, || root(black_box(&packed)))
                };
                assert_eq!(result, expected);
            }
            // One block's life on a node: decode it, root it, write it back out, in one loop.
            "RoundTrip" => {
                drop(packed);
                let result = measure(operation, || {
                    let value = decode(black_box(&input));
                    let r = root(&value);
                    (r, encode(&value))
                });
                assert_eq!(result.0, expected);
                assert_eq!(result.1, input);
            }
            _ => panic!("unknown operation"),
        }
    }
}
