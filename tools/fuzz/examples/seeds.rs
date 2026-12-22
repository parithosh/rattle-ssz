//! Writes the seeds of the `wire` target to a directory: cargo run --release --example seeds -- corpus/wire
fn main() {
    let dir = std::env::args().nth(1).expect("a directory");
    std::fs::create_dir_all(&dir).unwrap();
    for (i, seed) in ssz_fuzz::consensus::seeds().iter().enumerate() { std::fs::write(format!("{dir}/seed-{i}"), seed).unwrap(); }
}
