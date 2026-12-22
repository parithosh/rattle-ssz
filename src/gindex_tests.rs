use super::{Error, gindex::*};

#[test]
fn gindex_navigation() {
    assert_eq!(gindex_depth(0), Err(Error::Length));
    assert_eq!(gindex_depth(1), Ok(0));
    assert_eq!(gindex_depth(u64::MAX), Ok(63));
    assert_eq!(gindex_parent(1), 0);
    assert_eq!(gindex_sibling(0), 1);
    assert_eq!(gindex_sibling(u64::MAX), u64::MAX - 1);
    assert_eq!(gindex_parent(13), 6);
    assert_eq!(gindex_child(6, false), Ok(12));
    assert_eq!(gindex_child(6, true), Ok(13));
    assert_eq!(gindex_child(u64::MAX / 2, true), Ok(u64::MAX));
    assert_eq!(gindex_child(1 << 63, false), Err(Error::Overflow));
    assert_eq!(gindex_child(u64::MAX, true), Err(Error::Overflow));
}

#[test]
fn gindex_join() {
    assert_eq!(gindex_concat(0, 3), Err(Error::Length));
    assert_eq!(gindex_concat(3, 0), Err(Error::Length));
    assert_eq!(gindex_concat(5, 6), Ok(22));
    assert_eq!(gindex_concat(1, u64::MAX), Ok(u64::MAX));
    assert_eq!(gindex_concat(u64::MAX, 1), Ok(u64::MAX));
    assert_eq!(gindex_concat(2, 1 << 62), Ok(1 << 63));
    assert_eq!(gindex_concat(2, 1 << 63), Err(Error::Overflow));
    assert_eq!(gindex_concat(u64::MAX, 3), Err(Error::Overflow));
}

#[test]
fn gindex_paths() {
    for i in [0, 1] {
        assert_eq!(get_path_indices(i), Err(Error::Length));
        assert_eq!(get_branch_indices(i), Err(Error::Length));
    }
    assert_eq!(get_path_indices(13), Ok(vec![13, 6, 3]));
    assert_eq!(get_branch_indices(13), Ok(vec![12, 7, 2]));
    let path = get_path_indices(u64::MAX).unwrap();
    assert_eq!(path.len(), 63);
    assert_eq!(path[0], u64::MAX);
    assert_eq!(path[62], 3);
    assert_eq!(get_branch_indices(u64::MAX - 1).unwrap()[0], u64::MAX);
}

#[test]
fn gindex_helpers() {
    for bad in [&[][..], &[0], &[1], &[5, 5], &[13, 3], &[3, 12, 13]] {
        assert_eq!(get_helper_indices(bad), Err(Error::Length));
    }
    assert_eq!(get_helper_indices(&[2, 3]), Ok(vec![]));
    assert_eq!(get_helper_indices(&[8, 9, 14]), Ok(vec![15, 6, 5]));
    assert_eq!(get_helper_indices(&[14, 4]), Ok(vec![15, 6, 5]));
    assert_eq!(get_helper_indices(&[4, 14]), Ok(vec![15, 6, 5]));
    assert_eq!(get_helper_indices(&[u64::MAX - 1]), get_branch_indices(u64::MAX - 1));
}

#[test]
fn gindex_helpers_of_many_claims() {
    // Each claim against each node above every other would be about 10^11 comparisons.
    let start = std::time::Instant::now();
    let claims: Vec<u64> = (1 << 17..1 << 18).step_by(2).collect();
    let beside: Vec<u64> = claims.iter().rev().map(|i| i + 1).collect();
    assert_eq!(get_helper_indices(&claims), Ok(beside));
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
}
