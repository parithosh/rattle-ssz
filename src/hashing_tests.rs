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
