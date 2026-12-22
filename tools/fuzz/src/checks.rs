//! The invariants. Each has a stable ID, listed in the README.

use crate::check;
use crate::generate::{F, Tape};
use crate::model::{self, Hasher, Root, T, Tree, V};
use crate::{describe, hex, model_type, schema, value};
use ssz::hashing::PairHash;
use ssz::{Decoder, Error, Json, MultiProof, Node, Proof, Schema, Value};
use std::sync::LazyLock;

static SHA: LazyLock<Hasher> = LazyLock::new(|| Hasher::new(model::sha));
static ODD: LazyLock<Hasher> = LazyLock::new(|| Hasher::new(odd));

/// A hash that is neither symmetric nor SHA-256 of the plain pair.
fn odd(a: &Root, b: &Root) -> Root {
    let mut out = model::sha(b, a);
    out[0] ^= 0x5a;
    out
}

struct Odd;
impl PairHash for Odd {
    fn pair(&self, left: Root, right: Root) -> Root { odd(&left, &right) }
}

/// Whether the packed path supports a type: legacy unions are refused where one is reached.
fn has_union(t: &T) -> bool {
    match t {
        T::Union(_) => true,
        T::Vector(t, _) | T::List(t, _) | T::Progressive(t, _) => has_union(t),
        T::Container(ts) => ts.iter().any(has_union),
        T::Compatible(ts) => ts.iter().any(|t| has_union(&t.1)),
        _ => false,
    }
}

/// About how many bytes a value takes at least, with one item in every list.
pub fn least(t: &T) -> u128 {
    match t {
        T::Vector(i, n) => least(i).saturating_add(4).saturating_mul(*n as u128),
        T::Container(ts) => ts.iter().map(least).fold(0, u128::saturating_add),
        T::Progressive(t, _) => least(t),
        T::Union(ts) | T::Compatible(ts) => ts.iter().map(|t| least(&t.1)).max().unwrap_or(0),
        T::BitList(_) => 1,
        T::List(t, _) => least(t),
        T::ByteList(_) | T::None => 0,
        t => model::size(t),
    }
}

/// A random type, a value of it and wire bytes, through every path.
pub fn random_schema(data: &[u8]) {
    let mut tape = Tape::new(data);
    let t = tape.ty();
    let s = schema(&t);
    describe(|| format!("{} type={t:?}", tape.features()));
    if !model::legal(&t) || least(&t) > 1 << 16 {
        return illegal(&mut tape, &t, &s);
    }
    let mut room = if tape.has(F::Long) { 400 } else { 90 };
    let v = tape.value(&t, &mut room);
    if model::encode(&t, &v).unwrap().len() > 1 << 17 { return; }
    let wire = valid(&mut tape, &t, &s, &v);
    let mut bytes = wire.clone();
    if tape.has(F::RawBytes) && tape.chance(30) {
        bytes = tape.rest();
        bytes.truncate(1 << 14);
    } else if tape.has(F::Offsets) && tape.chance(40) {
        tape.move_offsets(&t, &mut bytes);
    } else if tape.has(F::Mutate) {
        tape.mutate(&mut bytes);
    }
    if bytes != wire { wire_bytes(&mut tape, &t, &s, &bytes); }
    if tape.has(F::Default) { default_value(&t, &s, &v); }
    if tape.has(F::WrongType) { wrong_type(&mut tape, &t, &v); }
}

/// A type that no value fits, or whose every value is large: it is refused, and at once.
fn illegal(tape: &mut Tape, t: &T, s: &Schema) {
    let legal = model::legal(t);
    let mut bytes = tape.rest();
    bytes.truncate(4096);
    describe(|| format!("{} type={t:?} wire={}", tape.features(), hex(&bytes)));
    if legal {
        let model = model::decode(t, &bytes).is_some();
        check!(DEC_VERDICT, s.decode(&bytes).is_ok() == model, "model says {model}");
        if !has_union(t) { check!(PACK_VERDICT, s.unpack(&bytes).is_ok() == model, "model says {model}"); }
        return;
    }
    check!(TYPE_DECODE, s.decode(&bytes).is_err(), "an illegal type decodes");
    check!(TYPE_UNPACK, s.unpack(&bytes).is_err(), "an illegal type unpacks");
    check!(TYPE_PREPARE, s.prepare().is_err(), "an illegal type prepares");
    check!(TYPE_DEFAULT, s.default_value().is_err(), "an illegal type has a default");
    check!(TYPE_ENCODE, s.encode(&Value::Sequence(vec![])).is_err(), "an illegal type encodes");
    check!(TYPE_TREE, s.tree(&Value::Bytes(vec![])).is_err(), "an illegal type has a root");
}

