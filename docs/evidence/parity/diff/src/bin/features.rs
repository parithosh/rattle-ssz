//! Runs what the comparison's other harnesses do not reach, and prints one line for each. A line that says `no` is
//! something we lack.
use rattle_ssz::ext::{ExtSchema, ExtValue};
use rattle_ssz::expr::{load_config, load_preset, lookup};
use rattle_ssz::tags::{Size, Tagged};
use rattle_ssz::{Error, Json, Schema, Value};

fn hex(b: &[u8]) -> String { b.iter().map(|b| format!("{b:02x}")).collect() }
fn u64s(n: u64) -> Value { Value::Sequence((1..=n).map(Value::Uint64).collect()) }
fn list(n: usize) -> Schema { Schema::List(Box::new(Schema::Uint64), n) }

fn main() {
    // dynamic-ssz's root of a list without ssz-max is that of a list whose limit is its own length: see features/main.go.
    for n in [0u64, 1, 3, 4, 5, 9, 33] {
        println!("list of {n} under its own length as the limit: {}", list(n as usize).hash_tree_root(&u64s(n)).map(|r| hex(&r)).unwrap_or_else(|e| format!("{e:?}")));
    }
    let unbounded = Schema::List(Box::new(Schema::Uint64), usize::MAX);
    println!("List with a limit of usize::MAX: {:?}", unbounded.hash_tree_root(&u64s(9)).map(|r| hex(&r)));
    let progressive = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    println!("progressive list of 9, no limit: {:?}", progressive.hash_tree_root(&u64s(9)).map(|r| hex(&r)));
    println!("list with a capacity of 0: {:?} {:?}", list(0).encode(&u64s(0)), list(0).encode(&u64s(1)));
    let clash = Schema::CompatibleUnion(vec![(1, Schema::Uint8), (2, Schema::Uint16)]);
    println!("compatible union of uint8 and uint16: {:?}", clash.encode(&Value::CompatibleSelected(1, Box::new(Value::Uint8(1)))));
    // Extended types inside a progressive container: the schema has no form for them. By hand, int16 as uint16.
    let by_hand = Schema::Progressive(Box::new(Schema::Container(vec![ExtSchema::Int16.lowered(false)])), vec![true]);
    let v = ExtValue::Int16(-2).lowered(false).unwrap();
    println!("int16 in a progressive container, lowered by hand: {:?}", by_hand.encode(&Value::Sequence(vec![v])));
    // A stream of unknown length under a cap: the caller counts what it feeds.
    let schema = Schema::ByteList(1 << 20);
    let mut decoder = schema.stream_decoder();
    let (mut fed, cap) = (0, 1000);
    let verdict = loop { if fed + 100 > cap { break "stopped at the cap" } if decoder.feed(&[7; 100]).is_err() { break "refused" } fed += 100 };
    println!("stream with a cap: {verdict} after {fed} bytes, {:?} bytes decoded", match decoder.finish() { Ok(Value::Bytes(b)) => b.len(), _ => 0 });
    let mut out = b"head".to_vec();
    let nine = u64s(2);
    let limited = list(4);
    let mut e = limited.value_encoder(&nine).unwrap();
    e.write(&mut out, usize::MAX);
    println!("encode onto the end of a buffer: {}; size without encoding: {:?}", hex(&out), list(4).encoded_size(&u64s(2)));
    println!("an error says what: {:?}, and not where", Schema::Container(vec![Schema::Bool, Schema::Uint8]).decode(&[2, 0]) == Err(Error::Boolean));
    let doc = list(4).to_json(&u64s(2)).unwrap();
    println!("JSON: {:?}", match &doc { Json::Array(items) => items.len(), _ => 0 });
    println!("JSON reads back: {}", list(4).from_json(&doc) == Ok(u64s(2)));
    let mut table = vec![];
    println!("preset file: {} lines unread; config file: {} unread", load_preset(b"MAX: 2 * 3\n", &mut table), load_config(b"VERSION: 0x05000000\n", &mut table));
    println!("  MAX = {:?}, VERSION = {:?}", lookup(b"MAX", &table), lookup(b"VERSION", &table));
    // Two presets of one type in one process.
    let state = Tagged::List(Box::new(Tagged::Exact(Schema::Uint64)), Size::NamedOr(b"N".to_vec(), 4));
    let (a, b) = (state.resolve(&[(b"N".to_vec(), 8)]).unwrap(), state.resolve(&[]).unwrap());
    println!("two presets side by side: {:?} {:?}", a.encode(&u64s(5)).is_ok(), b.encode(&u64s(5)).is_ok());
}
