//! Proofs and multiproofs of random values: proofs SCHEMAS CASES SEED | (go run ./proofs SCHEMAS). Each line has a wire,
//! a set of generalized indices, our proof of them, and whether we accept that proof once damaged.
use parity_diff::{Env, Rng, extended, tagged, value};
use rattle_ssz::chunked::ChunkHash;
use rattle_ssz::hashing::{PairHash, Sha256};
use rattle_ssz::{MultiProof, Proof, Root};
use serde_json::{Value as J, json};

fn hex(b: &[u8]) -> String { b.iter().map(|b| format!("{b:02x}")).collect() }

/// A hash other than SHA-256: SHA-256 of the two halves swapped.
struct Swapped;
impl PairHash for Swapped { fn pair(&self, left: Root, right: Root) -> Root { Sha256.pair(right, left) } }

/// Hashes over chunks that are not 32 bytes: SHA-256 of the first 32 bytes of each side, then of the last 32, cut to size.
struct Wide(usize);
impl ChunkHash for Wide {
    fn chunk_size(&self) -> usize { self.0 }
    fn pair(&self, l: &[u8], r: &[u8]) -> Vec<u8> {
        let part = |x: &[u8]| -> Root { x.try_into().unwrap() };
        let n = self.0;
        let mut out = Sha256.pair(part(&l[..32]), part(&r[..32])).to_vec();
        out.extend(Sha256.pair(part(&l[n - 32..]), part(&r[n - 32..])));
        out.truncate(n);
        out
    }
}

fn all(hs: &[[u8; 32]]) -> Vec<String> { hs.iter().map(|h| hex(h)).collect() }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (cases, seed): (usize, u64) = (args[2].parse().unwrap(), args[3].parse().unwrap());
    for line in std::fs::read_to_string(&args[1]).unwrap().lines() {
        let row: J = serde_json::from_str(line).unwrap();
        if extended(&row["type"]) { continue }
        let id = row["id"].as_u64().unwrap();
        let env: Env = row["presets"][0].as_object().unwrap().iter().map(|(k, v)| (k.as_bytes().to_vec(), v.as_u64().unwrap())).collect();
        let s = tagged(&row["type"]).resolve(&env).unwrap();
        let r = &mut Rng(seed ^ id << 32);
        // Swarm: how indices are drawn, and how a proof is damaged.
        let shapes: Vec<usize> = (0..4).filter(|_| r.coin()).collect();
        let harms: Vec<usize> = (0..7).filter(|_| r.coin()).collect();
        for _ in 0..cases {
            let v = value(&s, r);
            let (wire, tree) = (s.encode(&v).unwrap(), s.tree(&v).unwrap());
            let root = tree.root();
            let wide = [32, 40, 48, 64].map(|n| hex(&s.hash_tree_root_chunked(&v, &Wide(n)).unwrap()));
            // Walk down from the root while there is a node, and stop at random; `none` sometimes steps past the leaves.
            let mut walk = |r: &mut Rng, past: bool| {
                let mut i = 1u64;
                loop {
                    let next = 2 * i + r.coin() as u64;
                    if tree.get(next).is_none() { return if past { next } else { i } }
                    i = next;
                    if r.below(7) == 0 || i > 1 << 60 { return i }
                }
            };
            let mut at: Vec<u64> = (0..1 + r.below(5)).map(|_| walk(r, false)).collect();
            if !shapes.contains(&0) { at.sort(); at.dedup() }
            if shapes.contains(&1) { at.reverse() }
            if shapes.contains(&2) && r.below(4) == 0 { at.push(walk(r, true)) }
            if shapes.contains(&3) && r.below(4) == 0 { let i = at[0]; at.push(i / 2) }
            let one = tree.prove(at[0]);
            let many = tree.prove_overlapping(&at);
            // Where the strict functions take the request too, they give the same proof and the same verdict.
            let strict = tree.prove_many(&at).map(|p| (p.leaves, p.helpers));
            assert!(strict.is_none() || strict == many.as_ref().map(|p| (p.leaves.clone(), p.helpers.clone())));
            let mut out = json!({"schema": id, "wire": hex(&wire), "root": hex(&root), "swapped": hex(&tree.root_with(&Swapped)), "wide": wide, "swapped_one": tree.prove_with(at[0], &Swapped).map(|p| all(&p.siblings)), "indices": at, "shapes": shapes, "harms": harms,
                "one": one.as_ref().map(|p| [vec![hex(&p.leaf)], all(&p.siblings)]),
                "many": many.as_ref().map(|p| [all(&p.leaves), all(&p.helpers)])});
            // Damage a proof, or its claim, and say whether we still accept it.
            if let (Some(one), Some(many)) = (one, many) {
                let (mut p, mut q, mut i, mut js) = (Proof { leaf: one.leaf, siblings: one.siblings.clone() }, MultiProof { leaves: many.leaves.clone(), helpers: many.helpers.clone() }, at[0], at.clone());
                if !harms.is_empty() {
                    match harms[r.below(harms.len())] {
                        0 => { p.leaf[r.below(32)] ^= 1; let k = r.below(q.leaves.len()); q.leaves[k][r.below(32)] ^= 1 }
                        1 => { if !p.siblings.is_empty() { p.siblings.pop(); } if !q.helpers.is_empty() { q.helpers.pop(); } }
                        2 => { p.siblings.push([0; 32]); q.helpers.push([0; 32]) }
                        3 => { i ^= 1; let k = r.below(js.len()); js[k] ^= 1 }
                        4 => { if p.siblings.len() > 1 { let n = p.siblings.len(); p.siblings.swap(0, n - 1) } if q.helpers.len() > 1 { let n = q.helpers.len(); q.helpers.swap(0, n - 1) } }
                        5 => { i *= 2; js.push(js[0]); let l = q.leaves[0]; q.leaves.push(l) }
                        _ => { q.leaves.pop(); i /= 2 }
                    }
                }
                let many_ok = q.verify_overlapping(&js, root);
                assert_eq!(q.verify(&js, root), many_ok && rattle_ssz::get_helper_indices(&js).is_ok());
                out["damaged"] = json!({"index": i, "one": [vec![hex(&p.leaf)], all(&p.siblings)], "one_ok": p.verify(i, root),
                    "indices": js, "many": [all(&q.leaves), all(&q.helpers)], "many_ok": many_ok});
            }
            println!("{out}");
        }
    }
}