fn valid(tape: &mut Tape, t: &T, s: &Schema, v: &V) -> Vec<u8> {
    let wire = model::encode(t, v).unwrap();
    let ours = value(v);
    describe(|| format!("{} type={t:?} wire={}", tape.features(), hex(&wire)));
    match s.encode(&ours) {
        Ok(b) => check!(ENC_BYTES, b == wire, "encoded {}", hex(&b)),
        Err(e) => check!(ENC_VERDICT, false, "{e:?} for a valid value"),
    }
    check!(ENC_SIZE, s.encoded_size(&ours).as_ref().ok() == Some(&wire.len()), "{:?}", s.encoded_size(&ours));
    let tree = SHA.tree(t, v);
    let root = SHA.root(&tree);
    match s.tree(&ours) {
        Ok(node) => {
            check!(ROOT_TREE, node.root() == root, "root {} not {}", hex(&node.root()), hex(&root));
            if tape.has(F::Proof) { proofs(tape, &node, &tree); }
            if tape.has(F::OtherHash) { other_hash(tape, t, s, v, &ours, &node); }
        }
        Err(e) => check!(ROOT_VERDICT, false, "{e:?} for a valid value"),
    }
    wire_bytes(tape, t, s, &wire);
    if tape.has(F::Stream) { encoders(tape, s, &ours, &wire); }
    if tape.has(F::Json) { json(tape, t, s, v, &ours); }
    if tape.has(F::Typed) { typed(tape, t, s, v); }
    wire
}

/// Any bytes under a legal type: the verdict, value, bytes and root of every decoder.
fn wire_bytes(tape: &mut Tape, t: &T, s: &Schema, bytes: &[u8]) {
    describe(|| format!("{} type={t:?} wire={}", tape.features(), hex(bytes)));
    let model = model::decode(t, bytes);
    if let Some(v) = &model {
        assert_eq!(model::encode(t, v).unwrap(), bytes, "the model is not canonical");
    }
    let root = model.as_ref().map(|v| SHA.root(&SHA.tree(t, v)));
    compare(tape, t, s, bytes, model.as_ref().map(value), root);
}

/// The library's decoders against a verdict and root from elsewhere.
pub fn compare(tape: &mut Tape, t: &T, s: &Schema, bytes: &[u8], expected: Option<Value>, root: Option<Root>) {
    let ours = s.decode(bytes);
    check!(DEC_VERDICT, ours.is_ok() == expected.is_some(), "ours {:?}, reference accepts: {}", ours.as_ref().err(), expected.is_some());
    if let Ok(v) = &ours {
        check!(DEC_VALUE, Some(v) == expected.as_ref(), "decoded {v:?}");
        check!(DEC_CANON, s.encode(v).as_deref() == Ok(bytes), "re-encoded {:?}", s.encode(v));
        check!(ROOT_VALUE, s.hash_tree_root(v).ok() == root, "root {:?} not {root:?}", s.hash_tree_root(v));
        // `hash_tree_root` goes through the packed path; `tree` is the recursive one.
        if tape.has(F::Proof) { check!(ROOT_TREE, s.tree(v).ok().map(|t| t.root()) == root, "root of the tree"); }
    }
    if tape.has(F::Packed) || !tape.has(F::Stream) { packed(t, s, bytes, &ours, root); }
    if tape.has(F::Stream) {
        let mut whole = Decoder::new();
        let mut parts = s.stream_decoder();
        for chunk in chunks(tape, bytes) {
            check!(STREAM_FEED, whole.feed(chunk).is_ok() && parts.feed(chunk).is_ok(), "a short chunk is refused");
        }
        check!(STREAM_BUFFERED, whole.finish(s) == ours, "Decoder differs from decode");
        let parts = parts.finish();
        check!(STREAM_VERDICT, parts.is_ok() == ours.is_ok(), "StreamDecoder {:?}, decode {:?}", parts.err(), ours.err());
        check!(STREAM_VALUE, parts.ok() == ours.ok(), "StreamDecoder reads another value");
    }
}

