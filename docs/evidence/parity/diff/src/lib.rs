//! What the harnesses share: the random numbers, and gen.py's schemas read into ours, with random values of them.
use rattle_ssz::ext::ExtSchema;
use rattle_ssz::tags::{Size, Tagged};
use rattle_ssz::views::Names;
use rattle_ssz::{Schema, Value};
use serde_json::Value as J;

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: usize) -> usize { if n == 0 { 0 } else { (self.next() % n as u64) as usize } }
    pub fn coin(&mut self) -> bool { self.next() & 1 == 1 }
    pub fn bytes(&mut self, n: usize) -> Vec<u8> {
        let style = self.below(4);
        (0..n).map(|_| match style { 0 => 0, 1 => 0xff, _ => self.next() as u8 }).collect()
    }
}

pub type Env = Vec<(Vec<u8>, u64)>;

pub fn size(j: &J) -> Size {
    let fixed = j["s"].as_u64().map(|n| n as usize);
    match (fixed, j["e"].as_str()) {
        (Some(n), None) => Size::Fixed(n),
        (Some(n), Some(e)) => Size::NamedOr(e.as_bytes().to_vec(), n),
        (None, Some(e)) => Size::Named(e.as_bytes().to_vec()),
        (None, None) => panic!("no size"),
    }
}
pub fn kind(j: &J) -> &str { j[0].as_str().unwrap() }
pub fn fields(j: &J) -> impl Iterator<Item = &J> { j[2].as_array().unwrap().iter() }
pub fn last(j: &J) -> &J { j.as_array().unwrap().last().unwrap() }
pub fn mask(j: &J) -> Vec<bool> {
    let slots: Vec<u64> = fields(j).map(|f| f[1].as_u64().unwrap()).collect();
    (0..=*slots.last().unwrap()).map(|i| slots.contains(&i)).collect()
}
pub const ANY: usize = usize::MAX;

/// The standard types, sizes left to `Tagged::resolve`.
pub fn tagged(j: &J) -> Tagged {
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

pub fn extended(j: &J) -> bool {
    match j {
        J::Array(xs) => xs.first().and_then(|k| k.as_str()).is_some_and(|k| matches!(k, "int8" | "int16" | "int32" | "int64" | "float32" | "float64" | "bigint" | "optional")) || xs.iter().any(extended),
        _ => false,
    }
}

pub fn ext(j: &J, env: &Env) -> Option<ExtSchema> {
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

pub fn names(j: &J) -> Names {
    match kind(j) {
        "container" | "pcontainer" => Names::Fields(fields(j).map(|f| (f[0].as_str().unwrap().as_bytes().to_vec(), names(last(f)))).collect()),
        "vector" | "list" => Names::Items(Box::new(names(&j[2]))),
        "plist" => Names::Items(Box::new(names(&j[1]))),
        _ => Names::Leaf,
    }
}

pub fn length(r: &mut Rng, max: usize) -> usize {
    let max = max.min(40);
    match r.below(4) { 0 => 0, 1 => max, _ => r.below(max + 1) }
}

pub fn value(s: &Schema, r: &mut Rng) -> Value {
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
