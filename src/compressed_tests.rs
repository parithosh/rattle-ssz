use super::*;
use crate::compressed::{CompressedMultiProof, Helper};

#[test]
fn compressed_multiproof_round_trip() {
    let schema = crate::deneb::state(true);
    let mut value = schema.default_value().unwrap();
    let Value::Sequence(fields) = &mut value else { panic!() };
    fields[2] = Value::Uint64(77);
    let tree = schema.tree(&value).unwrap();
    let root = tree.root();
    // The slot, a block root and the latest execution payload header: mostly zero siblings.
    let indices = [34u64, 37, 56];
    let proof = tree.prove_many(&indices).unwrap();
    assert!(proof.verify(&indices, root));
    let compressed = proof.compress();
    let zeros = compressed.helpers.iter().filter(|h| matches!(h, Helper::Zero(_))).count();
    assert!(zeros > 0, "a default state has zero siblings");
    let back = compressed.decompress();
    assert_eq!(back.leaves, proof.leaves);
    assert_eq!(back.helpers, proof.helpers);
    assert!(compressed.verify(&indices, root));
    let mut wrong = compressed;
    if let Some(Helper::Zero(d)) = wrong.helpers.iter_mut().find(|h| matches!(h, Helper::Zero(_))) {
        *d += 1;
    }
    assert!(!wrong.verify(&indices, root));
}

#[test]
fn tree_get_by_index() {
    let schema = Schema::Container(vec![Schema::Uint64, Schema::List(Box::new(Schema::Uint64), 64)]);
    let value = Value::Sequence(vec![Value::Uint64(5), Value::Sequence(vec![Value::Uint64(9)])]);
    let tree = schema.tree(&value).unwrap();
    assert_eq!(tree.get(1), Some(tree.root()));
    let mut five = [0u8; 32];
    five[0] = 5;
    assert_eq!(tree.get(2), Some(five));
    assert_eq!(tree.get(3), schema.hash_tree_root(&value).ok().and_then(|_| tree.prove(3).map(|p| p.leaf)));
    // The list's length mix-in, then padding inside its data subtree, then below a leaf.
    let mut one = [0u8; 32];
    one[0] = 1;
    assert_eq!(tree.get(7), Some(one));
    assert_eq!(tree.get(6 * 16 + 15), Some([0u8; 32]));
    assert_eq!(tree.get(4), None);
    assert_eq!(tree.get(0), None);
}

#[test]
fn deep_zero_helpers_hash_each_depth_once() {
    let mut roots = vec![[0u8; 32]];
    for d in 0..255 {
        roots.push(crate::pair(roots[d], roots[d]));
    }
    // Deep and shallow in no order. Hashing up from depth 64 for each would be 10^7 pairs.
    let depths: Vec<u8> = (0..100_000u32).map(|i| if i % 3 == 0 { 255 } else { (i * 151 % 256) as u8 }).collect();
    let proof = CompressedMultiProof { leaves: vec![[0; 32]], helpers: depths.iter().map(|d| Helper::Zero(*d)).collect() };
    let start = std::time::Instant::now();
    let helpers = proof.decompress().helpers;
    assert!(start.elapsed().as_millis() < 500, "{:?}", start.elapsed());
    assert!(helpers.len() == depths.len() && helpers.iter().zip(&depths).all(|(h, d)| *h == roots[*d as usize]));
    assert!(!proof.verify(&[2], [0; 32]));
}