pub fn packed(t: &T, s: &Schema, bytes: &[u8], ours: &Result<Value, Error>, root: Option<Root>) {
    let record = s.unpack(bytes);
    if has_union(t) {
        check!(PACK_UNION, record.is_err() || !matches!(t, T::Union(_)), "a legacy union unpacks");
        if record.is_err() { return; }
    }
    check!(PACK_VERDICT, record.is_ok() == ours.is_ok(), "unpack {:?}, decode {:?}", record.as_ref().err(), ours.as_ref().err());
    let again = s.prepare().unwrap().unpack(bytes);
    check!(PACK_PREPARED, again.as_ref().err() == record.as_ref().err(), "{:?} not {:?}", again.as_ref().err(), record.as_ref().err());
    let (Ok(record), Ok(again)) = (record, again) else {
        let e = s.unpack(bytes).err();
        check!(PACK_ERROR, e.as_ref() == ours.as_ref().err(), "unpack {e:?}, decode {:?}", ours.as_ref().err());
        return;
    };
    check!(PACK_BYTES, record.encode() == bytes && again.encode() == bytes, "re-encoded {}", hex(&record.encode()));
    check!(PACK_VALUE, Ok(&record.expand()) == ours.as_ref(), "expand gives another value");
    // `variable` gives the children at offsets, in order.
    let shape = if let Schema::Progressive(inner, _) = s { inner } else { s };
    if let (Schema::Container(fields), Ok(Value::Sequence(items))) = (shape, ours) {
        let at_offsets = fields.iter().zip(items).filter(|(f, _)| model::is_variable(&model_type(f)));
        let mut n = 0;
        for (i, (f, v)) in at_offsets.enumerate() {
            let child = record.variable(i);
            check!(PACK_CHILD, child.map(|c| c.encode()) == f.encode(v).ok(), "variable child {i}");
            check!(PACK_CHILD, child.map(|c| c.hash_tree_root()) == f.hash_tree_root(v).ok(), "root of variable child {i}");
            n = i + 1;
        }
        check!(PACK_CHILD, record.variable(n).is_none(), "a variable child past the last");
    }
    for (kernel, r) in [("default", record.hash_tree_root()), ("lanes", ssz::root_with_kernel(&record, false)),
                        ("wide", ssz::root_with_kernel(&record, true)), ("prepared", again.hash_tree_root())] {
        check!(PACK_ROOT, Some(r) == root, "{kernel} root {} not {root:?}", hex(&r));
    }
}

fn chunks<'b>(tape: &mut Tape, mut bytes: &'b [u8]) -> Vec<&'b [u8]> {
    let most = tape.pick(&[1, 2, 5, 40, 4000]);
    let mut out = Vec::new();
    while !bytes.is_empty() {
        let n = if bytes.len() > 3000 && most < 40 { 40 } else { tape.below(most + 1) };
        let (a, b) = bytes.split_at(n.min(bytes.len()));
        out.push(a);
        bytes = b;
    }
    out
}

fn encoders(tape: &mut Tape, s: &Schema, v: &Value, wire: &[u8]) {
    let (mut a, mut b) = (s.encoder(v).unwrap(), s.value_encoder(v).unwrap());
    let (mut x, mut y) = (Vec::new(), Vec::new());
    // `ValueEncoder` holds a window of a 64th of the encoding for writes smaller than that.
    let most = tape.pick(&[1, 3, 40, 4000]).max(wire.len() / 1000);
    while x.len() < wire.len() || y.len() < wire.len() {
        let n = 1 + tape.below(most);
        let left = wire.len() - x.len();
        check!(STREAM_WRITE, a.write(&mut x, n) == n.min(left) && b.write(&mut y, n) == n.min(left), "a write of {n} is short");
        check!(STREAM_LEFT, a.remaining() == wire.len() - x.len() && b.remaining() == wire.len() - y.len(), "wrong remaining");
        check!(STREAM_BYTES, wire[..x.len()][x.len() - n.min(left)..] == x[x.len() - n.min(left)..] && x[x.len() - n.min(left)..] == y[y.len() - n.min(left)..], "wrote {} and {}", hex(&x), hex(&y));
    }
}

fn default_value(t: &T, s: &Schema, v: &V) {
    let expected = model::default(t);
    check!(DEFAULT, s.default_value().ok() == expected.as_ref().map(value), "{:?} not {expected:?}", s.default_value());
    check!(IS_ZERO, s.is_zero(&value(v)) == (Some(v) == expected.as_ref()), "is_zero of {v:?}");
}

