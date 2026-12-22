//! Our half of the comparison with dynamic-ssz: SCHEMAS CASES SEED.
//!
//! For each schema of gen.py and each of its presets it resolves the sizes, makes CASES random values, and damages most
//! of their encodings with the schema's mutation kinds. It writes each wire with our verdict, value, root and view for
//! main.go, and checks on the way that our own paths agree. Any INVARIANT line on stderr is a failure of ours.
use rattle_ssz::ext::{ExtSchema, ExtValue};
use rattle_ssz::tags::{Size, Tagged};
use rattle_ssz::views::{Names, project_view, reencode_view};
use rattle_ssz::{Packed, Schema, Value, ValueDecoder};
use serde_json::Value as J;
use std::io::Write;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize { if n == 0 { 0 } else { (self.next() % n as u64) as usize } }
    fn coin(&mut self) -> bool { self.next() & 1 == 1 }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        let style = self.below(4);
        (0..n).map(|_| match style { 0 => 0, 1 => 0xff, _ => self.next() as u8 }).collect()
    }
}

type Env = Vec<(Vec<u8>, u64)>;

fn size(j: &J) -> Size {
    let fixed = j["s"].as_u64().map(|n| n as usize);
    match (fixed, j["e"].as_str()) {
        (Some(n), None) => Size::Fixed(n),
        (Some(n), Some(e)) => Size::NamedOr(e.as_bytes().to_vec(), n),
        (None, Some(e)) => Size::Named(e.as_bytes().to_vec()),
        (None, None) => panic!("no size"),
    }
}
fn kind(j: &J) -> &str { j[0].as_str().unwrap() }
fn fields(j: &J) -> impl Iterator<Item = &J> { j[2].as_array().unwrap().iter() }
fn last(j: &J) -> &J { j.as_array().unwrap().last().unwrap() }
fn mask(j: &J) -> Vec<bool> {
    let slots: Vec<u64> = fields(j).map(|f| f[1].as_u64().unwrap()).collect();
    (0..=*slots.last().unwrap()).map(|i| slots.contains(&i)).collect()
}
const ANY: usize = usize::MAX;

/// The standard types, sizes left to `Tagged::resolve`.
fn tagged(j: &J) -> Tagged {
    use Tagged as T;
    let boxed = |j: &J| Box::new(tagged(j));
    match kind(j) {
        "bool" => T::Exact(Schema::Bool),
        "uint8" => T::Exact(Schema::Uint8),
        "uint16" => T::Exact(Schema::Uint16),
        "uint32" => T::Exact(Schema::Uint32),
        "uint64" | "time" => T::Exact(Schema::Uint64),
        "uint128" => T::Exact(Schema::Uint128),
        "uint256" => T::Exact(Schema::Uint256),
        "bytes" | "string" => T::ByteVector(size(&j[1])),
        "bytelist" => T::ByteList(size(&j[1])),
        "bitvector" => T::BitVector(size(&j[1])),
        "bitlist" => T::BitList(size(&j[1])),
        "pbitlist" => T::Progressive(Box::new(T::BitList(Size::Fixed(ANY))), vec![]),
        "vector" => T::Vector(boxed(&j[2]), size(&j[1])),
        "list" => T::List(boxed(&j[2]), size(&j[1])),
        "plist" => T::Progressive(Box::new(T::List(boxed(&j[1]), Size::Fixed(ANY))), vec![]),
        "optlist" => T::List(boxed(&j[1]), Size::Fixed(1)),
        "wrapper" => tagged(&j[1]),
        "container" => T::Container(fields(j).map(|f| tagged(last(f))).collect()),
        "pcontainer" => T::Progressive(Box::new(T::Container(fields(j).map(|f| tagged(last(f))).collect())), mask(j)),
        k @ ("union" | "cunion") => {
            let options = fields(j).map(|o| (o[0].as_u64().unwrap() as u8, if kind(&o[1]) == "none" { T::Exact(Schema::None) } else { tagged(&o[1]) })).collect();
            if k == "union" { T::Union(options) } else { T::CompatibleUnion(options) }
        }
        k => panic!("{k}"),
    }
}

