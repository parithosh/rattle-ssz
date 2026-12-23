use super::*;
use crate::hashing::{PairHash, Sha256};

// A container of four numbers: its fields sit at 4 to 7.
fn tree() -> Node {
    let schema = Schema::Container((0..4).map(|_| Schema::Uint64).collect());
    schema.tree(&Value::Sequence((1..5).map(Value::Uint64).collect())).unwrap()
}

#[test]
fn claims_that_overlap() {
    let tree = tree();
    // A request, and the indices of its helpers: beside the paths, on none of them, in descending order.
    let cases: [(&[u64], &[u64]); 8] = [
        (&[1], &[]),
        (&[4, 4], &[5, 3]),
        (&[2, 5], &[4, 3]),
        (&[5, 2, 1, 5], &[4, 3]),
        (&[1, 2, 3], &[]),
        (&[3, 4], &[5]),
        (&[7, 1], &[6, 2]),
        (&[4, 5, 6, 7, 2, 3, 1], &[]),
    ];
    for (indices, helpers) in cases {
        let proof = tree.prove_overlapping(indices).unwrap();
        let at = |is: &[u64]| is.iter().map(|&i| tree.get(i).unwrap()).collect::<Vec<_>>();
        assert_eq!((&proof.leaves, &proof.helpers), (&at(indices), &at(helpers)), "{indices:?}");
        assert!(proof.verify_overlapping(indices, tree.root()));
        // Every hash of the proof counts: a changed one is refused, wherever it stands.
        for k in 0..indices.len() + helpers.len() {
            let mut bad = MultiProof { leaves: proof.leaves.clone(), helpers: proof.helpers.clone() };
            if k < indices.len() { bad.leaves[k][31] ^= 1 } else { bad.helpers[k - indices.len()][0] ^= 1 }
            assert!(!bad.verify_overlapping(indices, tree.root()), "{indices:?} {k}");
        }
    }
    assert!(tree.prove_overlapping(&[]).is_none());
    assert!(tree.prove_overlapping(&[4, 0]).is_none());
    assert!(tree.prove_overlapping(&[4, 8]).is_none());
}

#[test]
fn a_claim_above_another_is_compared() {
    // With 4 and 5 given, node 2 is their hash. `calculate_multi_merkle_root` keeps a claimed node 2 and never looks
    // at 4 and 5, so there any two hashes pass beside a true node 2.
    let tree = tree();
    let get = |i| tree.get(i).unwrap();
    let proof = |four, five| MultiProof { leaves: vec![get(2), four, five], helpers: vec![get(3)] };
    assert!(proof(get(4), get(5)).verify_overlapping(&[2, 4, 5], tree.root()));
    assert!(!proof([9; 32], [9; 32]).verify_overlapping(&[2, 4, 5], tree.root()));
    let false_two = Sha256.pair([9; 32], [9; 32]);
    let lie = MultiProof { leaves: vec![false_two, [9; 32], [9; 32]], helpers: vec![get(3)] };
    assert!(!lie.verify_overlapping(&[2, 4, 5], tree.root()));
}

#[test]
fn agrees_with_the_strict_functions() {
    let tree = tree();
    for (a, b) in (2..8).flat_map(|a| (2..8).map(move |b| (a, b))) {
        let indices = [a, b];
        let loose = tree.prove_overlapping(&indices).unwrap();
        let apart = a != b && a / 2 != b && b / 2 != a;
        match tree.prove_many(&indices) {
            Some(strict) => {
                assert!(apart);
                assert_eq!((strict.leaves, strict.helpers), (loose.leaves.clone(), loose.helpers.clone()));
                assert!(loose.verify(&indices, tree.root()));
            }
            None => assert!(!apart && !loose.verify(&indices, tree.root())),
        }
    }
}