/// The value under a type like its own but for one change.
fn wrong_type(tape: &mut Tape, t: &T, v: &V) {
    let u = tape.damage(t.clone());
    describe(|| format!("{} type={u:?} value={v:?}", tape.features()));
    let s = schema(&u);
    let v2 = value(v);
    let expected = if model::legal(&u) { model::encode(&u, v) } else { None };
    check!(ENC_VERDICT, s.encode(&v2).ok() == expected, "{:?} not {expected:?}", s.encode(&v2));
    check!(ENC_SIZE, s.encoded_size(&v2).ok() == expected.as_ref().map(Vec::len), "{:?}", s.encoded_size(&v2));
    check!(ROOT_VERDICT, s.hash_tree_root(&v2).is_ok() == expected.is_some(), "a root without an encoding");
}

fn other_hash(tape: &mut Tape, t: &T, s: &Schema, v: &V, ours: &Value, node: &Node) {
    let sha = node.root();
    check!(HASH_SHA, node.root_with(&ssz::hashing::Sha256) == sha, "root_with(Sha256) is not the root");
    let tree = ODD.tree(t, v);
    let root = ODD.root(&tree);
    check!(HASH_ROOT, s.hash_tree_root_with(ours, &Odd) == Ok(root), "root under another hash");
    let g = index(tape, &tree);
    let proof = node.prove_with(g, &Odd);
    check!(HASH_NODE, node.get_with(g, &Odd) == ODD.node(&tree, g), "node {g} under another hash");
    check!(HASH_PROVE, proof.is_some() == (g > 1 && ODD.node(&tree, g).is_some()), "proof of {g}");
    if let Some(p) = proof {
        check!(HASH_VERIFY, ssz::hashing::verify_proof_with(&p, g, root, &Odd), "proof of {g} fails");
        let gs = claims(tape, &tree);
        if let Some(m) = node.prove_many_with(&gs, &Odd) {
            check!(HASH_MULTI, m.verify_with(&gs, root, &Odd), "multiproof of {gs:?} fails");
        }
    }
}

/// An index that a walk of the tree reaches, or one near it.
fn index(tape: &mut Tape, tree: &Tree) -> u64 {
    if tape.chance(10) { return tape.u64() >> tape.below(64); }
    let mut g = 1u64;
    let mut at = tree;
    loop {
        if tape.chance(8) { return g; }
        let right = tape.chance(50) as u64;
        let next = 2 * g + right;
        match at {
            Tree::Node(_, kids) if g < 1 << 62 => { at = if right == 0 { &kids.0 } else { &kids.1 }; g = next }
            Tree::Zero(d) if *d > 0 && g < 1 << 50 => {
                let down = 1 + tape.below((*d as usize).min(8)) as u32;
                return (g << down | tape.below(1 << down) as u64) + tape.chance(10) as u64;
            }
            _ => return if tape.chance(15) { next } else { g },
        }
    }
}

fn claims(tape: &mut Tape, tree: &Tree) -> Vec<u64> {
    (0..1 + tape.below(6)).map(|_| index(tape, tree)).collect()
}

/// The specification's `get_helper_indices`, or nothing for a request that no multiproof answers.
pub fn helper_indices(gs: &[u64]) -> Option<Vec<u64>> {
    use std::collections::BTreeSet;
    let mut path = BTreeSet::new();
    let set: BTreeSet<u64> = gs.iter().copied().collect();
    if gs.is_empty() || set.len() != gs.len() { return None; }
    for g in gs {
        if *g < 2 { return None; }
        let mut g = *g;
        while g > 1 {
            path.insert(g);
            g /= 2;
            if set.contains(&g) { return None; }
        }
    }
    Some(path.iter().map(|g| g ^ 1).filter(|g| !path.contains(g)).collect::<BTreeSet<_>>().into_iter().rev().collect())
}

