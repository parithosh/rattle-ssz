use super::*;
use crate::compressed::Helper;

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