fn extended(j: &J) -> bool {
    match j {
        J::Array(xs) => xs.first().and_then(|k| k.as_str()).is_some_and(|k| matches!(k, "int8" | "int16" | "int32" | "int64" | "float32" | "float64" | "bigint" | "optional")) || xs.iter().any(extended),
        _ => false,
    }
}

fn ext(j: &J, env: &Env) -> Option<ExtSchema> {
    use ExtSchema as E;
    if !extended(j) { return Some(E::Standard(tagged(j).resolve(env)?)); }
    Some(match kind(j) {
        "int8" => E::Int8,
        "int16" => E::Int16,
        "int32" => E::Int32,
        "int64" => E::Int64,
        "float32" => E::Float32,
        "float64" => E::Float64,
        "bigint" => E::BigInt(size(&j[1]).resolve(env)?),
        "optional" => E::Optional(Box::new(ext(&j[1], env)?)),
        "optlist" => E::List(Box::new(ext(&j[1], env)?), 1),
        "wrapper" => ext(&j[1], env)?,
        "vector" => E::Vector(Box::new(ext(&j[2], env)?), size(&j[1]).resolve(env)?),
        "list" => E::List(Box::new(ext(&j[2], env)?), size(&j[1]).resolve(env)?),
        "container" => { let mut out = vec![]; for f in fields(j) { out.push(ext(last(f), env)?) } E::Container(out) }
        k => panic!("extended {k}"),
    })
}

fn names(j: &J) -> Names {
    match kind(j) {
        "container" | "pcontainer" => Names::Fields(fields(j).map(|f| (f[0].as_str().unwrap().as_bytes().to_vec(), names(last(f)))).collect()),
        "vector" | "list" => Names::Items(Box::new(names(&j[2]))),
        "plist" => Names::Items(Box::new(names(&j[1]))),
        _ => Names::Leaf,
    }
}

fn length(r: &mut Rng, max: usize) -> usize {
    let max = max.min(40);
    match r.below(4) { 0 => 0, 1 => max, _ => r.below(max + 1) }
}

fn value(s: &Schema, r: &mut Rng) -> Value {
    let wide = |r: &mut Rng| match r.below(4) { 0 => 0, 1 => u64::MAX, 2 => r.next() >> r.below(64), _ => r.next() };
    match s {
        Schema::Bool => Value::Bool(r.coin()),
        Schema::Uint8 => Value::Uint8(wide(r) as u8),
        Schema::Uint16 => Value::Uint16(wide(r) as u16),
        Schema::Uint32 => Value::Uint32(wide(r) as u32),
        Schema::Uint64 => Value::Uint64(wide(r)),
        Schema::Uint128 => Value::Uint128((wide(r) as u128) << 64 | wide(r) as u128),
        Schema::Uint256 => Value::Uint256(r.bytes(32).try_into().unwrap()),
        Schema::ByteVector(n) => Value::Bytes(r.bytes(*n)),
        Schema::ByteList(n) => { let k = if r.below(3) == 0 { *n.min(&200) } else { length(r, *n) }; Value::Bytes(r.bytes(k)) }
        Schema::BitVector(n) => Value::Bits((0..*n).map(|_| r.coin()).collect()),
        Schema::BitList(n) => { let k = if r.below(3) == 0 { *n.min(&600) } else { length(r, *n) }; let zeros = r.below(4) == 0; Value::Bits((0..k).map(|_| !zeros && r.coin()).collect()) }
        Schema::Vector(t, n) => Value::Sequence((0..*n).map(|_| value(t, r)).collect()),
        Schema::List(t, n) => {
            let small = matches!(**t, Schema::Bool | Schema::Uint8 | Schema::Uint16 | Schema::Uint32 | Schema::Uint64 | Schema::Uint128 | Schema::Uint256);
            let cap = if small { *n } else { (*n).min(9) };
            let k = length(r, cap);
            Value::Sequence((0..k).map(|_| value(t, r)).collect())
        }
        Schema::Container(fs) => Value::Sequence(fs.iter().map(|f| value(f, r)).collect()),
        Schema::Progressive(t, _) => value(t, r),
        Schema::Union(os) => { let (i, t) = &os[r.below(os.len())]; Value::Selected(*i, Box::new(value(t, r))) }
        Schema::CompatibleUnion(os) => { let (i, t) = &os[r.below(os.len())]; Value::CompatibleSelected(*i, Box::new(value(t, r))) }
        Schema::None => Value::None,
    }
}