fn proofs(tape: &mut Tape, node: &Node, tree: &Tree) {
    let root = SHA.root(tree);
    for _ in 0..4 {
        let g = index(tape, tree);
        let expected = SHA.node(tree, g);
        check!(NODE_GET, node.get(g) == expected, "node {g}: {:?} not {expected:?}", node.get(g));
        let proof = node.prove(g);
        check!(PROOF_SOME, proof.is_some() == (g > 1 && expected.is_some()), "proof of {g}: {}", proof.is_some());
        let Some(p) = proof else { continue };
        check!(PROOF_LEAF, Some(p.leaf) == expected, "leaf of {g}");
        let branch: Option<Vec<Root>> = (0..g.ilog2()).map(|i| SHA.node(tree, (g >> i) ^ 1)).collect();
        check!(PROOF_BRANCH, Some(&p.siblings) == branch.as_ref(), "siblings of {g}");
        check!(PROOF_VERIFY, p.verify(g, root), "proof of {g} fails");
        check!(PROOF_INDEX, !p.verify(g ^ 1, root) || p.leaf == p.siblings[0], "proof of {g} passes for its sibling");
        let mut bad = Proof { leaf: p.leaf, siblings: p.siblings.clone() };
        match tape.below(4) {
            0 => bad.leaf[tape.below(32)] ^= 1 << tape.below(8),
            1 => { let i = tape.below(bad.siblings.len()); bad.siblings[i][tape.below(32)] ^= 1 << tape.below(8) }
            2 => { bad.siblings.pop(); }
            _ => bad.siblings.push([0; 32]),
        }
        check!(PROOF_FORGED, !bad.verify(g, root), "a changed proof of {g} passes");
    }
    let gs = claims(tape, tree);
    multiproof(tape, node, tree, &gs);
}

fn multiproof(tape: &mut Tape, node: &Node, tree: &Tree, gs: &[u64]) {
    let root = SHA.root(tree);
    let helpers = helper_indices(gs);
    check!(HELPERS, ssz::get_helper_indices(gs).ok() == helpers, "helpers of {gs:?}: {:?} not {helpers:?}", ssz::get_helper_indices(gs));
    let expected = helpers.and_then(|hs| {
        let read = |gs: &[u64]| gs.iter().map(|g| SHA.node(tree, *g)).collect::<Option<Vec<Root>>>();
        Some((read(gs)?, read(&hs)?))
    });
    let proof = node.prove_many(gs);
    check!(MULTI_SOME, proof.is_some() == expected.is_some(), "multiproof of {gs:?}: {}", proof.is_some());
    let (Some(p), Some((leaves, helpers))) = (proof, expected) else { return };
    check!(MULTI_NODES, p.leaves == leaves && p.helpers == helpers, "nodes of {gs:?}");
    check!(MULTI_VERIFY, p.verify(gs, root), "multiproof of {gs:?} fails");
    let small = p.compress();
    let back = small.decompress();
    check!(MULTI_COMPRESS, back.leaves == p.leaves && back.helpers == p.helpers && small.verify(gs, root), "compressed {gs:?}");
    let mut bad = MultiProof { leaves: p.leaves.clone(), helpers: p.helpers.clone() };
    match tape.below(4) {
        0 => { let i = tape.below(bad.leaves.len()); bad.leaves[i][tape.below(32)] ^= 1 }
        1 if !bad.helpers.is_empty() => { let i = tape.below(bad.helpers.len()); bad.helpers[i][tape.below(32)] ^= 1 }
        2 => { bad.leaves.pop(); }
        _ => bad.helpers.push([0; 32]),
    }
    check!(MULTI_FORGED, !bad.verify(gs, root), "a changed multiproof of {gs:?} passes");
}

/// The specification's JSON mapping. `None` where it has none: a legacy union's `None`.
pub fn document(t: &T, v: &V) -> Option<Json> {
    let hexed = |t: &T, v: &V| Json::Text(format!("0x{}", hex(&model::encode(t, v).unwrap())).into_bytes());
    Some(match (t, v) {
        (T::Bool, V::Bool(b)) => Json::Bool(*b),
        (T::Uint(_), V::Uint(le)) => Json::Text(decimal(le).into_bytes()),
        (T::Vector(t, _) | T::List(t, _), V::Seq(vs)) => Json::Array(vs.iter().map(|v| document(t, v)).collect::<Option<_>>()?),
        (T::Container(ts), V::Seq(vs)) => Json::Object(ts.iter().zip(vs).map(|(t, v)| document(t, v)).collect::<Option<_>>()?),
        (T::Progressive(t, _), v) => document(t, v)?,
        (T::Union(ts), V::Union(id, v)) | (T::Compatible(ts), V::Compatible(id, v)) => {
            let t = &ts.iter().find(|o| o.0 == *id).unwrap().1;
            Json::Selection(id.to_string().into_bytes(), Box::new(document(t, v)?))
        }
        (T::None, _) => return None,
        (t, v) => hexed(t, v),
    })
}

