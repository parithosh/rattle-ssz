//! Long wire bytes made of a short pattern, under a memory and stack budget. libFuzzer's -timeout bounds the time.

use crate::generate::{F, Tape};
use crate::heap::measure;
use crate::model::{self, T};
use crate::{check, checks, describe, hex, schema};
use ssz::Schema;

/// Bytes of heap an operation may hold for each byte of the wire and level of the type. The library states no bound.
/// These are above what its value and tree representations need, so passing one is worth a look: a value takes 32 to 48
/// bytes and its slices as much again, and a root holds every node up to the limit's depth, 64 for a one-byte list.
const CODEC: usize = 200;
const ROOT: usize = 2000;
/// And bytes it may ask for in all, which is work done, held or not.
const ASKED: usize = 10_000;
/// The stack for a case: about the least that a Rust thread or a Go caller has to spare.
const STACK: u64 = 640 << 10;

/// Leaves the process this much stack from here on. The case runs on the main thread, so that a crash report shows the
/// calls that led to it and not a thread's start.
pub fn limit_stack() {
    const RLIMIT_STACK: i32 = 3;
    unsafe extern "C" {
        fn getrlimit(what: i32, limits: *mut [u64; 2]) -> i32;
        fn setrlimit(what: i32, limits: *const [u64; 2]) -> i32;
    }
    let mut limits = [0; 2];
    let done = unsafe {
        getrlimit(RLIMIT_STACK, &mut limits);
        limits[0] = STACK;
        setrlimit(RLIMIT_STACK, &limits)
    };
    assert_eq!(done, 0, "no stack limit");
}

/// The levels of a type, and the slots of its progressive containers: each slot, active or not, is a node of a root.
fn depth(t: &T) -> usize {
    match t {
        T::Progressive(t, slots) => 1 + slots.len() + depth(t),
        T::Vector(t, _) | T::List(t, _) => 1 + depth(t),
        T::Container(ts) => 1 + ts.iter().map(depth).max().unwrap_or(0),
        T::Union(ts) | T::Compatible(ts) => 1 + ts.iter().map(|t| depth(&t.1)).max().unwrap_or(0),
        _ => 1,
    }
}

fn nodes(t: &T) -> usize {
    match t {
        T::Vector(t, _) | T::List(t, _) | T::Progressive(t, _) => 1 + nodes(t),
        T::Container(ts) => 1 + ts.iter().map(nodes).sum::<usize>(),
        T::Union(ts) | T::Compatible(ts) => 1 + ts.iter().map(|t| nodes(&t.1)).sum::<usize>(),
        _ => 1,
    }
}

/// A list of one item over and over, empty if the item may be, or the input tiled.
fn wire(tape: &mut Tape, t: &T) -> Vec<u8> {
    let goal = 1 << (8 + tape.below(9));
    let bytes = match t {
        T::List(item, _) if tape.chance(80) => {
            let one = (0..4).map(|_| { let v = tape.value(item, &mut 2); model::encode(item, &v).unwrap() }).min_by_key(Vec::len).unwrap();
            let slot = if model::is_variable(item) { 4 } else { 0 };
            let n = goal / (one.len() + slot).max(1);
            let mut out: Vec<u8> = if slot == 0 { vec![] } else { (0..n).flat_map(|i| ((4 * n + i * one.len()) as u32).to_le_bytes()).collect() };
            for _ in 0..n { out.extend(&one); }
            out
        }
        _ => {
            let mut pattern = tape.rest();
            if pattern.is_empty() { pattern.push(4); }
            pattern.iter().copied().cycle().take(goal).collect()
        }
    };
    if !tape.has(F::Mutate) { return bytes; }
    let mut bytes = bytes;
    tape.mutate(&mut bytes);
    bytes
}

pub fn run(data: &[u8]) {
    let mut tape = Tape::new(data);
    let mut t = tape.ty();
    if !matches!(t, T::List(..)) && tape.chance(70) && t != T::None { t = T::List(Box::new(t), 1 << 40); }
    if !model::legal(&t) || checks::least(&t) > 1 << 12 { return; }
    let s = schema(&t);
    let bytes = wire(&mut tape, &t);
    describe(|| format!("{} type={t:?} wire of {}={}", tape.features(), bytes.len(), hex(&bytes[..bytes.len().min(2000)])));
    let room = (bytes.len() + 64 + nodes(&t)) * (1 + depth(&t));
    let bound = |what: &str, most: usize, held: usize, asked: usize| {
        check!(HEAP_HELD, held <= most * room, "{what} holds {held} bytes for {} of wire", bytes.len());
        check!(HEAP_ASKED, asked <= ASKED * room, "{what} allocates {asked} bytes in all for {} of wire", bytes.len());
    };
    let (v, held, asked) = measure(|| s.decode(&bytes));
    bound("decode", CODEC, held, asked);
    let (p, held, asked) = measure(|| s.unpack(&bytes).ok().map(|p| p.hash_tree_root()));
    bound("unpack and root", ROOT, held, asked);
    let (d, held, asked) = measure(|| { let mut d = s.stream_decoder(); d.feed(&bytes).unwrap(); d.finish() });
    bound("stream", CODEC, held, asked);
    check!(STREAM_VALUE, d.as_ref().ok() == v.as_ref().ok(), "StreamDecoder differs from decode");
    let Ok(v) = v else { return };
    let (b, held, asked) = measure(|| s.encode(&v));
    bound("encode", CODEC, held, asked);
    check!(DEC_CANON, b.as_ref() == Ok(&bytes), "re-encodes differently");
    let root = tree(&s, &v, &bound);
    check!(PACK_ROOT, p.is_none_or(|p| p == root), "packed and value roots differ");
}

fn tree(s: &Schema, v: &ssz::Value, bound: &impl Fn(&str, usize, usize, usize)) -> model::Root {
    let (root, held, asked) = measure(|| s.hash_tree_root(v).unwrap());
    bound("tree", ROOT, held, asked);
    root
}
