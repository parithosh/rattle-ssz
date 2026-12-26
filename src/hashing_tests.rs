use super::*;
use crate::hashing::Sha256;
use crate::hashing_toy::Swapped;


fn swapped_root(node: &Node) -> Root {
    match &node.children {
        Some(kids) => crate::pair(swapped_root(&kids.1), swapped_root(&kids.0)),
        None => {
            let mut z = if node.padding_depth == 0 { node.root } else { [0; 32] };
            for _ in 0..node.padding_depth {
                z = crate::pair(z, z);
            }
            z
        }
    }
}

#[test]
fn hash_with_sha256_is_hash_tree_root() {
    for (schema, minimal) in [(crate::deneb::state(true), true), (crate::deneb::block(false), false)] {
        let value = schema.default_value().unwrap();
        assert_eq!(schema.hash_tree_root_with(&value, &Sha256), schema.hash_tree_root(&value), "{minimal}");
    }
    let list = Schema::List(Box::new(Schema::Uint64), 1 << 40);
    let value = Value::Sequence((0..1000).map(Value::Uint64).collect());
    assert_eq!(list.hash_tree_root_with(&value, &Sha256), list.hash_tree_root(&value));
}

#[test]
fn hash_with_another_hash() {
    let schema = Schema::Container(vec![
        Schema::List(Box::new(Schema::Uint64), 1 << 20),
        Schema::ByteVector(100),
        Schema::BitList(9),
        Schema::Uint8,
    ]);
    let value = Value::Sequence(vec![
        Value::Sequence((0..9).map(Value::Uint64).collect()),
        Value::Bytes((0..100).collect()),
        Value::Bits(vec![true, false, true]),
        Value::Uint8(7),
    ]);
    let tree = schema.tree(&value).unwrap();
    let root = schema.hash_tree_root_with(&value, &Swapped).unwrap();
    assert_eq!(root, swapped_root(&tree));
    assert_ne!(root, schema.hash_tree_root(&value).unwrap());
    assert_eq!(schema.hash_tree_root_with(&Value::Uint8(1), &Swapped), Err(Error::Type));
}

#[test]
fn verify_proofs_with_a_hash() {
    use crate::hashing::verify_proof_with;
    let schema = crate::deneb::block(true);
    let value = schema.default_value().unwrap();
    let tree = schema.tree(&value).unwrap();
    for index in [2u64, 3, 6, 13, 9, 20] {
        let proof = tree.prove(index).unwrap();
        assert!(verify_proof_with(&proof, index, tree.root(), &Sha256));
        assert_eq!(verify_proof_with(&proof, index ^ 1, tree.root(), &Sha256), proof.verify(index ^ 1, tree.root()));
    }
    // Two leaves under the toy hash: the parent of a and b is SHA-256 of b then a.
    let (a, b) = ([1u8; 32], [2u8; 32]);
    let proof = Proof { leaf: a, siblings: vec![b] };
    assert!(verify_proof_with(&proof, 2, crate::pair(b, a), &Swapped));
    assert!(!verify_proof_with(&proof, 2, crate::pair(a, b), &Swapped));
    assert!(!verify_proof_with(&proof, 3, crate::pair(b, a), &Swapped));
}

