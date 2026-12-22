//! Spec expressions, presets and configs, extended types, and views.

use crate::generate::{F, Tape};
use crate::model::{self, Hasher, T, V};
use crate::{check, describe, hex, schema, value};
use ssz::expr::{Shape, eval, load_config, load_preset, lookup};
use ssz::ext::{ExtSchema, ExtValue};
use ssz::views::{self, Names};
use ssz::{Schema, Value};

pub fn run(data: &[u8]) {
    let mut tape = Tape::new(data);
    match tape.below(4) {
        0 => expression(&mut tape),
        1 => preset(&mut tape),
        2 => extended(&mut tape),
        _ => view(&mut tape),
    }
}

// ---- Expressions

type Table = Vec<(Vec<u8>, u64)>;

/// A second reading of the grammar: tokens first, then precedence by two stacks. Any step outside `u64` is an error.
/// The library refuses more than 2,000 open parentheses, which no text here is long enough to reach.
fn evaluate(text: &[u8], table: &Table) -> Option<u64> {
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Token { Number(u64), Op(u8), Open, Close }
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let c = text[i];
        let word = |start: usize, ok: fn(&u8) -> bool| start + text[start..].iter().take_while(|c| ok(c)).count();
        match c {
            b' ' | b'\t' | b'\r' => i += 1,
            b'(' => { tokens.push(Token::Open); i += 1 }
            b')' => { tokens.push(Token::Close); i += 1 }
            b'+' | b'-' | b'*' | b'/' => { tokens.push(Token::Op(c)); i += 1 }
            b'0'..=b'9' => {
                let end = word(i, |c| c.is_ascii_digit());
                tokens.push(Token::Number(std::str::from_utf8(&text[i..end]).unwrap().parse().ok()?));
                i = end;
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                let end = word(i, |c| c.is_ascii_alphanumeric() || *c == b'_');
                tokens.push(Token::Number(table.iter().rev().find(|e| e.0 == text[i..end])?.1));
                i = end;
            }
            _ => return None,
        }
    }
    fn reduce(numbers: &mut Vec<u64>, op: u8) -> Option<()> {
        let (b, a) = (numbers.pop()?, numbers.pop()?);
        numbers.push(match op { b'+' => a.checked_add(b), b'-' => a.checked_sub(b), b'*' => a.checked_mul(b), _ => a.checked_div(b) }?);
        Some(())
    }
    let rank = |op: u8| if matches!(op, b'*' | b'/') { 2 } else { 1 };
    let (mut numbers, mut ops) = (Vec::new(), Vec::new());
    let mut operand = true;
    for token in tokens {
        match token {
            Token::Number(n) if operand => { numbers.push(n); operand = false }
            Token::Open if operand => ops.push(b'('),
            Token::Close if !operand => loop {
                match ops.pop()? { b'(' => break, op => reduce(&mut numbers, op)? }
            },
            Token::Op(op) if !operand => {
                while ops.last().is_some_and(|top| *top != b'(' && rank(*top) >= rank(op)) { reduce(&mut numbers, ops.pop()?)?; }
                ops.push(op);
                operand = true;
            }
            _ => return None,
        }
    }
    if operand { return None; }
    while let Some(op) = ops.pop() {
        if op == b'(' { return None; }
        reduce(&mut numbers, op)?;
    }
    Some(numbers[0])
}

const NAMES: &[&str] = &["A", "SLOTS_PER_EPOCH", "a_1", "_", "MAX", "Z9"];

fn table(tape: &mut Tape) -> Table {
    (0..tape.below(5)).map(|_| (tape.pick(NAMES).as_bytes().to_vec(), number(tape))).collect()
}

fn number(tape: &mut Tape) -> u64 {
    match tape.below(4) { 0 => tape.pick(&[u64::MAX, u64::MAX - 1, 1 << 63, u32::MAX as u64, 0]), 1 => tape.u64(), _ => tape.below(40) as u64 }
}

