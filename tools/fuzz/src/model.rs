//! SSZ written straight from simple-serialize.md (and EIP-7495, EIP-7916 and EIP-8016 for the progressive types and
//! compatible unions), sharing no code with the library. It favours the text over speed.

use sha2::{Digest, Sha256};

pub type Root = [u8; 32];

#[derive(Clone, Debug, PartialEq)]
pub enum T {
    Bool,
    /// An unsigned integer of this many bytes.
    Uint(usize),
    ByteVector(usize),
    ByteList(usize),
    BitVector(usize),
    BitList(usize),
    Vector(Box<T>, usize),
    List(Box<T>, usize),
    Container(Vec<T>),
    /// The library's progressive wrapper, legal or not: a list, byte list, bit list or container, and active fields.
    Progressive(Box<T>, Vec<bool>),
    Union(Vec<(u8, T)>),
    Compatible(Vec<(u8, T)>),
    None,
}

#[derive(Clone, Debug, PartialEq)]
pub enum V {
    Bool(bool),
    Uint(Vec<u8>),
    Bytes(Vec<u8>),
    Bits(Vec<bool>),
    Seq(Vec<V>),
    Union(u8, Box<V>),
    Compatible(u8, Box<V>),
    None,
}

const OFFSET: u128 = 4;
const SPACE: u128 = 1 << 32;

pub fn is_variable(t: &T) -> bool {
    match t {
        T::ByteList(_) | T::BitList(_) | T::List(..) | T::Union(_) | T::Compatible(_) | T::None => true,
        T::Vector(t, _) | T::Progressive(t, _) => is_variable(t),
        T::Container(ts) => ts.iter().any(is_variable),
        _ => false,
    }
}

/// The bytes a fixed-size type takes.
pub fn size(t: &T) -> u128 {
    match t {
        T::Bool => 1,
        T::Uint(n) | T::ByteVector(n) => *n as u128,
        T::BitVector(n) => (*n as u128).div_ceil(8),
        T::Vector(t, n) => size(t).saturating_mul(*n as u128),
        T::Container(ts) => ts.iter().map(size).sum(),
        T::Progressive(t, _) => size(t),
        _ => unreachable!("not fixed: {t:?}"),
    }
}

fn slot(t: &T) -> u128 {
    if is_variable(t) { OFFSET } else { size(t) }
}

/// Whether the type is legal. A type whose fixed part reaches 2^32 bytes is refused too, as the README says.
pub fn legal(t: &T) -> bool {
    match t {
        T::ByteVector(n) | T::BitVector(n) => *n > 0 && size(t) < SPACE,
        T::Vector(t, n) => **t != T::None && *n > 0 && legal(t) && slot(t).saturating_mul(*n as u128) < SPACE,
        T::List(t, _) => **t != T::None && legal(t),
        T::Container(ts) => {
            !ts.is_empty() && ts.iter().all(|t| *t != T::None && legal(t)) && ts.iter().map(slot).sum::<u128>() < SPACE
        }
        T::Progressive(t, mask) => {
            legal(t)
                && match &**t {
                    T::List(..) | T::ByteList(_) | T::BitList(_) => mask.is_empty(),
                    T::Container(ts) => {
                        mask.len() <= 256 && mask.last() == Some(&true) && mask.iter().filter(|b| **b).count() == ts.len()
                    }
                    _ => false,
                }
        }
        T::Union(options) => {
            !options.is_empty()
                && options.iter().enumerate().all(|(i, (id, t))| {
                    // Explicit selectors are the library's extension; it lets only the first option have 0.
                    *id < 128 && (*id != 0 || i == 0)
                        && options.iter().skip(i + 1).all(|(other, _)| other != id)
                        && (*t != T::None || (i == 0 && *id == 0 && options.len() > 1))
                        && legal(t)
                })
        }
        T::Compatible(options) => {
            !options.is_empty()
                && options.iter().enumerate().all(|(i, (id, t))| {
                    (1..128).contains(id)
                        && *t != T::None
                        && legal(t)
                        && options.iter().skip(i + 1).all(|(other, u)| other != id && compatible(t, u))
                })
        }
        _ => true,
    }
}

