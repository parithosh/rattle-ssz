use ssz::{Packed, Root, deneb};
use std::hint::black_box;
use std::time::Instant;

fn root(value: &Packed<'_>, block: bool) -> Root {
    if block {
        // The suite commits to the message, not the outer signature.
        return value.variable(0).unwrap().hash_tree_root();
    }
    value.hash_tree_root()
}

fn measure<T, F: FnMut() -> T>(name: &str, mut run: F) -> T {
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

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap();
    let case = args.next().unwrap();
    let hex = args.next().unwrap();
    let mut expected = [0u8; 32];
    assert_eq!(hex.len(), 64);
    for i in 0..32 {
        expected[i] = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap();
    }
    let (schema, block) = match case.as_str() {
        "block-mainnet" => (deneb::block(false), true),
        "block-minimal" => (deneb::block(true), true),
        "state-mainnet" => (deneb::state(false), false),
        "state-minimal" => (deneb::state(true), false),
        _ => panic!("unknown case"),
    };
    let input = std::fs::read(format!("{}/{}.ssz", dir, case)).unwrap();
    let packed = schema.unpack(&input).unwrap();
    assert_eq!(packed.encode(), input);
    assert_eq!(root(&packed, block), expected);
    println!("{} validated {} bytes", case, input.len());
    if let Some(operation) = args.next() {
        match operation.as_str() {
            "Unmarshal" => {
                let result = measure(&operation, || schema.unpack(black_box(&input)).unwrap());
                assert_eq!(root(&result, block), expected);
            }
            "Marshal" => {
                let result = measure(&operation, || black_box(&packed).encode());
                assert_eq!(result, input);
            }
            "HashTreeRoot" => {
                let result = measure(&operation, || root(black_box(&packed), block));
                assert_eq!(result, expected);
            }
            _ => panic!("unknown operation"),
        }
    }
}