fn term(tape: &mut Tape, depth: usize, out: &mut String) {
    let pad = |tape: &mut Tape, out: &mut String| if tape.chance(20) { out.push(tape.pick(&[' ', '\t', '\r'])) };
    pad(tape, out);
    match tape.below(if depth == 0 { 2 } else { 5 }) {
        0 => out.push_str(tape.pick(NAMES)),
        1 => { if tape.chance(10) { out.push_str("00") } out.push_str(&number(tape).to_string()) }
        2 => { out.push('('); term(tape, depth - 1, out); out.push(')') }
        _ => { term(tape, depth - 1, out); pad(tape, out); out.push(tape.pick(&['+', '-', '*', '/'])); term(tape, depth - 1, out) }
    }
    pad(tape, out);
}

fn text(tape: &mut Tape) -> Vec<u8> {
    let mut out = String::new();
    let depth = tape.below(7);
    term(tape, depth, &mut out);
    let mut out = out.into_bytes();
    if tape.has(F::Mutate) && tape.chance(60) {
        let i = tape.below(out.len() + 1);
        let c = tape.pick(b"()+-*/ 09_aZ\n#:.%\x80");
        if tape.chance(50) || i == out.len() { out.insert(i, c) } else { out.remove(i); }
    }
    out
}

fn expression(tape: &mut Tape) {
    let constants = table(tape);
    let text = if tape.has(F::RawBytes) && tape.chance(30) { let mut r = tape.rest(); r.truncate(2000); r } else { text(tape) };
    describe(|| format!("{} expression={:?} constants={constants:?}", tape.features(), String::from_utf8_lossy(&text)));
    let expected = evaluate(&text, &constants);
    check!(EXPR_VALUE, eval(&text, &constants) == expected, "{:?} not {expected:?}", eval(&text, &constants));
    let t = tape.ty();
    let whole = shape(tape, &t).resolve(&[(b"TWO".to_vec(), 2)]);
    check!(EXPR_TYPE, whole.as_ref().map(crate::model_type) == Some(t.clone()), "{t:?} resolves to another type");
    for shape in [Shape::ByteList(text.clone()), Shape::List(Box::new(Shape::Exact(Schema::Bool)), text.clone())] {
        let size = match shape.resolve(&constants) { Some(Schema::ByteList(n) | Schema::List(_, n)) => Some(n as u64), _ => None };
        check!(EXPR_SHAPE, size == expected, "resolves to {size:?} not {expected:?}");
    }
}

/// The type as a shape, each size written as an expression.
fn shape(tape: &mut Tape, t: &T) -> Shape {
    let mut size = |n: usize| match tape.below(2) {
        0 => format!("{n}"),
        _ => format!("({n} / 2) * TWO + {}", n % 2),
    }.into_bytes();
    match t {
        T::ByteVector(n) => Shape::ByteVector(size(*n)),
        T::ByteList(n) => Shape::ByteList(size(*n)),
        T::BitVector(n) => Shape::BitVector(size(*n)),
        T::BitList(n) => Shape::BitList(size(*n)),
        T::Vector(t, n) => { let n = size(*n); Shape::Vector(Box::new(shape(tape, t)), n) }
        T::List(t, n) => { let n = size(*n); Shape::List(Box::new(shape(tape, t)), n) }
        T::Container(ts) => Shape::Container(ts.iter().map(|t| shape(tape, t)).collect()),
        t => Shape::Exact(schema(t)),
    }
}

/// A value as `load_config` documents it: hex digits behind `0x`, a quoted number, or an expression.
fn config_number(text: &[u8], table: &Table, hexes: bool) -> Option<u64> {
    let trimmed = |t: &[u8]| -> Vec<u8> {
        let end = t.iter().rposition(|c| !b" \t\r".contains(c)).map_or(0, |i| i + 1);
        let start = t.iter().position(|c| !b" \t\r".contains(c)).unwrap_or(end);
        t[start.min(end)..end].to_vec()
    };
    let t = trimmed(text);
    if !hexes { return evaluate(&t, table); }
    let t = match t.first() {
        Some(q @ (b'\'' | b'"')) => {
            let end = t[1..].iter().position(|c| c == q)? + 1;
            if end + 1 != t.len() { return None; }
            trimmed(&t[1..end])
        }
        _ => t,
    };
    if t.starts_with(b"0x") || t.starts_with(b"0X") {
        if !t[2..].iter().all(u8::is_ascii_hexdigit) || t.len() == 2 { return None; }
        return u64::from_str_radix(std::str::from_utf8(&t[2..]).unwrap(), 16).ok();
    }
    evaluate(&t, table)
}

