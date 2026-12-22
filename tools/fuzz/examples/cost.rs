//! What hostile input costs: time, peak heap and stack as the input doubles. The proofs bound none of them.
//!
//!   cargo run --profile cost --example cost               every scenario, a table
//!   cargo run --profile cost --example cost NAME N [KB]   one run, on a stack of KB (default 8192)
//!
//! A scenario runs in a process of its own, so a stack overflow is a result and not the end.

use ssz::expr::{eval, load_preset};
use ssz::hashing::Sha256;
use ssz::structs::deneb::SignedBeaconBlock;
use ssz_fuzz::heap::{Counting, measure};
use ssz::{Json, Schema, Value, get_helper_indices};
use std::process::Command;
use std::time::Instant;

#[global_allocator]
static ALLOCATOR: Counting = Counting;

type Job = Box<dyn FnOnce() + Send>;

fn list(item: Schema, n: usize) -> Schema { Schema::List(Box::new(item), n) }

/// N empty byte strings: four bytes each.
fn empties(n: usize) -> Vec<u8> { (4 * n as u32).to_le_bytes().repeat(n) }

fn strings() -> Schema { list(Schema::ByteList(1 << 30), 1 << 26) }

/// A mainnet Deneb block with N transactions of this many bytes; the limit is 2^20 of them.
fn block_of(n: usize, len: usize) -> Vec<u8> {
    let s = ssz::deneb::block(false);
    let empty = s.encode(&s.default_value().unwrap()).unwrap();
    let mut b = SignedBeaconBlock::ssz_decode(&empty, false).unwrap();
    b.message.body.execution_payload.transactions = (0..n).map(|_| ssz::structs::Transaction(vec![7; len])).collect();
    b.ssz_encode(false).unwrap()
}

fn block(n: usize) -> Vec<u8> { block_of(n, 0) }

fn nested(n: usize) -> Schema { (0..n).fold(Schema::Bool, |s, _| Schema::Container(vec![s])) }

/// A compatible union of K progressive containers with F fields each.
fn options(k: u8, f: usize) -> Schema {
    Schema::CompatibleUnion((1..=k).map(|i| {
        (i, Schema::Progressive(Box::new(Schema::Container((0..f).map(|_| Schema::Uint8).collect())), vec![true; f]))
    }).collect())
}

/// N of those, each selecting option 1 with F zero bytes.
fn unions(n: usize, f: usize) -> Vec<u8> {
    let mut out: Vec<u8> = (0..n).flat_map(|i| ((4 * n + i * (f + 1)) as u32).to_le_bytes()).collect();
    for _ in 0..n { out.push(1); out.extend(vec![0; f]); }
    out
}

/// A progressive container whose one field sits in the last of the 256 slots that EIP-7495 allows.
fn gapped() -> Schema {
    let mut slots = vec![false; 256];
    slots[255] = true;
    Schema::Progressive(Box::new(Schema::Container(vec![Schema::Bool])), slots)
}

fn forget<X>(x: X) { std::mem::forget(x) }

