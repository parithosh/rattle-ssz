use super::*;

#[test]
fn decoded_fields_and_incremental_roots() {
    let schema = Schema::Container(vec![
        Schema::Uint64, Schema::Container(vec![Schema::Bool, Schema::Uint64]), Schema::ByteList(80),
    ]);
    let original = Value::Sequence(vec![
        Value::Uint64(5), Value::Sequence(vec![Value::Bool(true), Value::Uint64(9)]), Value::Bytes(vec![]),
    ]);
    let bytes = schema.encode(&original).unwrap();
    let mut cached = schema.rooted(schema.decode(&bytes).unwrap()).unwrap();
    assert_eq!(cached.get(0), Some(&Value::Uint64(5)));
    assert_eq!(cached.get_bool(&[1, 0]), Some(true));
    assert_eq!(cached.get_u64(&[1, 1]), Some(9));
    assert_eq!(cached.get_bool(&[1, 1]), None);
    assert_eq!(cached.get_u64(&[0, 0]), None);
    assert_eq!(cached.get(3), None);
    assert_eq!(cached.value().get_path(&[]), Some(&original));
    let before = cached.root();
    assert_eq!(cached.set(3, Value::Uint64(0)), Err(Error::Length));
    assert_eq!(cached.set(0, Value::Bool(false)), Err(Error::Type));
    assert_eq!(cached.set(2, Value::Bytes(vec![1; 81])), Err(Error::Length));
    assert_eq!(cached.value(), &original);
    assert_eq!(cached.root(), before);
    cached.set(2, Value::Bytes(vec![55; 65])).unwrap();
    assert_eq!(cached.root(), schema.hash_tree_root(cached.value()).unwrap());
    cached.set(0, Value::Uint64(u64::MAX)).unwrap();
    assert_eq!(cached.root(), schema.hash_tree_root(cached.value()).unwrap());
    cached.set(1, Value::Sequence(vec![Value::Bool(false), Value::Uint64(17)])).unwrap();
    assert_eq!(cached.get_bool(&[1, 0]), Some(false));
    assert_eq!(cached.get_u64(&[1, 1]), Some(17));
    assert_eq!(cached.root(), schema.hash_tree_root(cached.value()).unwrap());
    assert!(cached.tree().prove(5).unwrap().verify(5, cached.root()));
}

#[test]
fn rooted_composite_slots() {
    for schema in [
        Schema::Vector(Box::new(Schema::ByteVector(2)), 1),
        Schema::List(Box::new(Schema::ByteVector(2)), 1),
        Schema::List(Box::new(Schema::ByteVector(2)), usize::MAX),
    ] {
        let mut cached = schema.rooted(Value::Sequence(vec![Value::Bytes(vec![1, 2])])).unwrap();
        cached.set(0, Value::Bytes(vec![3, 4])).unwrap();
        assert_eq!(cached.get(0), Some(&Value::Bytes(vec![3, 4])));
        assert_eq!(cached.root(), schema.hash_tree_root(cached.value()).unwrap());
    }
    let list = Schema::List(Box::new(Schema::ByteList(8)), 7);
    let mut cached = list.rooted(Value::Sequence(vec![Value::Bytes(vec![]), Value::Bytes(vec![7])])).unwrap();
    cached.set(1, Value::Bytes(vec![9, 8])).unwrap();
    assert_eq!(cached.root(), list.hash_tree_root(cached.value()).unwrap());
    assert!(Schema::Vector(Box::new(Schema::Bool), 1).rooted(Value::Sequence(vec![Value::Bool(true)])).is_err());
}
