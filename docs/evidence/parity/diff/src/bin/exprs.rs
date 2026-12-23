//! Random size expressions with our reading of each: exprs COUNT SEED | (go run ./exprs). Each block of 200 draws its own
//! set of tokens, each with probability one half, and prints it with every line.
use rattle_ssz::tags::{Reading, read_size};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (count, mut s): (usize, u64) = (args[1].parse().unwrap(), args[2].parse().unwrap());
    let mut next = move |n: usize| {
        s = s.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (s ^ (s >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        (((z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb) >> 33) % n as u64) as usize
    };
    let table: Vec<(Vec<u8>, u64)> = [("A", 1), ("B", 3), ("C", 12), ("Z", 0), ("M", u64::MAX), ("P_32", 32), ("_q", 1 << 40)]
        .iter().map(|(n, v)| (n.as_bytes().to_vec(), *v)).collect();
    let features: [(&str, &[&str]); 12] = [
        ("small", &["1", "2", "3", "7", "8"]), ("zero", &["0", "Z"]), ("large", &["18446744073709551615", "M", "_q", "4294967296"]),
        ("names", &["A", "B", "C", "P_32"]), ("undefined", &["NONE", "a"]), ("sum", &["+", "-"]), ("times", &["*"]), ("divide", &["/"]),
        ("modulo", &["%"]), ("parens", &["(", ")"]), ("default", &[":0", ":8", " : 3"]), ("junk", &[":", ".", "^", "18446744073709551616", "0x1", "\t", "((", "1A"]),
    ];
    let mut on: Vec<usize> = vec![];
    for i in 0..count {
        if i % 200 == 0 { on = (0..12).filter(|_| next(2) == 0).collect(); if !on.iter().any(|&f| f < 4) { on.push(0) } }
        let pick = |next: &mut dyn FnMut(usize) -> usize, from: std::ops::Range<usize>| -> String {
            let fs: Vec<usize> = on.iter().copied().filter(|f| from.contains(f)).collect();
            if fs.is_empty() { return String::new() }
            let words = features[fs[next(fs.len())]].1;
            words[next(words.len())].to_string()
        };
        // Mostly well-formed: value (op value)*, with groups, defaults and now and then junk.
        let mut text = String::new();
        let mut open = 0;
        for _ in 0..1 + next(8) {
            if on.contains(&9) && next(4) == 0 { text += "("; open += 1 }
            text += &pick(&mut next, 0..5);
            if on.contains(&10) && next(4) == 0 { text += features[10].1[next(3)] }
            if open > 0 && next(3) == 0 { text += ")"; open -= 1; if on.contains(&10) && next(4) == 0 { text += features[10].1[next(3)] } }
            if on.contains(&11) && next(12) == 0 { text += features[11].1[next(8)] }
            if next(6) == 0 { text += " " }
            text += &pick(&mut next, 5..9);
        }
        if next(8) != 0 { while text.ends_with(['+', '-', '*', '/', '%', ' ']) { text.pop(); } }
        for _ in 0..open { text += ")" }
        let ours = match read_size(text.as_bytes(), &table) { Reading::Known(n) => n.to_string(), Reading::Unknown => "unknown".into(), Reading::Bad => "bad".into() };
        println!("{text}\x01{ours}\x01{}", on.iter().map(|&f| features[f].0).collect::<Vec<_>>().join(","));
    }
}