fn ext_value(s: &ExtSchema, r: &mut Rng) -> ExtValue {
    use ExtSchema as E;
    match s {
        E::Standard(s) => ExtValue::Standard(value(s, r)),
        E::Int8 => ExtValue::Int8(r.next() as i8),
        E::Int16 => ExtValue::Int16(r.next() as i16),
        E::Int32 => ExtValue::Int32(r.next() as i32),
        E::Int64 => ExtValue::Int64(if r.coin() { i64::MIN } else { r.next() as i64 }),
        E::Float32 => ExtValue::Float32(if r.coin() { 0x7f80_0001 } else { r.next() as u32 }),
        E::Float64 => ExtValue::Float64(if r.coin() { 0x7ff0_0000_0000_0001 } else { r.next() }),
        E::BigInt(n) => {
            let k = r.below(*n);
            let mut m = r.bytes(k);
            if k > 0 && m[0] == 0 { m[0] = 1; }
            ExtValue::BigInt(k > 0 && r.coin(), m)
        }
        E::Optional(t) => if r.coin() { ExtValue::Absent } else { ExtValue::Present(Box::new(ext_value(t, r))) },
        E::Vector(t, n) => ExtValue::Sequence((0..*n).map(|_| ext_value(t, r)).collect()),
        E::List(t, n) => { let k = length(r, (*n).min(9)); ExtValue::Sequence((0..k).map(|_| ext_value(t, r)).collect()) }
        E::Container(fs) => ExtValue::Sequence(fs.iter().map(|f| ext_value(f, r)).collect()),
    }
}

fn hex(out: &mut Vec<u8>, tag: u8, bytes: &[u8]) {
    out.push(tag);
    for b in bytes { write!(out, "{b:02x}").unwrap(); }
    out.push(b';');
}
fn pack(bits: &[bool], delimiter: bool) -> Vec<u8> {
    let mut out = vec![0u8; bits.len().div_ceil(8)];
    for (i, b) in bits.iter().enumerate() { out[i / 8] |= (*b as u8) << (i % 8); }
    if delimiter { if bits.len() % 8 == 0 { out.push(1) } else { let n = out.len(); out[n - 1] |= 1 << (bits.len() % 8) } }
    out
}

/// The form that main.go's dump has.
fn dump(j: &J, v: &Value, out: &mut Vec<u8>) {
    let seq = |t: &J, vs: &[Value], out: &mut Vec<u8>| { out.push(b'['); for v in vs { dump(t, v, out) } out.push(b']') };
    match (kind(j), v) {
        ("wrapper", v) => dump(&j[1], v, out),
        (_, Value::Bool(b)) => out.push(if *b { b't' } else { b'f' }),
        (_, Value::Uint8(n)) => write!(out, "u{n};").unwrap(),
        (_, Value::Uint16(n)) => write!(out, "u{n};").unwrap(),
        (_, Value::Uint32(n)) => write!(out, "u{n};").unwrap(),
        (_, Value::Uint64(n)) => write!(out, "u{n};").unwrap(),
        (_, Value::Uint128(n)) => hex(out, b'x', &n.to_le_bytes()),
        (_, Value::Uint256(b)) => hex(out, b'x', b),
        (_, Value::Bytes(b)) => hex(out, b'b', b),
        (k, Value::Bits(b)) => hex(out, b'B', &pack(b, k != "bitvector")),
        ("vector" | "list", Value::Sequence(vs)) => seq(&j[2], vs, out),
        ("plist" | "optlist", Value::Sequence(vs)) => seq(&j[1], vs, out),
        (_, Value::Sequence(vs)) => { out.push(b'{'); for (f, v) in fields(j).zip(vs) { dump(last(f), v, out) } out.push(b'}') }
        (_, Value::Selected(i, v) | Value::CompatibleSelected(i, v)) => {
            write!(out, "<{i}:").unwrap();
            let option = &fields(j).find(|o| o[0].as_u64() == Some(*i as u64)).unwrap()[1];
            if matches!(**v, Value::None) { out.push(b'n') } else { dump(option, v, out) }
            out.push(b'>');
        }
        (k, _) => panic!("{k}"),
    }
}