/// Name, largest N, and the work, set up outside the clock.
const ALL: &[(&str, usize, fn(usize) -> Job)] = &[
    ("block view check", 1 << 20, |n| {
        let b = block(n);
        Box::new(move || { ssz::borrowed::deneb::SignedBeaconBlockView::check(&b, false).unwrap(); })
    }),
    ("block view refused", 1 << 20, |n| {
        // The last offset falls back, so the check reads the whole table.
        let mut b = block(n);
        let at = b.len() - 4;
        b[at..].copy_from_slice(&0u32.to_le_bytes());
        Box::new(move || { assert!(ssz::borrowed::deneb::SignedBeaconBlockView::check(&b, false).is_err()); })
    }),
    ("strings decode", 1 << 20, |n| {
        let s = strings(); let b = empties(n);
        Box::new(move || { forget(s.decode(&b).unwrap()) })
    }),
    ("strings unpack", 1 << 20, |n| {
        let s = strings(); let b = empties(n);
        Box::new(move || { forget(s.unpack(&b).map(|p| p.encode()).unwrap()) })
    }),
    ("strings unpack+root", 1 << 20, |n| {
        let s = strings(); let b = empties(n);
        Box::new(move || { s.unpack(&b).unwrap().hash_tree_root(); })
    }),
    ("strings tree", 1 << 20, |n| {
        let s = strings(); let v = Value::Sequence((0..n).map(|_| Value::Bytes(vec![])).collect());
        Box::new(move || { forget(s.tree(&v).unwrap()) })
    }),
    ("strings stream, one chunk", 1 << 20, |n| {
        let s = strings(); let b = empties(n);
        Box::new(move || { let mut d = s.stream_decoder(); d.feed(&b).unwrap(); forget(d.finish().unwrap()) })
    }),
    ("strings stream, 1 KiB chunks", 1 << 20, |n| {
        let s = strings(); let b = empties(n);
        Box::new(move || { let mut d = s.stream_decoder(); for c in b.chunks(1024) { d.feed(c).unwrap(); } forget(d.finish().unwrap()) })
    }),
    ("strings write, 1 KiB budget", 1 << 20, |n| {
        let s = strings(); let v = Value::Sequence((0..n).map(|_| Value::Bytes(vec![])).collect());
        Box::new(move || { let mut e = s.value_encoder(&v).unwrap(); let mut out = Vec::new(); while e.write(&mut out, 1024) > 0 {} })
    }),
    ("bytes as uint8 list decode", 1 << 24, |n| {
        let s = list(Schema::Uint8, 1 << 40); let b = vec![1u8; n];
        Box::new(move || { forget(s.decode(&b).unwrap()) })
    }),
    ("bytes as uint8 list stream", 1 << 24, |n| {
        let s = list(Schema::Uint8, 1 << 40); let b = vec![1u8; n];
        Box::new(move || { let mut d = s.stream_decoder(); d.feed(&b).unwrap(); forget(d.finish().unwrap()) })
    }),
    ("bytes as uint8 list unpack", 1 << 24, |n| {
        let s = list(Schema::Uint8, 1 << 40); let b = vec![1u8; n];
        Box::new(move || { forget(s.unpack(&b).map(|p| p.encode()).unwrap()) })
    }),
    ("bitlist decode", 1 << 24, |n| {
        let s = Schema::BitList(1 << 40); let b = vec![1u8; n];
        Box::new(move || { forget(s.decode(&b).unwrap()) })
    }),
    ("block decode", 1 << 20, |n| {
        let s = ssz::deneb::block(false); let b = block(n);
        Box::new(move || { forget(s.decode(&b).unwrap()) })
    }),
    ("block unpack+root", 1 << 20, |n| {
        let s = ssz::deneb::block(false); let b = block(n);
        Box::new(move || { s.unpack(&b).unwrap().hash_tree_root(); })
    }),
    ("block native decode+root", 1 << 20, |n| {
        let b = block(n);
        Box::new(move || { let x = SignedBeaconBlock::ssz_decode(&b, false).unwrap(); x.hash_tree_root(false).unwrap(); })
    }),
    ("block of one-byte transactions, tree", 1 << 18, |n| {
        let s = ssz::deneb::block(false); let b = block_of(n, 1); let v = s.decode(&b).unwrap();
        Box::new(move || { s.hash_tree_root(&v).unwrap(); })
    }),
    ("block of one-byte transactions, packed root", 1 << 18, |n| {
        let s = ssz::deneb::block(false); let b = block_of(n, 1);
        Box::new(move || { s.unpack(&b).unwrap().hash_tree_root(); })
    }),
    ("block of one-byte transactions, native root", 1 << 18, |n| {
        let x = SignedBeaconBlock::ssz_decode(&block_of(n, 1), false).unwrap();
        Box::new(move || { x.hash_tree_root(false).unwrap(); })
    }),
    ("block of one-byte transactions, libssz root", 1 << 18, |n| {
        let x = <spec_tests::types::deneb::SignedBeaconBlock as libssz::SszDecode>::from_ssz_bytes(&block_of(n, 1)).unwrap();
        Box::new(move || { libssz_merkle::HashTreeRoot::hash_tree_root(&x, &libssz_merkle::Sha2Hasher); })
    }),
    ("block stream", 1 << 20, |n| {
        let s = ssz::deneb::block(false); let b = block(n);
        Box::new(move || { let mut d = s.stream_decoder(); d.feed(&b).unwrap(); forget(d.finish().unwrap()) })
    }),
    ("unions of 4 options, 32 fields decode", 1 << 14, |n| {
        let s = list(options(4, 32), 1 << 30); let b = unions(n, 32);
        Box::new(move || { forget(s.decode(&b).unwrap()) })
    }),
    ("unions of 4 options, 32 fields unpack+root", 1 << 14, |n| {
        let s = list(options(4, 32), 1 << 30); let b = unions(n, 32);
        Box::new(move || { s.unpack(&b).unwrap().hash_tree_root(); })
    }),
    ("one union of N options, 32 fields decode", 120, |n| {
        let s = options(n as u8, 32); let b = unions(1, 32)[4..].to_vec();
        Box::new(move || { forget(s.decode(&b).unwrap()) })
    }),
    ("compatible unions of 4 nested N deep, empty input", 7, |n| {
        let s = (0..n).fold(Schema::Uint8, |s, _| Schema::CompatibleUnion((1..5).map(|i| (i, ssz::expr::copy_schema(&s))).collect()));
        Box::new(move || { assert!(s.decode(&[]).is_err()); forget(s) })
    }),
    ("records of 1 field in 256 slots, tree", 1 << 14, |n| {
        let s = list(gapped(), 1 << 40); let v = s.decode(&vec![1; n]).unwrap();
        Box::new(move || { s.hash_tree_root(&v).unwrap(); })
    }),
    ("records of 1 field in 256 slots, packed root", 1 << 14, |n| {
        let s = list(gapped(), 1 << 40);
        Box::new(move || { s.unpack(&vec![1; n]).unwrap().hash_tree_root(); })
    }),
    ("schema of N levels decode", 1 << 20, |n| {
        let s = nested(n);
        Box::new(move || { forget(s.decode(&[2]).is_err()); forget(s) })
    }),
    ("expression of N zeros", 1 << 22, |n| {
        let t = vec![b'0'; n];
        Box::new(move || { eval(&t, &[]).unwrap(); })
    }),
    ("expression of N parentheses", 1 << 22, |n| {
        let t = vec![b'('; n];
        Box::new(move || { assert!(eval(&t, &[]).is_none()); })
    }),
    ("lookup among N constants", 1 << 22, |n| {
        let c: Vec<(Vec<u8>, u64)> = (0..n).map(|_| (vec![b'B'], 1)).collect();
        Box::new(move || { assert!(ssz::expr::lookup(b"A", &c).is_none()); forget(c) })
    }),
    ("config line of N parentheses", 1 << 22, |n| {
        let t = [b"A: ".to_vec(), vec![b'('; n]].concat();
        Box::new(move || { assert_eq!(ssz::expr::load_config(&t, &mut vec![]), 1); })
    }),
    ("expression of N terms", 1 << 22, |n| {
        let t = b"0+".repeat(n / 2).into_iter().chain(*b"0").collect::<Vec<u8>>();
        Box::new(move || { eval(&t, &[]).unwrap(); })
    }),
    ("preset of N lines", 1 << 20, |n| {
        let t = (0..n).map(|i| format!("A{i}: 1\n")).collect::<String>().into_bytes();
        Box::new(move || { let mut c = vec![]; load_preset(&t, &mut c); forget(c) })
    }),
    ("preset of N lines that name one", 1 << 20, |n| {
        let t = (0..n).map(|i| if i == 0 { "A: 1\n".into() } else { format!("B{i}: A\n") }).collect::<String>().into_bytes();
        Box::new(move || { let mut c = vec![]; load_preset(&t, &mut c); forget(c) })
    }),
    ("JSON hex of N bytes", 1 << 24, |n| {
        let s = Schema::ByteList(1 << 40); let d = Json::Text(format!("0x{}", "ab".repeat(n)).into_bytes());
        Box::new(move || { s.from_json(&d).unwrap(); })
    }),
    ("JSON hex of N bytes, wrong at the end", 1 << 24, |n| {
        let d = Json::Text(format!("0x{}X", "ab".repeat(n)).into_bytes());
        Box::new(move || { assert!(Schema::ByteList(1 << 40).from_json(&d).is_err()); })
    }),
    ("JSON uint256 of N digits", 1 << 22, |n| {
        let d = Json::Text(vec![b'0'; n]);
        Box::new(move || { assert!(Schema::Uint256.from_json(&d).is_err()); })
    }),
    ("helper indices of N claims", 1 << 14, |n| {
        let g = (0..n as u64).map(|i| (1 << 40) + 2 * i).collect::<Vec<_>>();
        Box::new(move || { get_helper_indices(&g).unwrap(); })
    }),
    ("prove_many of N claims", 1 << 14, |n| {
        let s = list(Schema::ByteVector(32), 1 << 40); let t = s.tree(&Value::Sequence(vec![])).unwrap(); let g = (0..n as u64).map(|i| (1 << 41) + 2 * i).collect::<Vec<_>>();
        Box::new(move || { t.prove_many(&g).unwrap(); })
    }),
    ("prove_many_with of N claims", 1 << 14, |n| {
        let s = list(Schema::ByteVector(32), 1 << 40); let t = s.tree(&Value::Sequence(vec![])).unwrap(); let g = (0..n as u64).map(|i| (1 << 41) + 2 * i).collect::<Vec<_>>();
        Box::new(move || { t.prove_many_with(&g, &Sha256).unwrap(); })
    }),
    ("stream decoder of an illegal vector of N", 1 << 28, |n| {
        let s = Schema::Vector(Box::new(Schema::ByteList(1)), n | 1 << 30);
        Box::new(move || { let d = s.stream_decoder(); assert!(d.finish().is_err()); })
    }),
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() > 1 {
        let run = ALL.iter().find(|s| s.0 == args[0]).expect("no such scenario").2(args[1].parse().unwrap());
        let stack = args.get(2).map_or(8192, |k| k.parse().unwrap()) << 10;
        std::thread::Builder::new().stack_size(stack).spawn(move || {
            let start = Instant::now();
            let ((), peak, _) = measure(run);
            let ms = start.elapsed().as_secs_f64() * 1e3;
            println!("{ms:.3} ms, {} KB", peak >> 10);
        }).unwrap().join().unwrap();
        return;
    }
    println!("{:<45} {:>9} {:>11} {:>12} {:>7}", "scenario", "N", "time ms", "peak heap KB", "growth");
    for (name, most, _) in ALL.iter().filter(|s| args.is_empty() || s.0.contains(&args[0])) {
        let mut last: Option<f64> = None;
        let mut n = (most >> 12).max(4);
        loop {
            let out = Command::new("timeout").arg("60").arg(std::env::current_exe().unwrap()).args([name, &n.to_string()[..]]).output().unwrap();
            let text = String::from_utf8_lossy(&out.stdout);
            let Some((ms, heap)) = text.trim().strip_suffix(" KB").and_then(|t| t.split_once(" ms, ")) else {
                let why = String::from_utf8_lossy(&out.stderr);
                println!("{name:<45} {n:>9} {}", if why.contains("overflowed its stack") { "STACK OVERFLOW (8 MiB)" } else if out.status.code() == Some(124) { "over 60 s" } else { why.lines().next().unwrap_or("killed") });
                break;
            };
            let ms: f64 = ms.parse().unwrap();
            if n * 4 > *most || ms > 1e3 {
                println!("{name:<45} {n:>9} {ms:>11.1} {heap:>12} {:>7}",
                    last.map_or("-".into(), |l: f64| format!("n^{:.1}", (ms / l).log2() / 2.0)));
            }
            if n >= *most { break; }
            last = Some(ms);
            n = (n * 4).min(*most);
        }
    }
}
