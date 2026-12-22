//! What the fuzz targets share: the independent model, the swarm generator, and the invariants.

pub mod checks;
pub mod consensus;
pub mod extras;
pub mod generate;
pub mod heap;
pub mod hostile;
pub mod model;
pub mod proofs;

use model::{T, V};
use ssz::{Schema, Value};
use std::cell::RefCell;
use std::sync::LazyLock;

thread_local! {
    static CASE: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Describes the running case, for the failure report. With SSZ_FUZZ_TRACE set, prints it at once: an abort, such as a
/// failed allocation, leaves no other trace.
pub fn describe(f: impl FnOnce() -> String) {
    static TRACE: LazyLock<bool> = LazyLock::new(|| std::env::var_os("SSZ_FUZZ_TRACE").is_some());
    let case = f();
    if *TRACE { eprintln!("case: {case}"); }
    CASE.with(|c| *c.borrow_mut() = case);
}

pub fn violated(id: &str, detail: String) -> ! {
    let case = CASE.with(|c| c.borrow().clone());
    panic!("INVARIANT {id} violated: {detail}\ncase: {case}")
}

/// Panics with the invariant's stable ID and the case when the condition does not hold.
#[macro_export]
macro_rules! check {
    ($id:literal, $ok:expr, $($detail:tt)*) => { if !$ok { $crate::violated($id, format!($($detail)*)) } };
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().flat_map(|b| [b >> 4, b & 15]).map(|d| char::from_digit(d as u32, 16).unwrap()).collect()
}

pub fn schema(t: &T) -> Schema {
    let options = |ts: &[(u8, T)]| ts.iter().map(|(id, t)| (*id, schema(t))).collect();
    match t {
        T::Bool => Schema::Bool,
        T::Uint(1) => Schema::Uint8,
        T::Uint(2) => Schema::Uint16,
        T::Uint(4) => Schema::Uint32,
        T::Uint(8) => Schema::Uint64,
        T::Uint(16) => Schema::Uint128,
        T::Uint(_) => Schema::Uint256,
        T::ByteVector(n) => Schema::ByteVector(*n),
        T::ByteList(n) => Schema::ByteList(*n),
        T::BitVector(n) => Schema::BitVector(*n),
        T::BitList(n) => Schema::BitList(*n),
        T::Vector(t, n) => Schema::Vector(Box::new(schema(t)), *n),
        T::List(t, n) => Schema::List(Box::new(schema(t)), *n),
        T::Container(ts) => Schema::Container(ts.iter().map(schema).collect()),
        T::Progressive(t, mask) => Schema::Progressive(Box::new(schema(t)), mask.clone()),
        T::Union(ts) => Schema::Union(options(ts)),
        T::Compatible(ts) => Schema::CompatibleUnion(options(ts)),
        T::None => Schema::None,
    }
}

pub fn model_type(s: &Schema) -> T {
    let options = |ts: &[(u8, Schema)]| ts.iter().map(|(id, t)| (*id, model_type(t))).collect();
    match s {
        Schema::Bool => T::Bool,
        Schema::Uint8 => T::Uint(1),
        Schema::Uint16 => T::Uint(2),
        Schema::Uint32 => T::Uint(4),
        Schema::Uint64 => T::Uint(8),
        Schema::Uint128 => T::Uint(16),
        Schema::Uint256 => T::Uint(32),
        Schema::ByteVector(n) => T::ByteVector(*n),
        Schema::ByteList(n) => T::ByteList(*n),
        Schema::BitVector(n) => T::BitVector(*n),
        Schema::BitList(n) => T::BitList(*n),
        Schema::Vector(t, n) => T::Vector(Box::new(model_type(t)), *n),
        Schema::List(t, n) => T::List(Box::new(model_type(t)), *n),
        Schema::Container(ts) => T::Container(ts.iter().map(model_type).collect()),
        Schema::Progressive(t, mask) => T::Progressive(Box::new(model_type(t)), mask.clone()),
        Schema::Union(ts) => T::Union(options(ts)),
        Schema::CompatibleUnion(ts) => T::Compatible(options(ts)),
        Schema::None => T::None,
    }
}

pub fn value(v: &V) -> Value {
    match v {
        V::Bool(b) => Value::Bool(*b),
        V::Uint(le) => match le.len() {
            1 => Value::Uint8(le[0]),
            2 => Value::Uint16(u16::from_le_bytes(le[..].try_into().unwrap())),
            4 => Value::Uint32(u32::from_le_bytes(le[..].try_into().unwrap())),
            8 => Value::Uint64(u64::from_le_bytes(le[..].try_into().unwrap())),
            16 => Value::Uint128(u128::from_le_bytes(le[..].try_into().unwrap())),
            _ => Value::Uint256(le[..].try_into().unwrap()),
        },
        V::Bytes(b) => Value::Bytes(b.clone()),
        V::Bits(b) => Value::Bits(b.clone()),
        V::Seq(vs) => Value::Sequence(vs.iter().map(value).collect()),
        V::Union(id, v) => Value::Selected(*id, Box::new(value(v))),
        V::Compatible(id, v) => Value::CompatibleSelected(*id, Box::new(value(v))),
        V::None => Value::None,
    }
}