/// Byte lists and vectors as the lists and vectors of `byte` that they alias, and progressive limits, which are the
/// library's and not the type's, dropped.
fn unalias(t: &T) -> T {
    let each = |options: &Vec<(u8, T)>| options.iter().map(|(id, t)| (*id, unalias(t))).collect();
    match t {
        T::ByteVector(n) => T::Vector(Box::new(T::Uint(1)), *n),
        T::ByteList(n) => T::List(Box::new(T::Uint(1)), *n),
        T::Vector(t, n) => T::Vector(Box::new(unalias(t)), *n),
        T::List(t, n) => T::List(Box::new(unalias(t)), *n),
        T::Container(ts) => T::Container(ts.iter().map(unalias).collect()),
        T::Progressive(t, mask) => {
            let inner = match unalias(t) {
                T::List(t, _) => T::List(t, usize::MAX),
                T::BitList(_) => T::BitList(usize::MAX),
                t => t,
            };
            T::Progressive(Box::new(inner), mask.clone())
        }
        T::Union(options) => T::Union(each(options)),
        T::Compatible(options) => T::Compatible(each(options)),
        t => t.clone(),
    }
}

/// EIP-8016's compatible Merkleization, with fields named by their place (their slot, in a progressive container).
pub fn compatible(a: &T, b: &T) -> bool {
    agree(&unalias(a), &unalias(b))
}

fn agree(a: &T, b: &T) -> bool {
    match (a, b) {
        (T::List(a, n), T::List(b, m)) | (T::Vector(a, n), T::Vector(b, m)) => n == m && agree(a, b),
        (T::Container(a), T::Container(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| agree(a, b)),
        (T::Progressive(a, m), T::Progressive(b, n)) => match (&**a, &**b) {
            (T::Container(a), T::Container(b)) => {
                let (a, b) = (slots(a, m), slots(b, n));
                a.iter().zip(&b).all(|(a, b)| match (a, b) {
                    (Some(a), Some(b)) => agree(a, b),
                    _ => true,
                })
            }
            (T::Container(_), _) | (_, T::Container(_)) => false,
            (a, b) => agree(a, b),
        },
        (T::Compatible(a), T::Compatible(b)) => a.iter().all(|(_, a)| b.iter().all(|(_, b)| agree(a, b))),
        (a, b) => a == b,
    }
}

fn slots<'a>(fields: &'a [T], mask: &[bool]) -> Vec<Option<&'a T>> {
    let mut fields = fields.iter();
    mask.iter().map(|on| if *on { fields.next() } else { None }).collect()
}

fn bits_to_bytes(bits: impl Iterator<Item = bool>) -> Vec<u8> {
    let mut out = Vec::new();
    for (i, bit) in bits.enumerate() {
        if i % 8 == 0 {
            out.push(0);
        }
        *out.last_mut().unwrap() |= (bit as u8) << (i % 8);
    }
    out
}

fn option(options: &[(u8, T)], id: u8) -> Option<&T> {
    options.iter().find(|o| o.0 == id).map(|o| &o.1)
}

/// `serialize`, or `None` when the value is not one of the (legal) type's.
pub fn encode(t: &T, v: &V) -> Option<Vec<u8>> {
    Some(match (t, v) {
        (T::Bool, V::Bool(b)) => vec![*b as u8],
        (T::Uint(n), V::Uint(le)) if le.len() == *n => le.clone(),
        (T::ByteVector(n), V::Bytes(b)) if b.len() == *n => b.clone(),
        (T::ByteList(n), V::Bytes(b)) if b.len() <= *n => b.clone(),
        (T::BitVector(n), V::Bits(b)) if b.len() == *n => bits_to_bytes(b.iter().copied()),
        (T::BitList(n), V::Bits(b)) if b.len() <= *n => bits_to_bytes(b.iter().copied().chain([true])),
        (T::Vector(t, n), V::Seq(vs)) if vs.len() == *n => parts(vs.iter().map(|v| (&**t, v)))?,
        (T::List(t, n), V::Seq(vs)) if vs.len() <= *n => parts(vs.iter().map(|v| (&**t, v)))?,
        (T::Container(ts), V::Seq(vs)) if vs.len() == ts.len() => parts(ts.iter().zip(vs))?,
        (T::Progressive(t, _), v) => encode(t, v)?,
        (T::Union(options), V::Union(id, v)) | (T::Compatible(options), V::Compatible(id, v)) => {
            let mut out = vec![*id];
            out.extend(encode(option(options, *id)?, v)?);
            out
        }
        (T::None, V::None) => vec![],
        _ => return None,
    })
}

