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
