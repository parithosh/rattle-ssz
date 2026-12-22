//! Types that contain themselves: recursive CASES SEED | (go run ./recursive). The types are those of recursive/types.
use parity_diff::Rng;
use rattle_ssz::recursive::Recursive as R;
use rattle_ssz::{Schema, Value};

fn std(s: Schema) -> R { R::Standard(s) }
fn list(t: R, n: usize) -> R { R::List(Box::new(t), n) }

fn types() -> Vec<R> {
    vec![
        R::Container(vec![std(Schema::Uint64), list(R::This, 4)]),
        R::Container(vec![std(Schema::Uint8), list(R::This, 1)]),
        R::Container(vec![R::Union(vec![(0, std(Schema::None)), (1, std(Schema::Uint32)), (2, list(R::This, 3))])]),
        R::Progressive(Box::new(R::Container(vec![
            std(Schema::Uint16), R::Progressive(Box::new(list(R::This, usize::MAX)), vec![]), std(Schema::ByteList(6)),
        ])), vec![true, false, true, true]),
        R::Container(vec![R::Vector(Box::new(list(R::This, 2)), 2), std(Schema::ByteList(5))]),
    ]
}

/// A random value, and how many lie inside one another.
fn value(whole: &R, t: &R, r: &mut Rng, left: usize) -> (Value, usize) {
    match t {
        R::This => { let (v, d) = value(whole, whole, r, left - 1); (v, d + 1) }
        R::Standard(s) => (parity_diff::value(s, r), 0),
        R::List(t, n) => {
            let k = if left == 0 { 0 } else { r.below((*n).min(3) + 1) };
            let parts: Vec<_> = (0..k).map(|_| value(whole, t, r, left)).collect();
            let d = parts.iter().map(|p| p.1).max().unwrap_or(0);
            (Value::Sequence(parts.into_iter().map(|p| p.0).collect()), d)
        }
        R::Vector(t, n) => {
            let parts: Vec<_> = (0..*n).map(|_| value(whole, t, r, left)).collect();
            let d = parts.iter().map(|p| p.1).max().unwrap_or(0);
            (Value::Sequence(parts.into_iter().map(|p| p.0).collect()), d)
        }
        R::Container(ts) => {
            let parts: Vec<_> = ts.iter().map(|t| value(whole, t, r, left)).collect();
            let d = parts.iter().map(|p| p.1).max().unwrap_or(0);
            (Value::Sequence(parts.into_iter().map(|p| p.0).collect()), d)
        }
        R::Progressive(t, _) => value(whole, t, r, left),
        R::Union(os) => { let (tag, t) = &os[r.below(os.len())]; let (v, d) = value(whole, t, r, left); (Value::Selected(*tag, Box::new(v)), d) }
        R::CompatibleUnion(_) => unreachable!(),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (cases, r) = (args[1].parse::<usize>().unwrap(), &mut Rng(args[2].parse().unwrap()));
    let hex = |b: &[u8]| b.iter().map(|b| format!("{b:02x}")).collect::<String>();
    for (i, t) in types().iter().enumerate() {
        for case in 0..cases {
            let left = r.below(7);
            let (v, inner) = value(t, t, r, left);
            let deep = inner + 1;
            let mut wire = t.encode(&v, deep).unwrap();
            assert!(t.encode(&v, deep - 1).is_err() && t.decode(&wire, deep - 1).is_err(), "depth {deep}");
            assert_eq!(t.encode(&v, deep + 9).unwrap(), wire);
            assert_eq!(t.decode(&wire, deep).unwrap(), v);
            let damaged = case % 2 == 1;
            if damaged && !wire.is_empty() {
                for _ in 0..1 + r.below(2) {
                    let at = r.below(wire.len());
                    match r.below(5) {
                        0 => wire[at] ^= 1 << r.below(8),
                        1 => wire[at] = [0, 1, 4, 5, 8, 12][r.below(6)],
                        2 => { wire.insert(at, r.next() as u8) }
                        3 if wire.len() > 1 => { wire.remove(at); }
                        _ => { let k = r.below(wire.len()); wire.swap(at, k) }
                    }
                }
            }
            let read = t.decode(&wire, 200);
            if let Ok(v) = &read { assert_eq!(t.encode(v, 200).unwrap(), wire, "canonical") }
            let root = read.as_ref().map(|v| hex(&t.hash_tree_root(v, 200).unwrap())).unwrap_or_default();
            println!("{{\"type\":{i},\"kind\":\"{}\",\"wire\":\"{}\",\"ok\":{},\"root\":\"{root}\",\"depth\":{deep}}}", if damaged { "damaged" } else { "valid" }, hex(&wire), read.is_ok());
        }
    }
}