fn decimal(le: &[u8]) -> String {
    let mut digits = vec![0u8];
    for b in le.iter().rev() {
        let mut carry = *b as u32;
        for d in digits.iter_mut() {
            carry += *d as u32 * 256;
            *d = (carry % 10) as u8;
            carry /= 10;
        }
        while carry > 0 { digits.push((carry % 10) as u8); carry /= 10; }
    }
    digits.iter().rev().map(|d| (b'0' + d) as char).collect()
}

fn json(tape: &mut Tape, t: &T, s: &Schema, v: &V, ours: &Value) {
    let expected = document(t, v);
    let doc = s.to_json(ours).ok();
    check!(JSON_WRITE, doc == expected, "{doc:?} not {expected:?}");
    let Some(mut doc) = doc else { return };
    check!(JSON_READ, s.from_json(&doc).as_ref() == Ok(ours), "read back {:?}", s.from_json(&doc));
    break_json(tape, &mut doc);
    if let Ok(v) = s.from_json(&doc) {
        check!(JSON_STRICT, s.to_json(&v).as_ref() == Ok(&doc), "{doc:?} is read as {v:?}");
        check!(JSON_ENCODES, s.encode(&v).is_ok(), "{doc:?} is read as a value that does not encode");
    }
}

fn break_json(tape: &mut Tape, doc: &mut Json) {
    match doc {
        Json::Array(ds) | Json::Object(ds) if !ds.is_empty() && tape.chance(80) => {
            let i = tape.below(ds.len());
            break_json(tape, &mut ds[i]);
        }
        Json::Array(ds) | Json::Object(ds) => if tape.chance(50) { ds.pop(); } else { ds.push(Json::Bool(true)) },
        Json::Selection(id, d) => if tape.chance(70) { break_json(tape, d) } else { break_text(tape, id) },
        Json::Text(text) => break_text(tape, text),
        Json::Bool(b) => *b = !*b,
    }
}

fn break_text(tape: &mut Tape, text: &mut Vec<u8>) {
    let i = tape.below(text.len() + 1);
    let c = tape.pick(b"0123456789abcdefABCDEFx-+ .g:/\0\xff@`GW");
    match tape.below(4) {
        0 => text.insert(i, c),
        1 if i < text.len() => text[i] = c,
        2 if i < text.len() => { text.remove(i); }
        _ => text.truncate(i),
    }
}

/// `Rooted::set` against the tree of the changed value.
fn typed(tape: &mut Tape, t: &T, s: &Schema, v: &V) {
    let Ok(mut rooted) = s.rooted(value(v)) else {
        let composite = match t {
            T::Container(_) => true,
            T::Vector(t, _) | T::List(t, _) => !matches!(**t, T::Bool | T::Uint(_)),
            _ => false,
        };
        check!(TYPED_SOME, !composite, "no typed access to a composite");
        return;
    };
    let V::Seq(mut vs) = v.clone() else { return };
    for _ in 0..3 {
        if vs.is_empty() { break; }
        let i = tape.below(vs.len());
        let field = match t { T::Container(ts) => &ts[i], T::Vector(t, _) | T::List(t, _) => &**t, _ => return };
        let new = tape.value(field, &mut 40);
        check!(TYPED_SET, rooted.set(i, value(&new)).is_ok(), "set {i} to {new:?} is refused");
        vs[i] = new;
        check!(TYPED_GET, rooted.get(i) == Some(&value(&vs[i])), "get {i}");
    }
    let tree = SHA.tree(t, &V::Seq(vs.clone()));
    check!(TYPED_ROOT, rooted.root() == SHA.root(&tree), "root after set, value {vs:?}");
    let g = index(tape, &tree);
    check!(TYPED_NODE, rooted.tree().get(g) == SHA.node(&tree, g), "node {g} after set");
    check!(TYPED_PAST, rooted.set(vs.len(), Value::None).is_err(), "set past the end");
}

/// Bytes for a consensus type: a generated value's, changed or not, or the input itself.
pub fn consensus_bytes(tape: &mut Tape, t: &T) -> Vec<u8> {
    if tape.has(F::RawBytes) && tape.chance(10) { return tape.rest(); }
    let mut room = if tape.has(F::Long) { 600 } else { 60 };
    let v = tape.value(t, &mut room);
    let mut bytes = model::encode(t, &v).unwrap();
    if tape.has(F::Offsets) && tape.chance(50) { tape.move_offsets(t, &mut bytes); }
    if tape.has(F::Mutate) { tape.mutate(&mut bytes); }
    bytes
}

/// The model's type for a library schema.
pub fn mirror(s: &Schema) -> T { model_type(s) }
