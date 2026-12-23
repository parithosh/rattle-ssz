//! The proved functions that rattle-ssz-client builds on, and nothing else: each function here calls a proved one and
//! adds no logic of its own, except where it says so. TRUSTED in what its callers must keep, which nothing checks: a
//! `Node` belongs to the `Hasher` that made it.
//!
//! The packaged crate alone has this module.

use crate::packed::hash::{Plan, Ref, finish, start};
use crate::{Error, Root, structs};

/// The bytes of each field of a container whose fields have these widths, or none if they vary: `parse_fields`, which
/// checks the header, every offset and that nothing is left over.
#[inline]
pub fn fields<'a>(widths: &[Option<usize>], bytes: &'a [u8]) -> Result<Vec<&'a [u8]>, Error> {
    if bytes.len() > u32::MAX as usize { return Err(Error::Overflow); }
    crate::parse_fields(widths, bytes)
}

/// How many items a list's bytes hold, at most `max`. For items of varying size this reads the first offset only, and
/// `fields` checks the rest.
#[inline]
pub fn count(width: Option<usize>, max: usize, bytes: &[u8]) -> Result<usize, Error> {
    if bytes.len() > u32::MAX as usize { return Err(Error::Overflow); }
    crate::codec::list_count(width, max, bytes)
}

/// Whether these bytes are a bit list of at most `limit` bits.
pub fn check_bitlist(bytes: &[u8], limit: usize) -> Result<(), Error> { structs::Bitlist::read(bytes, limit).map(|_| ()) }

/// Whether these bytes are a bit vector of `n` bits.
pub fn check_bitvector(bytes: &[u8], n: usize) -> Result<(), Error> { structs::Bitvector::read(bytes, n).map(|_| ()) }

/// The hash of two nodes.
#[inline]
pub fn pair(left: Root, right: Root) -> Root { crate::sha256::pair(left, right) }

/// A node of a tree that a `Hasher` is planning.
#[derive(Clone, Copy)]
pub struct Node(Ref);

/// Collects the pairs of a tree, and hashes them in batches at the end.
pub struct Hasher(Plan);

impl Hasher {
    /// `size` is about how many bytes the value has. It only sets how much room to take.
    #[inline]
    pub fn new(size: usize) -> Hasher { Hasher(start(size)) }

    #[inline]
    pub fn leaf(&mut self, chunk: Root) -> Node { Node(self.0.leaf(chunk)) }

    #[inline]
    pub fn join(&mut self, left: Node, right: Node) -> Node { Node(self.0.join(left.0, right.0)) }

    /// `mix_in_length`.
    #[inline]
    pub fn mix_in_length(&mut self, node: Node, length: usize) -> Node { Node(self.0.mix(node.0, length)) }

    /// `merkleize(nodes, limit)`.
    pub fn merkleize(&mut self, nodes: &[Node], limit: usize) -> Node {
        let refs: Vec<Ref> = nodes.iter().map(|n| n.0).collect();
        Node(self.0.reduce(&refs, limit))
    }

    /// `merkleize(pack_bytes(data), limit)`, with the limit in chunks.
    #[inline]
    pub fn bytes(&mut self, data: &[u8], limit: usize) -> Node { Node(self.0.bytes(data, limit)) }

    /// `merkleize_progressive(nodes)` of EIP-7916.
    pub fn progressive(&mut self, nodes: &[Node]) -> Node {
        let refs: Vec<Ref> = nodes.iter().map(|n| n.0).collect();
        Node(self.0.spine(&refs, 0))
    }

    /// `merkleize_progressive(pack_bytes(data))`.
    pub fn progressive_bytes(&mut self, data: &[u8]) -> Node {
        let refs = self.0.leaves(data);
        Node(self.0.spine(&refs, 0))
    }

    /// The nodes of a list's items. The loop is not proved; it is the one of `plan_var_items`, which is: once the items
    /// fill a part of the plan, the ones after them are hashed in parts, a plan to each, so that memory stays bounded.
    pub fn nodes<T>(&mut self, items: impl Iterator<Item = T>, node: impl Fn(T, &mut Hasher) -> Node) -> Vec<Node> {
        let mut items = items.peekable();
        let mut refs = Vec::with_capacity(items.size_hint().0);
        let since = self.0.size();
        while !self.0.crowded(since) {
            match items.next() { Some(x) => refs.push(node(x, self).0), None => return refs.into_iter().map(Node).collect() }
        }
        while items.peek().is_some() {
            let mut some = Hasher(crate::packed::hash::part());
            let mut roots = Vec::new();
            while roots.is_empty() || !some.0.crowded(0) {
                match items.next() { Some(x) => roots.push(node(x, &mut some).0), None => break }
            }
            self.0.absorb(some.0, &roots, &mut refs);
        }
        refs.into_iter().map(Node).collect()
    }

    pub(crate) fn open(&mut self, plan: impl FnOnce(&mut Plan) -> Ref) -> Node { Node(plan(&mut self.0)) }

    /// The root at `node`.
    #[inline]
    pub fn finish(self, node: Node) -> Root { finish(self.0, node.0, crate::lanes::wide()) }
}

/// One of rattle-ssz's own structs, under a preset. Its impls, in native.rs, are generated: each hands over to the
/// struct's proved function. The proofs of `write` and `plan` ask that `size` gives no error, which a caller must check.
pub trait Native: Sized {
    /// The bytes that every value takes, if they all take as many.
    fn width(minimal: bool) -> Option<usize>;
    fn read(bytes: &[u8], minimal: bool) -> Result<Self, Error>;
    /// The length of the encoding, or why the value has none: a list over its limit, or 4 GiB.
    fn size(&self, minimal: bool) -> Result<usize, Error>;
    fn write(&self, minimal: bool, out: &mut Vec<u8>);
    fn plan(&self, minimal: bool, h: &mut Hasher) -> Node;
}
