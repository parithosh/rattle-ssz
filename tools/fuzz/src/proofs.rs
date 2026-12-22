//! Generalized-index arithmetic and proof verification on requests and proofs that no tree has to have made.

use crate::checks::helper_indices;
use crate::generate::Tape;
use crate::model::{Root, sha};
use crate::{check, describe};
use ssz::hashing::{Sha256, verify_proof_with};
use ssz::{Error, MultiProof, Proof};
use std::collections::BTreeMap;

pub fn run(data: &[u8]) {
    let mut tape = Tape::new(data);
    let g = wide(&mut tape);
    let inner = wide(&mut tape);
    describe(|| format!("g={g} inner={inner}"));
    arithmetic(g, inner);
    single(&mut tape, g);
    many(&mut tape);
}

fn wide(tape: &mut Tape) -> u64 {
    match tape.below(4) { 0 => tape.pick(&[0, 1, 2, 3, u64::MAX, u64::MAX - 1, 1 << 63, (1 << 63) - 1]), 1 => tape.below(64) as u64, _ => tape.u64() >> tape.below(64) }
}

fn arithmetic(g: u64, inner: u64) {
    let narrow = |n: u128| u64::try_from(n).map_err(|_| Error::Overflow);
    let depth = |g: u64| (127 - (g as u128).leading_zeros()) as u32;
    check!("GINDEX-DEPTH", ssz::gindex_depth(g).ok() == (g > 0).then(|| depth(g)), "{:?}", ssz::gindex_depth(g));
    check!("GINDEX-SIBLING", ssz::gindex_sibling(g) == g ^ 1, "{}", ssz::gindex_sibling(g));
    check!("GINDEX-PARENT", ssz::gindex_parent(g) == g / 2, "{}", ssz::gindex_parent(g));
    for right in [false, true] {
        check!("GINDEX-CHILD", ssz::gindex_child(g, right) == narrow(2 * g as u128 + right as u128), "{:?}", ssz::gindex_child(g, right));
    }
    // concat_generalized_indices: the inner index's bits after its first, behind the outer's.
    let concat = if g == 0 || inner == 0 { Err(Error::Length) } else {
        let d = depth(inner);
        narrow((g as u128) << d | (inner as u128 - (1 << d)))
    };
    check!("GINDEX-CONCAT", ssz::gindex_concat(g, inner) == concat, "{:?} not {concat:?}", ssz::gindex_concat(g, inner));
    let path: Option<Vec<u64>> = (g > 1).then(|| (0..depth(g)).map(|i| g >> i).collect());
    check!("GINDEX-PATH", ssz::get_path_indices(g).ok() == path, "path of {g}");
    let branch = path.map(|p| p.iter().map(|g| g ^ 1).collect());
    check!("GINDEX-BRANCH", ssz::get_branch_indices(g).ok() == branch, "branch of {g}");
}

fn node(tape: &mut Tape) -> Root {
    let mut out = [0; 32];
    out[tape.below(32)] = tape.byte() % 4;
    out
}

/// `is_valid_merkle_branch` for a branch of any length: exactly as many siblings as the index has levels.
fn single(tape: &mut Tape, g: u64) {
    let n = if g > 1 && tape.chance(80) { g.ilog2() as usize } else { tape.below(70) };
    let siblings: Vec<Root> = (0..n).map(|_| node(tape)).collect();
    let leaf = node(tape);
    let mut root = leaf;
    for (i, s) in siblings.iter().enumerate() {
        root = if i < 64 && g >> i & 1 == 1 { sha(s, &root) } else { sha(&root, s) };
    }
    if tape.chance(20) { root[tape.below(32)] ^= 1; }
    let mut again = leaf;
    for (i, s) in siblings.iter().enumerate() {
        again = if i < 64 && g >> i & 1 == 1 { sha(s, &again) } else { sha(&again, s) };
    }
    let expected = g > 1 && n == g.ilog2() as usize && again == root;
    let slices: Vec<&[u8]> = siblings.iter().map(|s| &s[..]).collect();
    let p = Proof::from_bytes(&leaf, &slices).unwrap();
    describe(|| format!("g={g} leaf={leaf:?} siblings={siblings:?} root={root:?}"));
    check!("PROOF-VERDICT", p.verify(g, root) == expected, "not {expected}");
    check!("PROOF-WITH", verify_proof_with(&p, g, root, &Sha256) == expected, "not {expected}");
    check!("PROOF-BYTES", Proof::from_bytes(&leaf[1..], &slices).is_none() && Proof::from_bytes(&leaf, &[&leaf[..31]]).is_none(), "a short node");
}