#[test]
fn proofs_under_any_hash() {
    use crate::hashing::verify_proof_with;
    let schema = Schema::Container(vec![
        Schema::List(Box::new(Schema::Uint64), 1 << 10),
        Schema::ByteVector(100),
        Schema::Uint8,
    ]);
    let value = Value::Sequence(vec![
        Value::Sequence((0..9).map(Value::Uint64).collect()),
        Value::Bytes((0..100).collect()),
        Value::Uint8(7),
    ]);
    let tree = schema.tree(&value).unwrap();
    // 4 = the list, 9 = its length, 16 = its first chunk, 2148 = padding deep in the list, 6 = the uint8.
    let indices = [4u64, 9, 16, 2148, 6, 21];
    for &i in &indices {
        let sha = tree.prove_with(i, &Sha256);
        assert_eq!(sha.as_ref().map(|p| (p.leaf, p.siblings.clone())), tree.prove(i).map(|p| (p.leaf, p.siblings)), "{i}");
        assert_eq!(tree.get_with(i, &Sha256), tree.get(i));
        let p = tree.prove_with(i, &Swapped).unwrap();
        let root = tree.root_with(&Swapped);
        assert!(verify_proof_with(&p, i, root, &Swapped), "{i}");
        assert!(!verify_proof_with(&p, i, tree.root(), &Swapped));
        assert_eq!(tree.get_with(i, &Swapped), Some(p.leaf));
    }
    assert!(tree.prove_with(7 * 64, &Swapped).is_none());
    let many = tree.prove_many_with(&[16, 9, 6], &Sha256).unwrap();
    let sha = tree.prove_many(&[16, 9, 6]).unwrap();
    assert_eq!(many.leaves, sha.leaves);
    assert_eq!(many.helpers, sha.helpers);
    let swapped = tree.prove_many_with(&[16, 9, 6], &Swapped).unwrap();
    assert_eq!(swapped.helpers.len(), sha.helpers.len());
    assert_ne!(swapped.helpers, sha.helpers);
}

#[test]
fn multiproofs_under_any_hash() {
    let schema = Schema::Container(vec![
        Schema::List(Box::new(Schema::Uint64), 1 << 10),
        Schema::ByteVector(100),
        Schema::Uint8,
    ]);
    let value = Value::Sequence(vec![
        Value::Sequence((0..9).map(Value::Uint64).collect()),
        Value::Bytes((0..100).collect()),
        Value::Uint8(7),
    ]);
    let tree = schema.tree(&value).unwrap();
    for indices in [vec![16u64, 9, 6], vec![21], vec![2148, 20, 7]] {
        let sha = tree.prove_many(&indices).unwrap();
        assert!(sha.verify_with(&indices, tree.root(), &Sha256));
        assert_eq!(sha.verify_with(&indices, tree.root(), &Sha256), sha.verify(&indices, tree.root()));
        let swapped = tree.prove_many_with(&indices, &Swapped).unwrap();
        let root = tree.root_with(&Swapped);
        assert!(swapped.verify_with(&indices, root, &Swapped), "{indices:?}");
        assert!(!swapped.verify_with(&indices, tree.root(), &Swapped));
        assert!(!swapped.verify_with(&indices, root, &Sha256));
        let mut bad = swapped;
        bad.leaves[0][0] ^= 1;
        assert!(!bad.verify_with(&indices, root, &Swapped));
    }
}

#[test]
fn many_indices_hash_each_subtree_once() {
    // Hashing the whole tree again for each index would be 2^25 pairs.
    let schema = Schema::Vector(Box::new(Schema::ByteVector(32)), 4096);
    let value = Value::Sequence((0..4096u32).map(|i| Value::Bytes([i.to_le_bytes(); 8].concat())).collect());
    let tree = schema.tree(&value).unwrap();
    let start = std::time::Instant::now();
    let indices: Vec<u64> = (4096..8192).step_by(2).collect();
    let proof = tree.prove_many_with(&indices, &Swapped).unwrap();
    assert!(proof.verify_with(&indices, tree.root_with(&Swapped), &Swapped));
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
}

#[test]
fn zero_subtrees_hash_once_for_a_root() {
    // Each item pads to depth 55. Hashing up from depth 0 for each padding would be 4 * 10^6 pairs.
    let schema = Schema::List(Box::new(Schema::ByteList(1 << 60)), 1 << 20);
    let value = Value::Sequence((0..3_000u32).map(|i| Value::Bytes(i.to_le_bytes().to_vec())).collect());
    let tree = schema.tree(&value).unwrap();
    let start = std::time::Instant::now();
    assert_eq!(tree.root_with(&Sha256), tree.root());
    // The roots of 2,000 absent items, each depth 0 there.
    let indices: Vec<u64> = (0..2000).map(|i| (1 << 21) + 3_000 + i).collect();
    let proof = tree.prove_many_with(&indices, &Sha256).unwrap();
    assert!(proof.verify_with(&indices, tree.root(), &Sha256));
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
}