fn preset(tape: &mut Tape) {
    let mut start = table(tape);
    let mut file = Vec::new();
    for _ in 0..tape.below(8) {
        let name = tape.pick(NAMES);
        let line = match tape.below(8) {
            0 => format!("# {name}"),
            1 => "  ".to_string(),
            2 => format!("{name}: 0x{:x}", number(tape)),
            3 => format!("{name}: '{}'", number(tape)),
            4 => format!("{name}: \"0X{:X}\" # c", tape.u64()),
            5 => format!(" {name} :{}#", number(tape)),
            _ => format!("{name}: {}", String::from_utf8_lossy(&text(tape))),
        };
        file.extend(line.into_bytes());
        if tape.has(F::Mutate) && tape.chance(15) { let i = tape.below(file.len() + 1); file.insert(i, tape.pick(b"'\"x: #\n0Gg")); }
        file.push(b'\n');
    }
    if tape.chance(50) { file.pop(); }
    describe(|| format!("{} file={:?} constants={start:?}", tape.features(), String::from_utf8_lossy(&file)));
    for hexes in [false, true] {
        let (mut ours, mut model, mut bad) = (start.clone(), start.clone(), 0);
        for line in file.split(|c| *c == b'\n') {
            let line = line.split(|c| *c == b'#').next().unwrap();
            let Some(at) = line.iter().position(|c| !b" \t\r".contains(c)) else { continue };
            let word = line[at..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
            let (name, after) = line[at..].split_at(word);
            let named = name.first().is_some_and(|c| !c.is_ascii_digit());
            let colon = after.iter().position(|c| !b" \t\r".contains(c)).filter(|i| after[*i] == b':');
            match colon.filter(|_| named).and_then(|i| config_number(&after[i + 1..], &model, hexes)) {
                Some(n) => model.push((name.to_vec(), n)),
                None => bad += 1,
            }
        }
        let skipped = if hexes { load_config(&file, &mut ours) } else { load_preset(&file, &mut ours) };
        check!(PRESET_TABLE, ours == model, "hex {hexes}: {ours:?} not {model:?}");
        check!(PRESET_SKIPPED, skipped == bad, "hex {hexes}: {skipped} not {bad}");
        start = ours;
    }
    for name in NAMES {
        let last = start.iter().rev().find(|e| e.0 == name.as_bytes()).map(|e| e.1);
        check!(PRESET_LOOKUP, lookup(name.as_bytes(), &start) == last, "{name}");
    }
}

// ---- Extended types

#[derive(Clone, Debug)]
enum E {
    Plain(T),
    Int(usize),
    Float(usize),
    Big(usize),
    Optional(Box<E>),
    Vector(Box<E>, usize),
    List(Box<E>, usize),
    Container(Vec<E>),
}

fn ext_type(tape: &mut Tape, depth: usize) -> E {
    match tape.below(if depth == 0 { 4 } else { 8 }) {
        0 => { let t = tape.ty(); E::Plain(if model::legal(&t) && crate::checks::least(&t) < 2000 { t } else { T::Uint(8) }) }
        1 => E::Int(tape.pick(&[1, 2, 4, 8])),
        2 => E::Float(tape.pick(&[4, 8])),
        3 => E::Big(tape.pick(&[1, 2, 8, 33, 64, usize::MAX])),
        4 => E::Optional(Box::new(ext_type(tape, depth - 1))),
        5 => E::Vector(Box::new(ext_type(tape, depth - 1)), 1 + tape.below(5)),
        6 => E::List(Box::new(ext_type(tape, depth - 1)), tape.pick(&[1, 3, 9, 1 << 40])),
        _ => E::Container((0..1 + tape.below(4)).map(|_| ext_type(tape, depth - 1)).collect()),
    }
}

impl E {
    /// The standard type with this one's encoding, or with its root, where a big integer is 32 bytes.
    fn lower(&self, root: bool) -> T {
        match self {
            E::Plain(t) => t.clone(),
            E::Int(n) | E::Float(n) => T::Uint(*n),
            E::Big(n) => if root { T::ByteVector(32) } else { T::ByteList(*n) },
            E::Optional(e) => T::Union(vec![(0, T::None), (1, e.lower(root))]),
            E::Vector(e, n) => T::Vector(Box::new(e.lower(root)), *n),
            E::List(e, n) => T::List(Box::new(e.lower(root)), *n),
            E::Container(es) => T::Container(es.iter().map(|e| e.lower(root)).collect()),
        }
    }

    fn schema(&self) -> ExtSchema {
        match self {
            E::Plain(t) => ExtSchema::Standard(schema(t)),
            E::Int(1) => ExtSchema::Int8,
            E::Int(2) => ExtSchema::Int16,
            E::Int(4) => ExtSchema::Int32,
            E::Int(_) => ExtSchema::Int64,
            E::Float(4) => ExtSchema::Float32,
            E::Float(_) => ExtSchema::Float64,
            E::Big(n) => ExtSchema::BigInt(*n),
            E::Optional(e) => ExtSchema::Optional(Box::new(e.schema())),
            E::Vector(e, n) => ExtSchema::Vector(Box::new(e.schema()), *n),
            E::List(e, n) => ExtSchema::List(Box::new(e.schema()), *n),
            E::Container(es) => ExtSchema::Container(es.iter().map(E::schema).collect()),
        }
    }

    /// The extended value that a standard one stands for, and the value to hash; `None` for a big integer that is not
    /// minimal.
    fn raise(&self, v: &V, h: &Hasher) -> Option<(ExtValue, V)> {
        let each = |pairs: Option<Vec<(ExtValue, V)>>| {
            let (a, b) = pairs?.into_iter().unzip();
            Some((ExtValue::Sequence(a), V::Seq(b)))
        };
        Some(match (self, v) {
            (E::Plain(_), v) => (ExtValue::Standard(value(v)), v.clone()),
            (E::Int(_), V::Uint(b)) => (match b[..] {
                [a] => ExtValue::Int8(a as i8),
                [a, b] => ExtValue::Int16(i16::from_le_bytes([a, b])),
                [a, b, c, d] => ExtValue::Int32(i32::from_le_bytes([a, b, c, d])),
                _ => ExtValue::Int64(i64::from_le_bytes(b[..].try_into().unwrap())),
            }, v.clone()),
            (E::Float(4), V::Uint(b)) => (ExtValue::Float32(u32::from_le_bytes(b[..].try_into().unwrap())), v.clone()),
            (E::Float(_), V::Uint(b)) => (ExtValue::Float64(u64::from_le_bytes(b[..].try_into().unwrap())), v.clone()),
            (E::Big(_), V::Bytes(b)) => {
                let (sign, magnitude) = b.split_first()?;
                if *sign > 1 || magnitude.first() == Some(&0) || (magnitude.is_empty() && *sign == 1) { return None; }
                let mut payload = (b.len() as u64).to_le_bytes().to_vec();
                payload.extend(b);
                let digest = h.root(&h.tree(&T::ByteVector(payload.len()), &V::Bytes(payload)));
                (ExtValue::BigInt(*sign == 1, magnitude.to_vec()), V::Bytes(digest.to_vec()))
            }
            (E::Optional(_), V::Union(0, _)) => (ExtValue::Absent, v.clone()),
            (E::Optional(e), V::Union(_, v)) => {
                let (a, b) = e.raise(v, h)?;
                (ExtValue::Present(Box::new(a)), V::Union(1, Box::new(b)))
            }
            (E::Vector(e, _) | E::List(e, _), V::Seq(vs)) => each(vs.iter().map(|v| e.raise(v, h)).collect())?,
            (E::Container(es), V::Seq(vs)) => each(es.iter().zip(vs).map(|(e, v)| e.raise(v, h)).collect())?,
            _ => unreachable!(),
        })
    }

    /// Makes a generated value's big integers minimal.
    fn tidy(&self, v: &mut V) {
        match (self, v) {
            (E::Big(_), V::Bytes(b)) => {
                if b.is_empty() { b.push(0); }
                b[0] &= 1;
                while b.len() > 1 && b[1] == 0 { b.remove(1); }
                if b.len() == 1 { b[0] = 0; }
            }
            (E::Optional(e), V::Union(1, v)) => e.tidy(v),
            (E::Vector(e, _) | E::List(e, _), V::Seq(vs)) => vs.iter_mut().for_each(|v| e.tidy(v)),
            (E::Container(es), V::Seq(vs)) => es.iter().zip(vs).for_each(|(e, v)| e.tidy(v)),
            _ => {}
        }
    }
}

fn extended(tape: &mut Tape) {
    let e = ext_type(tape, 3);
    let t = e.lower(false);
    // A plain `None` sits only where a union puts it.
    if !model::legal(&t) || crate::checks::least(&t) > 1 << 15 { return; }
    let mut v = tape.value(&t, &mut 200);
    if tape.chance(80) { e.tidy(&mut v); }
    let mut bytes = model::encode(&t, &v).unwrap();
    if tape.has(F::Mutate) { tape.mutate(&mut bytes); }
    describe(|| format!("{} extended={e:?} wire={}", tape.features(), hex(&bytes)));
    let h = Hasher::new(model::sha);
    let s = e.schema();
    let expected = model::decode(&t, &bytes).and_then(|v| e.raise(&v, &h));
    let ours = s.decode(&bytes);
    check!(EXT_VERDICT, ours.is_ok() == expected.is_some(), "ours {ours:?}, reference accepts: {}", expected.is_some());
    let (Ok(ours), Some((x, r))) = (ours, expected) else { return };
    check!(EXT_VALUE, ours == x, "{ours:?} not {x:?}");
    check!(EXT_BYTES, s.encode(&x).as_ref() == Ok(&bytes), "re-encoded {:?}", s.encode(&x));
    let root = h.root(&h.tree(&e.lower(true), &r));
    check!(EXT_ROOT, s.hash_tree_root(&x) == Ok(root), "{:?} not {root:?}", s.hash_tree_root(&x));
}

// ---- Views

/// A record type with field names, all the way down.
#[derive(Clone, Debug)]
enum N {
    Leaf(T),
    Record(Vec<(String, N)>),
    Items(Box<N>, bool, usize),
}

impl N {
    fn ty(&self) -> T {
        match self {
            N::Leaf(t) => t.clone(),
            N::Record(fs) => T::Container(fs.iter().map(|f| f.1.ty()).collect()),
            N::Items(n, true, k) => T::List(Box::new(n.ty()), *k),
            N::Items(n, false, k) => T::Vector(Box::new(n.ty()), *k),
        }
    }

    fn names(&self) -> Names {
        match self {
            N::Leaf(_) => Names::Leaf,
            N::Record(fs) => Names::Fields(fs.iter().map(|(n, f)| (n.as_bytes().to_vec(), f.names())).collect()),
            N::Items(n, ..) => Names::Items(Box::new(n.names())),
        }
    }

    /// Another version: fields dropped, added, moved, and changed.
    fn next(&self, tape: &mut Tape) -> N {
        match self {
            N::Leaf(t) => if tape.chance(8) { named(tape, 1) } else { N::Leaf(t.clone()) },
            N::Items(n, list, k) => N::Items(Box::new(n.next(tape)), *list, if tape.chance(10) { k + 1 } else { *k }),
            N::Record(fs) => {
                let mut out = Vec::new();
                for (name, f) in fs {
                    if tape.chance(15) { continue; }
                    out.push((name.clone(), f.next(tape)));
                }
                if out.is_empty() || tape.chance(40) { out.push((format!("new{}", tape.below(3)), named(tape, 1))); }
                if tape.chance(30) { let k = tape.below(out.len()); out.rotate_left(k); }
                N::Record(out)
            }
        }
    }
}

fn named(tape: &mut Tape, depth: usize) -> N {
    match tape.below(if depth == 0 { 1 } else { 4 }) {
        0 => { let t = tape.ty(); N::Leaf(if model::legal(&t) && t != T::None && crate::checks::least(&t) < 500 { t } else { T::Uint(4) }) }
        1 => N::Items(Box::new(named(tape, depth - 1)), tape.chance(50), 1 + tape.below(4)),
        _ => N::Record((0..1 + tape.below(5)).map(|i| (format!("f{i}"), named(tape, depth - 1))).collect()),
    }
}

/// `None` when the shapes differ, or a missing field has no default; `strict` also refuses a missing field.
fn project(from: &N, v: &V, to: &N, strict: bool) -> Option<V> {
    Some(match (from, v, to) {
        (_, v, N::Leaf(_)) => v.clone(),
        (N::Items(a, ..), V::Seq(vs), N::Items(b, ..)) => V::Seq(vs.iter().map(|v| project(a, v, b, strict)).collect::<Option<_>>()?),
        (N::Record(a), V::Seq(vs), N::Record(b)) => V::Seq(b.iter().map(|(name, to)| {
            match a.iter().position(|f| f.0 == *name) {
                Some(i) => project(&a[i].1, &vs[i], to, strict),
                None if strict => None,
                None => model::default(&to.ty()),
            }
        }).collect::<Option<_>>()?),
        _ => return None,
    })
}

/// Whether the strict view refuses the names alone, whatever the value holds.
fn covers(from: &N, to: &N) -> bool {
    match (from, to) {
        (_, N::Leaf(_)) => true,
        (N::Items(a, ..), N::Items(b, ..)) => covers(a, b),
        (N::Record(a), N::Record(b)) => b.iter().all(|(name, to)| a.iter().find(|f| f.0 == *name).is_some_and(|f| covers(&f.1, to))),
        _ => false,
    }
}

/// The type with the names that the library's own tests give a fork's types.
fn of_fork(names: &Names, t: T) -> N {
    match (names, t) {
        (Names::Fields(ns), T::Container(ts)) => {
            assert_eq!(ns.len(), ts.len());
            N::Record(ns.iter().zip(ts).map(|(n, t)| (String::from_utf8(n.0.clone()).unwrap(), of_fork(&n.1, t))).collect())
        }
        (Names::Items(n), T::List(t, k)) => N::Items(Box::new(of_fork(n, *t)), true, k),
        (Names::Items(n), T::Vector(t, k)) => N::Items(Box::new(of_fork(n, *t)), false, k),
        (_, t) => N::Leaf(t),
    }
}

fn view(tape: &mut Tape) {
    use ssz::names as n;
    let from = named(tape, 3);
    let (from, to) = if tape.chance(10) {
        let deneb = |s: bool| if s { of_fork(&n::deneb_beacon_state(), crate::model_type(&ssz::deneb::state(true))) }
            else { of_fork(&n::deneb_signed_beacon_block(), crate::model_type(&ssz::deneb::block(true))) };
        let electra = |s: bool| if s { of_fork(&n::electra_beacon_state(), crate::model_type(&ssz::forks::electra_beacon_state(true))) }
            else { of_fork(&n::electra_signed_beacon_block(), crate::model_type(&ssz::forks::electra_signed_beacon_block(true))) };
        let state = tape.chance(50);
        if tape.chance(50) { (deneb(state), electra(state)) } else { (electra(state), deneb(state)) }
    } else {
        let to = from.next(tape);
        (from, to)
    };
    let (a, b) = (from.ty(), to.ty());
    if !model::legal(&a) || crate::checks::least(&a) > 40_000 || crate::checks::least(&b) > 40_000 { return; }
    let v = tape.value(&a, &mut 150);
    let mut wire = model::encode(&a, &v).unwrap();
    if tape.has(F::Mutate) && tape.chance(30) { tape.mutate(&mut wire); }
    describe(|| format!("{} from={from:?} to={to:?} wire={}", tape.features(), hex(&wire)));
    let decoded = model::decode(&a, &wire);
    let (sa, sb) = (schema(&a), schema(&b));
    let seen = decoded.as_ref().and_then(|v| project(&from, v, &to, false));
    if let Some(v) = &decoded {
        let ours: Option<Value> = views::project(&from.names(), &value(v), &sb, &to.names());
        check!(VIEW_PROJECT, ours == seen.as_ref().map(value), "{ours:?} not {seen:?}");
    }
    check!(VIEW_COVERS, views::covers(&from.names(), &to.names()) == covers(&from, &to), "covers");
    let write = |v: Option<&V>| v.filter(|_| model::legal(&b)).and_then(|v| model::encode(&b, v));
    let expected = write(seen.as_ref());
    let ours = views::reencode(&sa, &from.names(), &wire, &sb, &to.names());
    check!(VIEW_BYTES, ours.as_ref().ok() == expected.as_ref(), "{ours:?} not {expected:?}");
    let strict = views::reencode_strict(&sa, &from.names(), &wire, &sb, &to.names());
    let expected = if covers(&from, &to) { expected } else { None };
    check!(VIEW_STRICT, strict.as_ref().ok() == expected.as_ref(), "{strict:?} not {expected:?}");
}

// ---- Cases for another process

/// A random extended or standard type without unions, as nested JSON arrays, with some wire bytes and the library's
/// root of them, or none where it refuses them. dynssz/main.go reads these.
pub fn export(data: &[u8]) -> Option<String> {
    fn describe(e: &E) -> Option<String> {
        let plain = |t: &T| describe(&E::Plain(t.clone()));
        let all = |xs: Vec<Option<String>>| xs.into_iter().collect::<Option<Vec<_>>>().map(|v| v.join(","));
        let bits = |m: &[bool]| m.iter().map(|b| if *b { '1' } else { '0' }).collect::<String>();
        Some(match e {
            // To dynamic-ssz a limit of zero is no limit.
            E::List(_, 0) | E::Plain(T::List(_, 0) | T::ByteList(0) | T::BitList(0)) => return None,
            E::Int(n) => format!(r#"["int{}"]"#, 8 * n),
            E::Float(n) => format!(r#"["float{}"]"#, 8 * n),
            E::Big(n) => format!(r#"["bigint","{n}"]"#),
            E::Optional(e) => format!(r#"["optional","",{}]"#, describe(e)?),
            E::Vector(e, n) => format!(r#"["vector","{n}",{}]"#, describe(e)?),
            E::List(e, n) => format!(r#"["list","{n}",{}]"#, describe(e)?),
            E::Container(es) => format!(r#"["container","",{}]"#, all(es.iter().map(describe).collect())?),
            E::Plain(t) => match t {
                T::Bool => r#"["bool"]"#.into(),
                T::Uint(n) => format!(r#"["uint{}"]"#, 8 * n),
                T::ByteVector(n) => format!(r#"["vector","{n}",["uint8"]]"#),
                T::ByteList(n) => format!(r#"["list","{n}",["uint8"]]"#),
                T::BitVector(n) => format!(r#"["bitvector","{n}"]"#),
                T::BitList(n) => format!(r#"["bitlist","{n}"]"#),
                T::Vector(t, n) => format!(r#"["vector","{n}",{}]"#, plain(t)?),
                T::List(t, n) => format!(r#"["list","{n}",{}]"#, plain(t)?),
                T::Container(ts) => format!(r#"["container","",{}]"#, all(ts.iter().map(plain).collect())?),
                T::Progressive(t, mask) => match &**t {
                    T::Container(ts) => format!(r#"["container","{}",{}]"#, bits(mask), all(ts.iter().map(plain).collect())?),
                    // The other library's progressive types have no limit.
                    T::List(t, usize::MAX) => format!(r#"["progressive-list","",{}]"#, plain(t)?),
                    T::ByteList(usize::MAX) => r#"["progressive-list","",["uint8"]]"#.into(),
                    T::BitList(usize::MAX) => r#"["progressive-bitlist"]"#.into(),
                    _ => return None,
                },
                _ => return None,
            },
        })
    }
    let mut tape = Tape::new(data);
    // The Go side reads sizes from field tags, so a container goes around the rest.
    let e = match ext_type(&mut tape, 3) {
        e @ (E::Container(_) | E::Plain(T::Container(_))) => e,
        e => E::Container(vec![e]),
    };
    let t = e.lower(false);
    if !model::legal(&t) || crate::checks::least(&t) > 1 << 12 { return None; }
    let text = describe(&e)?;
    let mut v = tape.value(&t, &mut 100);
    e.tidy(&mut v);
    let mut bytes = model::encode(&t, &v).unwrap();
    if tape.has(F::Mutate) { tape.mutate(&mut bytes); }
    let s = e.schema();
    let root = s.decode(&bytes).ok().map(|x| hex(&s.hash_tree_root(&x).unwrap())).unwrap_or_default();
    Some(format!(r#"{{"type":{text},"wire":"{}","root":"{root}"}}"#, hex(&bytes)))
}