fn parts<'a>(items: impl Iterator<Item = (&'a T, &'a V)>) -> Option<Vec<u8>> {
    let items: Vec<(bool, Vec<u8>)> = items.map(|(t, v)| Some((is_variable(t), encode(t, v)?))).collect::<Option<_>>()?;
    let mut at: usize = items.iter().map(|(var, b)| if *var { 4 } else { b.len() }).sum();
    let (mut head, mut tail) = (Vec::new(), Vec::new());
    for (var, bytes) in items {
        if var {
            head.extend((at as u32).to_le_bytes());
            at += bytes.len();
            tail.extend(bytes);
        } else {
            head.extend(bytes);
        }
    }
    head.extend(tail);
    Some(head)
}

fn offset(bytes: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().unwrap()) as usize)
}

/// Strict deserialization under a legal type: exactly the bytes that `encode` writes.
pub fn decode(t: &T, bytes: &[u8]) -> Option<V> {
    if !is_variable(t) && bytes.len() as u128 != size(t) {
        return None;
    }
    Some(match t {
        T::Bool => match bytes { [0] => V::Bool(false), [1] => V::Bool(true), _ => return None },
        T::Uint(_) => V::Uint(bytes.to_vec()),
        T::ByteVector(_) => V::Bytes(bytes.to_vec()),
        T::ByteList(n) => if bytes.len() <= *n { V::Bytes(bytes.to_vec()) } else { return None },
        T::BitVector(n) => {
            let bit = |i: usize| bytes[i / 8] >> (i % 8) & 1 == 1;
            if (*n..8 * bytes.len()).any(bit) { return None; }
            V::Bits((0..*n).map(bit).collect())
        }
        T::BitList(n) => {
            let last = *bytes.last()?;
            if last == 0 { return None; }
            let len = 8 * (bytes.len() - 1) + last.ilog2() as usize;
            if len > *n { return None; }
            V::Bits((0..len).map(|i| bytes[i / 8] >> (i % 8) & 1 == 1).collect())
        }
        T::Vector(t, n) => {
            if slot(t) * *n as u128 > bytes.len() as u128 { return None; }
            V::Seq(fields(&vec![&**t; *n], bytes)?)
        }
        T::List(t, limit) => {
            let count = if bytes.is_empty() {
                0
            } else if is_variable(t) {
                let first = offset(bytes, 0)?;
                if first == 0 || first % 4 != 0 || first > bytes.len() { return None; }
                first / 4
            } else {
                let w = size(t) as usize;
                if bytes.len() % w != 0 { return None; }
                bytes.len() / w
            };
            if count > *limit { return None; }
            V::Seq(fields(&vec![&**t; count], bytes)?)
        }
        T::Container(ts) => V::Seq(fields(&ts.iter().collect::<Vec<_>>(), bytes)?),
        T::Progressive(t, _) => decode(t, bytes)?,
        T::Union(options) => V::Union(*bytes.first()?, Box::new(decode(option(options, bytes[0])?, &bytes[1..])?)),
        T::Compatible(options) => V::Compatible(*bytes.first()?, Box::new(decode(option(options, bytes[0])?, &bytes[1..])?)),
        T::None => if bytes.is_empty() { V::None } else { return None },
    })
}

fn fields(ts: &[&T], bytes: &[u8]) -> Option<Vec<V>> {
    let mut at = 0;
    let mut starts = Vec::new();
    for t in ts {
        if is_variable(t) { starts.push(offset(bytes, at)?); }
        at += slot(t) as usize;
        if at > bytes.len() { return None; }
    }
    if starts.first().is_none_or(|s| *s != at) && !(starts.is_empty() && at == bytes.len()) { return None; }
    starts.push(bytes.len());
    if starts.windows(2).any(|w| w[0] > w[1]) { return None; }
    let (mut at, mut next) = (0, 0);
    ts.iter()
        .map(|t| {
            let here = at;
            at += slot(t) as usize;
            if is_variable(t) {
                next += 1;
                decode(t, &bytes[starts[next - 1]..starts[next]])
            } else {
                decode(t, &bytes[here..at])
            }
        })
        .collect()
}

