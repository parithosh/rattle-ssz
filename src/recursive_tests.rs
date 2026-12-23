use super::*;
use crate::recursive::Recursive;

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}

/// type Tree struct { Value uint64; Children []*Tree `ssz-max:"4"` }
fn tree() -> Recursive {
    Recursive::Container(vec![Recursive::Standard(Schema::Uint64), Recursive::List(Box::new(Recursive::This), 4)])
}

fn node(value: u64, children: Vec<Value>) -> Value {
    Value::Sequence(vec![Value::Uint64(value), Value::Sequence(children)])
}

// Expected bytes and roots are dynamic-ssz's (github.com/pk910/dynamic-ssz at 1f48646) for the Go types named here.
#[test]
fn trees() {
    let value = node(1, vec![node(2, vec![]), node(3, vec![node(4, vec![])])]);
    let bytes = unhex("01000000000000000c000000080000001400000002000000000000000c00000003000000000000000c0000000400000004000000000000000c000000");
    assert_eq!(tree().encode(&value, 3), Ok(bytes.clone()));
    assert_eq!(tree().decode(&bytes, 3), Ok(value));
    let value = tree().decode(&bytes, 3).unwrap();
    assert_eq!(tree().hash_tree_root(&value, 3).unwrap().to_vec(), unhex("d38932f62196baeb40e70af18df16a836fb9e1303eaa377f8899e85e7735ce78"));
    // Three values lie inside one another, so a limit of two refuses it, and a higher one changes nothing.
    assert_eq!(tree().encode(&value, 2), Err(Error::Overflow));
    assert_eq!(tree().decode(&bytes, 2), Err(Error::Overflow));
    assert_eq!(tree().hash_tree_root(&value, 2), Err(Error::Overflow));
    assert_eq!(tree().encode(&value, 1000), Ok(bytes));
}

/// type Growing struct { A uint16 `ssz-index:"0"`; K []*Growing `ssz-type:"progressive-list" ssz-index:"2"`; B []byte `ssz-index:"3" ssz-max:"6"` }
#[test]
fn progressive_types() {
    let children = Recursive::Progressive(Box::new(Recursive::List(Box::new(Recursive::This), usize::MAX)), vec![]);
    let growing = Recursive::Progressive(
        Box::new(Recursive::Container(vec![Recursive::Standard(Schema::Uint16), children, Recursive::Standard(Schema::ByteList(6))])),
        vec![true, false, true, true],
    );
    let make = |a: u16, k: Vec<Value>, b: &[u8]| Value::Sequence(vec![Value::Uint16(a), Value::Sequence(k), Value::Bytes(b.to_vec())]);
    let value = make(5, vec![make(6, vec![], &[9]), make(7, vec![], &[])], &[1, 2]);
    let bytes = unhex("05000a00000027000000080000001300000006000a0000000a0000000907000a0000000a0000000102");
    assert_eq!(growing.encode(&value, 9), Ok(bytes.clone()));
    assert_eq!(growing.hash_tree_root(&value, 9).unwrap().to_vec(), unhex("2b2d0b5b1f4eb8b43b6d4be2a4b03589e7594da0f4e43398705f609e473e8582"));
    assert_eq!(growing.decode(&bytes, 9), Ok(value));
}

#[test]
fn unions_and_shapes_that_do_not_end() {
    // Union[None, Self], held in a list so that the union itself is the type.
    let chain = Recursive::Union(vec![(0, Recursive::Standard(Schema::None)), (1, Recursive::This)]);
    let end = || Value::Selected(0, Box::new(Value::None));
    let three = Value::Selected(1, Box::new(Value::Selected(1, Box::new(end()))));
    assert_eq!(chain.encode(&three, 3), Ok(vec![1, 1, 0]));
    assert_eq!(chain.decode(&[1, 1, 0], 3), Ok(three));
    assert!(chain.decode(&[1, 1, 0], 2).is_err());
    assert!(chain.decode(&[1, 2, 0], 9).is_err());
    // A container that holds itself as a field has no finite value.
    let endless = Recursive::Container(vec![Recursive::Standard(Schema::Uint8), Recursive::This]);
    assert!(endless.decode(&[1, 5, 0, 0, 0, 1, 5, 0, 0, 0], 20).is_err());
    // Wrong shapes: too few and too many fields, a tag that no option has, a child of another kind.
    for bad in [Value::Sequence(vec![Value::Uint64(1)]), Value::Uint64(1), node(1, vec![Value::Uint64(2)]),
        Value::Sequence(vec![Value::Uint64(1), Value::Sequence(vec![]), Value::Bool(true)]), node(1, (0..5).map(|i| node(i, vec![])).collect())] {
        assert!(tree().encode(&bad, 9).is_err());
    }
    assert!(chain.encode(&Value::Selected(7, Box::new(end())), 9).is_err());
}
