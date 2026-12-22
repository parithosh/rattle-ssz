//! What the fuzz targets share: the independent model, the swarm generator, and the invariants.

#![feature(core_intrinsics)]
#![allow(internal_features)]

pub mod borrowed;
pub mod cached;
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

/// Adds to the case's description.
pub fn note(f: impl FnOnce() -> String) {
    let text = f();
    CASE.with(|c| { let mut c = c.borrow_mut(); c.push(' '); c.push_str(&text); });
}

pub fn report(id: &str, detail: String) {
    let case = CASE.with(|c| c.borrow().clone());
    eprintln!("INVARIANT {} violated: {detail}\ncase: {case}", id.replace('_', "-"));
}

/// Reports the invariant's stable ID and the case when the condition does not hold, and stops in a function named after
/// the invariant. A panic would stop in the same few frames of the standard library each time, and services that group
/// crashes by their stack would take all of them for one.
#[macro_export]
macro_rules! check {
    ($id:ident, $ok:expr, $($detail:tt)*) => {
        if !$ok {
            #[inline(never)]
            #[allow(non_snake_case)]
            fn $id(detail: String) -> ! {
                $crate::report(stringify!($id), detail);
                // Not in a helper: even an inlined one would be the top frame.
                std::intrinsics::abort()
            }
            $id(format!($($detail)*))
        }
    };
}

macro_rules! panics {
    ($($file:literal $name:ident)*) => {
        // Each names its file, or the linker would fold them into one.
        $(#[inline(never)] fn $name() -> ! { std::hint::black_box($file); std::intrinsics::abort() })*
        #[inline(never)] fn panic_elsewhere() -> ! { std::intrinsics::abort() }

        /// Makes a panic of the library stop in a function named after the source file, for the same reason. Every
        /// target calls it once.
        pub fn name_panics() {
            std::panic::set_hook(Box::new(|info| {
                eprintln!("{info}\ncase: {}", CASE.with(|c| c.borrow().clone()));
                match info.location().and_then(|l| l.file().rsplit("ssz/src/").next()) {
                    $(Some($file) => $name(),)*
                    _ => panic_elsewhere(),
                }
            }));
        }
    };
}

panics! {
    "codec.rs" panic_in_codec "packed.rs" panic_in_packed "packed/hash.rs" panic_in_packed_hash "lib.rs" panic_in_lib
    "merkle.rs" panic_in_merkle "streaming.rs" panic_in_streaming "json.rs" panic_in_json "expr.rs" panic_in_expr
    "gindex.rs" panic_in_gindex "hashing.rs" panic_in_hashing "typed.rs" panic_in_typed "views.rs" panic_in_views
    "ext.rs" panic_in_ext "structs.rs" panic_in_structs "sha256.rs" panic_in_sha256
    "structs/deneb.rs" panic_in_deneb "structs/electra.rs" panic_in_electra "structs/fulu.rs" panic_in_fulu
    "structs/gloas.rs" panic_in_gloas "cached.rs" panic_in_cached "cached/pages.rs" panic_in_pages
    "borrowed.rs" panic_in_borrowed "borrowed/deneb.rs" panic_in_borrowed_deneb "borrowed/electra.rs" panic_in_borrowed_electra
    "borrowed/fulu.rs" panic_in_borrowed_fulu "borrowed/gloas.rs" panic_in_borrowed_gloas
    "cached/deneb.rs" panic_in_cached_deneb "cached/electra.rs" panic_in_cached_electra
    "cached/fulu.rs" panic_in_cached_fulu "cached/gloas.rs" panic_in_cached_gloas
    "structs/examples.rs" panic_in_examples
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