/// A Merkle tree. `Zero(d)` is an all-zero subtree with `d` levels below its root.
pub enum Tree {
    Leaf(Root),
    Zero(u32),
    Node(Root, Box<(Tree, Tree)>),
}

pub type Hash = fn(&Root, &Root) -> Root;

pub fn sha(a: &Root, b: &Root) -> Root {
    Sha256::new().chain_update(a).chain_update(b).finalize().into()
}

pub struct Hasher {
    hash: Hash,
    zeros: Vec<Root>,
}

impl Hasher {
    pub fn new(hash: Hash) -> Hasher {
        let mut zeros = vec![[0; 32]];
        for i in 0..70 { zeros.push(hash(&zeros[i], &zeros[i])); }
        Hasher { hash, zeros }
    }

    pub fn root(&self, t: &Tree) -> Root {
        match t { Tree::Leaf(r) | Tree::Node(r, _) => *r, Tree::Zero(d) => self.zeros[*d as usize] }
    }

    pub fn pair(&self, a: Tree, b: Tree) -> Tree {
        Tree::Node((self.hash)(&self.root(&a), &self.root(&b)), Box::new((a, b)))
    }

    /// `merkleize(chunks, limit)`, padding virtually.
    pub fn merkleize(&self, chunks: Vec<Tree>, limit: u128) -> Tree {
        assert!(chunks.len() as u128 <= limit.max(1));
        self.perfect(chunks, limit.max(1).next_power_of_two().ilog2())
    }

    fn perfect(&self, mut chunks: Vec<Tree>, depth: u32) -> Tree {
        if chunks.is_empty() { return Tree::Zero(depth); }
        if depth == 0 { return chunks.pop().unwrap(); }
        let half = usize::try_from(1u128 << (depth - 1)).unwrap_or(usize::MAX).min(chunks.len());
        let right = chunks.split_off(half);
        self.pair(self.perfect(chunks, depth - 1), self.perfect(right, depth - 1))
    }

    /// The current EIP-7916's tree: the binary subtree on the left, the longer chunks' on the right.
    fn progressive(&self, mut chunks: Vec<Tree>, depth: u32) -> Tree {
        if chunks.is_empty() { return Tree::Leaf([0; 32]); }
        let rest = chunks.split_off(chunks.len().min(1 << depth));
        let left = self.perfect(chunks, depth);
        self.pair(left, self.progressive(rest, depth + 2))
    }

    fn mix(&self, tree: Tree, n: usize) -> Tree {
        self.pair(tree, Tree::Leaf(chunk(&(n as u64).to_le_bytes())))
    }

    /// The tree of a value that `encode` accepts.
    pub fn tree(&self, t: &T, v: &V) -> Tree {
        match (t, v) {
            (T::Progressive(t, mask), v) => self.progressive_tree(t, mask, v),
            (T::ByteVector(n), V::Bytes(b)) => self.merkleize(pack(b), (*n as u128).div_ceil(32)),
            (T::ByteList(n), V::Bytes(b)) => self.mix(self.merkleize(pack(b), (*n as u128).div_ceil(32)), b.len()),
            (T::BitVector(n), V::Bits(b)) => {
                self.merkleize(pack(&bits_to_bytes(b.iter().copied())), (*n as u128).div_ceil(256))
            }
            (T::BitList(n), V::Bits(b)) => {
                self.mix(self.merkleize(pack(&bits_to_bytes(b.iter().copied())), (*n as u128).div_ceil(256)), b.len())
            }
            (T::Vector(t, n), V::Seq(vs)) => self.items(t, *n, vs),
            (T::List(t, n), V::Seq(vs)) => self.mix(self.items(t, *n, vs), vs.len()),
            (T::Container(ts), V::Seq(vs)) => {
                self.merkleize(ts.iter().zip(vs).map(|(t, v)| self.tree(t, v)).collect(), ts.len() as u128)
            }
            (T::Union(options), V::Union(id, v)) | (T::Compatible(options), V::Compatible(id, v)) => {
                self.mix(self.tree(option(options, *id).unwrap(), v), *id as usize)
            }
            (T::None, _) => Tree::Leaf([0; 32]),
            _ => Tree::Leaf(chunk(&encode(t, v).unwrap())),
        }
    }

