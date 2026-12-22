//! Prints N random cases for dynssz/main.go:
//!   cargo run --release --example export -- N SEED | (cd dynssz && go run .)
fn main() {
    let mut args = std::env::args().skip(1).map(|a| a.parse::<u64>().unwrap());
    let (n, seed) = (args.next().unwrap_or(10000), args.next().unwrap_or(1));
    let mut i = 0u64;
    let mut left = n;
    while left > 0 {
        i += 1;
        // The tape is short, so its generator makes nearly all the choices.
        let tape = ssz_fuzz::model::sha(&[(seed as u8); 32], &std::array::from_fn(|k| (i ^ seed << 32).to_le_bytes()[k % 8]));
        if let Some(line) = ssz_fuzz::extras::export(&tape) { println!("{line}"); left -= 1; }
    }
}