fn ext_dump(j: &J, v: &ExtValue, out: &mut Vec<u8>) {
    use ExtValue as V;
    if kind(j) == "wrapper" && !matches!(v, V::Standard(_)) { return ext_dump(&j[1], v, out); }
    match v {
        V::Standard(v) => dump(j, v, out),
        V::Int8(n) => write!(out, "i{n};").unwrap(),
        V::Int16(n) => write!(out, "i{n};").unwrap(),
        V::Int32(n) => write!(out, "i{n};").unwrap(),
        V::Int64(n) => write!(out, "i{n};").unwrap(),
        V::Float32(n) => write!(out, "F{n};").unwrap(),
        V::Float64(n) => write!(out, "F{n};").unwrap(),
        V::BigInt(neg, m) => hex(out, if *neg { b'-' } else { b'+' }, m),
        V::Absent => out.push(b'~'),
        V::Present(v) => { out.push(b'!'); ext_dump(&j[1], v, out) }
        V::Sequence(vs) => match kind(j) {
            "container" => { out.push(b'{'); for (f, v) in fields(j).zip(vs) { ext_dump(last(f), v, out) } out.push(b'}') }
            k => { let t = if k == "optlist" { &j[1] } else { &j[2] }; out.push(b'['); for v in vs { ext_dump(t, v, out) } out.push(b']') }
        },
    }
}

fn fnv(bytes: &[u8]) -> u64 { bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3)) }

fn damage(w: &mut Vec<u8>, how: &str, other: &[u8], r: &mut Rng) {
    let n = w.len();
    let at = r.below(n);
    match how {
        "bit" if n > 0 => w[at] ^= 1 << r.below(8),
        "byte" if n > 0 => w[at] = [0, 1, 2, 3, 4, 0x7f, 0x80, 0xff, r.next() as u8][r.below(9)],
        "truncate" => w.truncate(if r.coin() { n.saturating_sub(1 + r.below(4)) } else { at }),
        "extend" => { let k = 1 + r.below(9); let more = r.bytes(k); w.extend(more) }
        // A word that looks like an offset, moved a little: most offsets are small, so words below twice the length.
        "offset" if n >= 4 => {
            let spots: Vec<usize> = (0..=n - 4).filter(|&i| { let x = u32::from_le_bytes(w[i..i + 4].try_into().unwrap()) as usize; x > 0 && x <= n }).collect();
            if !spots.is_empty() {
                let i = spots[r.below(spots.len())];
                let x = u32::from_le_bytes(w[i..i + 4].try_into().unwrap());
                let y = match r.below(6) { 0 => x.wrapping_add(1), 1 => x.wrapping_sub(1), 2 => x.wrapping_add(4), 3 => x.wrapping_sub(4), 4 => n as u32, _ => r.next() as u32 };
                w[i..i + 4].copy_from_slice(&y.to_le_bytes());
            }
        }
        "insert" => w.insert(r.below(n + 1), r.next() as u8),
        "delete" if n > 0 => { w.remove(at); }
        "zero" if n > 0 => { let k = 1 + r.below(8); for b in w.iter_mut().skip(at).take(k) { *b = 0 } }
        "splice" => { let k = r.below(other.len() + 1); w.truncate(at); w.extend_from_slice(&other[k..]) }
        "swap" if n > 0 => { let k = r.below(n); w.swap(at, k) }
        "garbage" => { let k = r.below(n + 8); *w = r.bytes(k) }
        "repeat" if n > 0 => { let k = (at + 1 + r.below(8)).min(n); let part = w[at..k].to_vec(); for b in part.into_iter().rev() { w.insert(k, b) } }
        _ => {}
    }
}