/// The specification's `calculate_multi_merkle_root`, refusing what has no helper indices.
fn multi_root(gs: &[u64], leaves: &[Root], helpers: &[Root]) -> Option<Root> {
    let at = helper_indices(gs)?;
    if leaves.len() != gs.len() || helpers.len() != at.len() { return None; }
    let mut nodes: BTreeMap<u64, Root> = gs.iter().copied().zip(leaves.iter().copied()).chain(at.into_iter().zip(helpers.iter().copied())).collect();
    let mut keys: Vec<u64> = nodes.keys().rev().copied().collect();
    let mut i = 0;
    while i < keys.len() {
        let k = keys[i];
        if k > 1 && !nodes.contains_key(&(k / 2)) && let (Some(a), Some(b)) = (nodes.get(&(k & !1)), nodes.get(&(k | 1))) {
            let parent = sha(a, b);
            nodes.insert(k / 2, parent);
            keys.push(k / 2);
        }
        i += 1;
    }
    nodes.get(&1).copied()
}

fn many(tape: &mut Tape) {
    let n = 1 + tape.below(8);
    let depth = tape.below(63) as u32;
    let mut gs: Vec<u64> = Vec::new();
    for _ in 0..n {
        let g = match tape.below(6) {
            0 if !gs.is_empty() => gs[tape.below(gs.len())] ^ 1,
            1 if !gs.is_empty() => gs[tape.below(gs.len())] / 2,
            2 if !gs.is_empty() => gs[tape.below(gs.len())],
            3 => wide(tape),
            _ => 1 << depth.min(5) | tape.below(1 << depth.min(5)) as u64,
        };
        gs.push(g);
    }
    // A request that is to be refused comes with the proof that a verifier skipping the refusal would accept: one leaf
    // for an index asked twice, and helpers for the indices that make a sound request.
    let mut known: BTreeMap<u64, Root> = BTreeMap::new();
    let leaves: Vec<Root> = gs.iter().map(|g| *known.entry(*g).or_insert_with(|| node(tape))).collect();
    let mut sound = Vec::new();
    for g in &gs {
        sound.push(*g);
        if helper_indices(&sound).is_none() { sound.pop(); }
    }
    let at = helper_indices(&gs);
    let mut helpers: Vec<Root> = helper_indices(&sound).iter().flatten().map(|_| node(tape)).collect();
    describe(|| format!("indices={gs:?}"));
    let ours = ssz::get_helper_indices(&gs);
    check!("HELPERS", ours.as_ref().ok() == at.as_ref(), "{ours:?} not {at:?}");
    let kept: Vec<Root> = sound.iter().map(|g| known[g]).collect();
    let mut root = multi_root(&sound, &kept, &helpers).or(leaves.first().copied()).unwrap();
    let mut given = leaves.clone();
    let mut asked = gs.clone();
    match tape.below(8) {
        0 => root[0] ^= 1,
        1 => { given.pop(); }
        2 => helpers.push([0; 32]),
        3 => { helpers.pop(); }
        4 => { asked.swap(0, n - 1); }
        5 => { let i = tape.below(n); asked[i] ^= 1 }
        _ => {}
    }
    describe(|| format!("indices={asked:?} leaves={given:?} helpers={helpers:?} root={root:?}"));
    let expected = multi_root(&asked, &given, &helpers) == Some(root);
    let p = MultiProof { leaves: given, helpers };
    check!("MULTI-VERDICT", p.verify(&asked, root) == expected, "not {expected}");
    check!("MULTI-WITH", p.verify_with(&asked, root, &Sha256) == expected, "not {expected}");
    check!("MULTI-SMALL", p.compress().verify(&asked, root) == expected, "not {expected}");
}