    fn items(&self, t: &T, limit: usize, vs: &[V]) -> Tree {
        match t {
            T::Bool | T::Uint(_) => {
                let bytes: Vec<u8> = vs.iter().flat_map(|v| encode(t, v).unwrap()).collect();
                self.merkleize(pack(&bytes), (limit as u128 * size(t)).div_ceil(32))
            }
            _ => self.merkleize(vs.iter().map(|v| self.tree(t, v)).collect(), limit as u128),
        }
    }

    fn progressive_tree(&self, t: &T, mask: &[bool], v: &V) -> Tree {
        match (t, v) {
            (T::Container(ts), V::Seq(vs)) => {
                let mut fields = ts.iter().zip(vs);
                let chunks = mask
                    .iter()
                    .map(|on| if *on { let (t, v) = fields.next().unwrap(); self.tree(t, v) } else { Tree::Leaf([0; 32]) })
                    .collect();
                self.pair(self.progressive(chunks, 0), Tree::Leaf(chunk(&bits_to_bytes(mask.iter().copied()))))
            }
            (T::List(t, _), V::Seq(vs)) => {
                let chunks = match &**t {
                    T::Bool | T::Uint(_) => pack(&vs.iter().flat_map(|v| encode(t, v).unwrap()).collect::<Vec<_>>()),
                    t => vs.iter().map(|v| self.tree(t, v)).collect(),
                };
                self.mix(self.progressive(chunks, 0), vs.len())
            }
            (T::ByteList(_), V::Bytes(b)) => self.mix(self.progressive(pack(b), 0), b.len()),
            (T::BitList(_), V::Bits(b)) => self.mix(self.progressive(pack(&bits_to_bytes(b.iter().copied())), 0), b.len()),
            _ => unreachable!(),
        }
    }

    /// The node at a generalized index, if the tree has one there.
    pub fn node(&self, tree: &Tree, index: u64) -> Option<Root> {
        if index == 0 { return None; }
        let mut at = tree;
        for level in (0..index.ilog2()).rev() {
            at = match at {
                Tree::Leaf(_) => return None,
                // Below a zero subtree every node is one.
                Tree::Zero(d) => return d.checked_sub(level + 1).map(|d| self.zeros[d as usize]),
                Tree::Node(_, kids) => if index >> level & 1 == 0 { &kids.0 } else { &kids.1 },
            };
        }
        Some(self.root(at))
    }
}

fn chunk(bytes: &[u8]) -> Root {
    let mut out = [0; 32];
    out[..bytes.len()].copy_from_slice(bytes);
    out
}

fn pack(bytes: &[u8]) -> Vec<Tree> {
    bytes.chunks(32).map(|c| Tree::Leaf(chunk(c))).collect()
}

/// `default(type)`; `None` where a compatible union, which has no default, is reached.
pub fn default(t: &T) -> Option<V> {
    Some(match t {
        T::Bool => V::Bool(false),
        T::Uint(n) => V::Uint(vec![0; *n]),
        T::ByteVector(n) => V::Bytes(vec![0; *n]),
        T::ByteList(_) => V::Bytes(vec![]),
        T::BitVector(n) => V::Bits(vec![false; *n]),
        T::BitList(_) => V::Bits(vec![]),
        T::Vector(t, n) => V::Seq(vec![default(t)?; *n]),
        T::List(..) => V::Seq(vec![]),
        T::Container(ts) => V::Seq(ts.iter().map(default).collect::<Option<_>>()?),
        T::Progressive(t, _) => default(t)?,
        T::Union(options) => V::Union(options[0].0, Box::new(default(&options[0].1)?)),
        T::Compatible(_) => return None,
        T::None => V::None,
    })
}