fn holds(ok: bool, name: &str, row: &J, preset: usize, wire: &[u8]) {
    if !ok { eprintln!("INVARIANT {name} violated: schema {} preset {preset} features {} mutations {} wire {wire:02x?}", row["id"], row["features"], row["mutations"]); }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (cases, seed): (usize, u64) = (args[2].parse().unwrap(), args[3].parse().unwrap());
    let mut out = std::io::BufWriter::with_capacity(1 << 20, std::io::stdout().lock());
    let mut unresolved = 0;
    for line in std::fs::read_to_string(&args[1]).unwrap().lines() {
        let row: J = serde_json::from_str(line).unwrap();
        let id = row["id"].as_u64().unwrap() as u32;
        let j = &row["type"];
        for (preset, env) in row["presets"].as_array().unwrap().iter().enumerate() {
            let r = &mut Rng(seed ^ (id as u64) << 32 ^ (preset as u64) << 20);
            let env: Env = env.as_object().unwrap().iter().map(|(k, v)| (k.as_bytes().to_vec(), v.as_u64().unwrap())).collect();
            let Some(s) = ext(j, &env) else { eprintln!("schema {id} preset {preset}: a size does not resolve"); unresolved += 1; continue };
            let wire_schema = s.lowered(false);
            let standard = !extended(j);
            let mutations: Vec<&str> = row["mutations"].as_array().unwrap().iter().map(|m| m.as_str().unwrap()).collect();
            let view = row.get("view").filter(|_| standard).map(|v| (tagged(v).resolve(&env).unwrap(), names(j), names(v)));
            let mut other = Vec::new();
            for case in 0..cases {
                let v = ext_value(&s, r);
                let mut wire = match s.encode(&v) { Ok(w) => w, Err(e) => { holds(false, &format!("ENC-VALID {e:?}"), &row, preset, &[]); continue } };
                let damaged = case % 3 != 0;
                let whole = wire.clone();
                if damaged { for _ in 0..1 + r.below(2) { let m = mutations[r.below(mutations.len())]; damage(&mut wire, m, &other, r) } }
                let read = s.decode(&wire);
                if !damaged { holds(read.as_ref() == Ok(&v), "ROUND-TRIP", &row, preset, &wire) }
                let mut stream = ValueDecoder::new(&wire_schema);
                let mut fed = Ok(());
                for chunk in wire.chunks(1 + case % 13) { if fed.is_ok() { fed = stream.feed(&wire_schema, chunk) } }
                let streamed = fed.and_then(|_| stream.finish(&wire_schema));
                let plain = wire_schema.decode(&wire);
                holds(streamed.is_ok() == plain.is_ok() && (streamed.is_err() || streamed == plain), "STREAM-DECODE", &row, preset, &wire);
                out.write_all(&id.to_le_bytes()).unwrap();
                out.write_all(&[preset as u8, (damaged && wire != whole) as u8]).unwrap();
                out.write_all(&(wire.len() as u32).to_le_bytes()).unwrap();
                out.write_all(&wire).unwrap();
                let (mut ok, mut root, mut hash, mut seen, mut view_wire, mut view_root) = (0u8, [0u8; 32], 0u64, 0u8, vec![], [0u8; 32]);
                if let Ok(v) = &read {
                    ok = 1;
                    holds(s.encode(v).as_ref() == Ok(&wire), "CANONICAL", &row, preset, &wire);
                    root = s.hash_tree_root(v).unwrap();
                    let mut text = Vec::new();
                    ext_dump(j, v, &mut text);
                    hash = fnv(&text);
                    if let ExtValue::Standard(plain) = v {
                        holds(wire_schema.tree(plain).map(|t| t.root()) == Ok(root), "TREE-ROOT", &row, preset, &wire);
                        if let Ok(p) = wire_schema.unpack(&wire) { holds(Packed::hash_tree_root(&p) == root, "PACKED-ROOT", &row, preset, &wire) }
                        if let Some((to, from_names, to_names)) = &view {
                            match reencode_view(&wire_schema, from_names, &wire, to, to_names) {
                                Ok(w) => {
                                    seen = 1;
                                    view_root = to.hash_tree_root(&project_view(from_names, plain, to, to_names).unwrap()).unwrap();
                                    view_wire = w;
                                }
                                Err(_) => seen = 2,
                            }
                        }
                    }
                }
                out.write_all(&[ok]).unwrap();
                out.write_all(&root).unwrap();
                out.write_all(&hash.to_le_bytes()).unwrap();
                out.write_all(&[seen]).unwrap();
                out.write_all(&(view_wire.len() as u32).to_le_bytes()).unwrap();
                out.write_all(&view_wire).unwrap();
                out.write_all(&view_root).unwrap();
                other = wire;
            }
        }
    }
    out.flush().unwrap();
    eprintln!("{unresolved} schemas with a size that does not resolve");
}
