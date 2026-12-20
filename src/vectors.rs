use super::*;
#[test] fn vector_0() {
    let s = Schema::BitList(16);
    let input: &[u8] = &[];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_1() {
    let s = Schema::BitList(16);
    let input: &[u8] = &[0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_2() {
    let s = Schema::BitList(16);
    let input: &[u8] = &[255, 255, 2];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_3() {
    let s = Schema::BitList(16);
    let input: &[u8] = &[13, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_4() {
    let s = Schema::BitList(16);
    let input: &[u8] = &[13, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_5() {
    let s = Schema::BitList(8);
    let input: &[u8] = &[0, 16];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_6() {
    let s = Schema::BitList(1);
    let input: &[u8] = &[7];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_7() {
    let s = Schema::BitList(0);
    let input: &[u8] = &[2];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_8() {
    let s = Schema::BitList(16);
    let input: &[u8] = &[255, 255, 1];
    let expected = Value::Bits(vec![true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [220, 130, 18, 226, 64, 71, 32, 201, 133, 84, 223, 221, 200, 23, 51, 248, 140, 187, 227, 7, 161, 212, 202, 94, 174, 75, 136, 229, 94, 56, 35, 146]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [220, 130, 18, 226, 64, 71, 32, 201, 133, 84, 223, 221, 200, 23, 51, 248, 140, 187, 227, 7, 161, 212, 202, 94, 174, 75, 136, 229, 94, 56, 35, 146]);
}
#[test] fn vector_9() {
    let s = Schema::BitList(16);
    let input: &[u8] = &[1];
    let expected = Value::Bits(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_10() {
    let s = Schema::BitList(16);
    let input: &[u8] = &[2];
    let expected = Value::Bits(vec![false]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [203, 89, 40, 68, 18, 29, 146, 111, 28, 163, 173, 78, 29, 111, 185, 216, 226, 96, 237, 110, 50, 22, 54, 31, 119, 50, 233, 117, 160, 232, 187, 246]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [203, 89, 40, 68, 18, 29, 146, 111, 28, 163, 173, 78, 29, 111, 185, 216, 226, 96, 237, 110, 50, 22, 54, 31, 119, 50, 233, 117, 160, 232, 187, 246]);
}
#[test] fn vector_11() {
    let s = Schema::BitList(16);
    let input: &[u8] = &[3];
    let expected = Value::Bits(vec![true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [86, 216, 166, 111, 186, 224, 48, 14, 251, 167, 236, 44, 83, 25, 115, 170, 174, 34, 231, 162, 237, 109, 237, 8, 27, 91, 50, 208, 122, 50, 120, 10]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [86, 216, 166, 111, 186, 224, 48, 14, 251, 167, 236, 44, 83, 25, 115, 170, 174, 34, 231, 162, 237, 109, 237, 8, 27, 91, 50, 208, 122, 50, 120, 10]);
}
#[test] fn vector_12() {
    let s = Schema::BitList(16);
    let input: &[u8] = &[45];
    let expected = Value::Bits(vec![true,false,true,true,false]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [136, 241, 178, 137, 189, 208, 178, 200, 204, 158, 228, 94, 187, 38, 209, 51, 0, 36, 165, 149, 234, 208, 167, 85, 234, 248, 205, 22, 77, 144, 171, 129]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [136, 241, 178, 137, 189, 208, 178, 200, 204, 158, 228, 94, 187, 38, 209, 51, 0, 36, 165, 149, 234, 208, 167, 85, 234, 248, 205, 22, 77, 144, 171, 129]);
}
#[test] fn vector_13() {
    let s = Schema::BitList(256);
    let input: &[u8] = &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 1];
    let expected = Value::Bits(vec![true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [188, 22, 250, 231, 155, 88, 162, 227, 218, 192, 66, 157, 37, 183, 156, 173, 163, 153, 16, 98, 118, 224, 140, 93, 60, 252, 55, 38, 219, 2, 184, 186]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [188, 22, 250, 231, 155, 88, 162, 227, 218, 192, 66, 157, 37, 183, 156, 173, 163, 153, 16, 98, 118, 224, 140, 93, 60, 252, 55, 38, 219, 2, 184, 186]);
}
#[test] fn vector_14() {
    let s = Schema::BitList(512);
    let input: &[u8] = &[73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 1];
    let expected = Value::Bits(vec![true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [159, 83, 2, 1, 96, 191, 56, 111, 20, 174, 100, 207, 220, 104, 182, 64, 147, 39, 40, 123, 124, 24, 37, 141, 91, 223, 251, 88, 167, 62, 197, 150]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [159, 83, 2, 1, 96, 191, 56, 111, 20, 174, 100, 207, 220, 104, 182, 64, 147, 39, 40, 123, 124, 24, 37, 141, 91, 223, 251, 88, 167, 62, 197, 150]);
}
#[test] fn vector_15() {
    let s = Schema::BitList(512);
    let input: &[u8] = &[73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 201];
    let expected = Value::Bits(vec![true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [62, 77, 171, 169, 97, 174, 34, 210, 134, 239, 153, 30, 66, 58, 100, 140, 205, 141, 4, 38, 16, 21, 231, 208, 98, 102, 52, 53, 80, 87, 15, 89]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [62, 77, 171, 169, 97, 174, 34, 210, 134, 239, 153, 30, 66, 58, 100, 140, 205, 141, 4, 38, 16, 21, 231, 208, 98, 102, 52, 53, 80, 87, 15, 89]);
}
#[test] fn vector_16() {
    let s = Schema::BitList(640);
    let input: &[u8] = &[73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 1];
    let expected = Value::Bits(vec![true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [67, 107, 245, 3, 54, 184, 87, 28, 73, 153, 67, 27, 24, 85, 173, 158, 12, 204, 182, 139, 138, 166, 34, 42, 13, 24, 191, 80, 176, 212, 18, 106]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [67, 107, 245, 3, 54, 184, 87, 28, 73, 153, 67, 27, 24, 85, 173, 158, 12, 204, 182, 139, 138, 166, 34, 42, 13, 24, 191, 80, 176, 212, 18, 106]);
}
#[test] fn vector_17() {
    let s = Schema::BitList(640);
    let input: &[u8] = &[73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 2];
    let expected = Value::Bits(vec![true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [2, 146, 197, 148, 37, 16, 173, 190, 182, 186, 207, 224, 135, 4, 8, 12, 211, 117, 101, 146, 183, 93, 5, 250, 173, 98, 96, 62, 249, 157, 249, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [2, 146, 197, 148, 37, 16, 173, 190, 182, 186, 207, 224, 135, 4, 8, 12, 211, 117, 101, 146, 183, 93, 5, 250, 173, 98, 96, 62, 249, 157, 249, 75]);
}
#[test] fn vector_18() {
    let s = Schema::BitList(2048);
    let input: &[u8] = &[45, 3];
    let expected = Value::Bits(vec![true,false,true,true,false,true,false,false,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [168, 118, 94, 214, 79, 71, 248, 9, 102, 176, 248, 243, 105, 242, 184, 186, 159, 5, 73, 104, 174, 134, 118, 57, 34, 128, 177, 72, 172, 80, 52, 9]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [168, 118, 94, 214, 79, 71, 248, 9, 102, 176, 248, 243, 105, 242, 184, 186, 159, 5, 73, 104, 174, 134, 118, 57, 34, 128, 177, 72, 172, 80, 52, 9]);
}
#[test] fn vector_19() {
    let s = Schema::BitList(2048);
    let input: &[u8] = &[1];
    let expected = Value::Bits(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [232, 229, 39, 232, 79, 102, 97, 99, 169, 14, 249, 0, 224, 19, 245, 107, 10, 77, 2, 1, 72, 178, 34, 64, 87, 183, 25, 243, 81, 176, 3, 166]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [232, 229, 39, 232, 79, 102, 97, 99, 169, 14, 249, 0, 224, 19, 245, 107, 10, 77, 2, 1, 72, 178, 34, 64, 87, 183, 25, 243, 81, 176, 3, 166]);
}
#[test] fn vector_20() {
    let s = Schema::BitList(16);
    let input: &[u8] = &[1];
    let expected = Value::Bits(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_21() {
    let s = Schema::BitList(8);
    let input: &[u8] = &[141, 1];
    let expected = Value::Bits(vec![true,false,true,true,false,false,false,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [235, 211, 209, 154, 89, 32, 72, 195, 198, 20, 46, 144, 184, 194, 145, 250, 141, 48, 10, 227, 95, 14, 175, 47, 36, 29, 71, 47, 251, 67, 9, 246]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [235, 211, 209, 154, 89, 32, 72, 195, 198, 20, 46, 144, 184, 194, 145, 250, 141, 48, 10, 227, 95, 14, 175, 47, 36, 29, 71, 47, 251, 67, 9, 246]);
}
#[test] fn vector_22() {
    let s = Schema::BitList(1);
    let input: &[u8] = &[3];
    let expected = Value::Bits(vec![true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [86, 216, 166, 111, 186, 224, 48, 14, 251, 167, 236, 44, 83, 25, 115, 170, 174, 34, 231, 162, 237, 109, 237, 8, 27, 91, 50, 208, 122, 50, 120, 10]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [86, 216, 166, 111, 186, 224, 48, 14, 251, 167, 236, 44, 83, 25, 115, 170, 174, 34, 231, 162, 237, 109, 237, 8, 27, 91, 50, 208, 122, 50, 120, 10]);
}
#[test] fn vector_23() {
    let s = Schema::BitList(1);
    let input: &[u8] = &[1];
    let expected = Value::Bits(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_24() {
    let s = Schema::BitList(0);
    let input: &[u8] = &[1];
    let expected = Value::Bits(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_25() {
    let s = Schema::BitVector(12);
    let input: &[u8] = &[255];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_26() {
    let s = Schema::BitVector(12);
    let input: &[u8] = &[255, 16];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_27() {
    let s = Schema::BitVector(4);
    let input: &[u8] = &[16];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_28() {
    let s = Schema::BitVector(8);
    let input: &[u8] = &[];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_29() {
    let s = Schema::BitVector(8);
    let input: &[u8] = &[0, 1];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_30() {
    let s = Schema::BitVector(12);
    let input: &[u8] = &[0, 240];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_31() {
    let s = Schema::BitVector(4);
    let input: &[u8] = &[240];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_32() {
    let s = Schema::BitVector(4);
    let input: &[u8] = &[128];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_33() {
    let s = Schema::BitVector(7);
    let input: &[u8] = &[128];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_34() {
    let s = Schema::BitVector(9);
    let input: &[u8] = &[0, 254];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_35() {
    let s = Schema::BitVector(9);
    let input: &[u8] = &[255, 128];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_36() {
    let s = Schema::BitVector(1);
    let input: &[u8] = &[1];
    let expected = Value::Bits(vec![true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_37() {
    let s = Schema::BitVector(255);
    let input: &[u8] = &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 127];
    let expected = Value::Bits(vec![true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 127]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 127]);
}
#[test] fn vector_38() {
    let s = Schema::BitVector(256);
    let input: &[u8] = &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255];
    let expected = Value::Bits(vec![true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]);
}
#[test] fn vector_39() {
    let s = Schema::BitVector(257);
    let input: &[u8] = &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 1];
    let expected = Value::Bits(vec![true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [233, 186, 218, 40, 185, 96, 190, 179, 35, 231, 153, 36, 0, 180, 88, 117, 131, 11, 252, 229, 166, 79, 35, 12, 105, 108, 221, 223, 175, 165, 81, 184]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [233, 186, 218, 40, 185, 96, 190, 179, 35, 231, 153, 36, 0, 180, 88, 117, 131, 11, 252, 229, 166, 79, 35, 12, 105, 108, 221, 223, 175, 165, 81, 184]);
}
#[test] fn vector_40() {
    let s = Schema::BitVector(64);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Bits(vec![false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_41() {
    let s = Schema::BitVector(64);
    let input: &[u8] = &[255, 255, 255, 255, 255, 255, 255, 255];
    let expected = Value::Bits(vec![true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_42() {
    let s = Schema::BitVector(64);
    let input: &[u8] = &[85, 85, 85, 85, 85, 85, 85, 85];
    let expected = Value::Bits(vec![true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false,true,false]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [85, 85, 85, 85, 85, 85, 85, 85, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [85, 85, 85, 85, 85, 85, 85, 85, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_43() {
    let s = Schema::BitVector(7);
    let input: &[u8] = &[127];
    let expected = Value::Bits(vec![true,true,true,true,true,true,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [127, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [127, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_44() {
    let s = Schema::BitVector(8);
    let input: &[u8] = &[0];
    let expected = Value::Bits(vec![false,false,false,false,false,false,false,false]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_45() {
    let s = Schema::BitVector(8);
    let input: &[u8] = &[255];
    let expected = Value::Bits(vec![true,true,true,true,true,true,true,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_46() {
    let s = Schema::BitVector(8);
    let input: &[u8] = &[85];
    let expected = Value::Bits(vec![true,false,true,false,true,false,true,false]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [85, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [85, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_47() {
    let s = Schema::BitVector(9);
    let input: &[u8] = &[255, 1];
    let expected = Value::Bits(vec![true,true,true,true,true,true,true,true,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [255, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [255, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_48() {
    let s = Schema::BitVector(513);
    let input: &[u8] = &[73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 0];
    let expected = Value::Bits(vec![true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [118, 89, 175, 191, 156, 222, 136, 215, 234, 103, 133, 23, 19, 172, 180, 209, 221, 177, 204, 96, 125, 212, 143, 178, 152, 148, 189, 187, 89, 88, 95, 72]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [118, 89, 175, 191, 156, 222, 136, 215, 234, 103, 133, 23, 19, 172, 180, 209, 221, 177, 204, 96, 125, 212, 143, 178, 152, 148, 189, 187, 89, 88, 95, 72]);
}
#[test] fn vector_49() {
    let s = Schema::BitVector(40);
    let input: &[u8] = &[73, 146, 36, 73, 146];
    let expected = Value::Bits(vec![true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [73, 146, 36, 73, 146, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [73, 146, 36, 73, 146, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_50() {
    let s = Schema::BitVector(12);
    let input: &[u8] = &[0, 0];
    let expected = Value::Bits(vec![false,false,false,false,false,false,false,false,false,false,false,false]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_51() {
    let s = Schema::BitVector(8);
    let input: &[u8] = &[141];
    let expected = Value::Bits(vec![true,false,true,true,false,false,false,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [141, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [141, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_52() {
    let s = Schema::Bool;
    let input: &[u8] = &[255];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_53() {
    let s = Schema::Bool;
    let input: &[u8] = &[2];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_54() {
    let s = Schema::Bool;
    let input: &[u8] = &[];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_55() {
    let s = Schema::Bool;
    let input: &[u8] = &[128];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_56() {
    let s = Schema::Bool;
    let input: &[u8] = &[0, 1];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_57() {
    let s = Schema::Bool;
    let input: &[u8] = &[0];
    let expected = Value::Bool(false);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_58() {
    let s = Schema::Bool;
    let input: &[u8] = &[1];
    let expected = Value::Bool(true);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_59() {
    let s = Schema::Bool;
    let input: &[u8] = &[0];
    let expected = Value::Bool(false);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_60() {
    let s = Schema::Uint8;
    let input: &[u8] = &[255];
    let expected = Value::Uint8(255);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_61() {
    let s = Schema::ByteList(33);
    let input: &[u8] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_62() {
    let s = Schema::ByteList(4);
    let input: &[u8] = &[1, 2, 3, 4, 5];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_63() {
    let s = Schema::ByteList(8);
    let input: &[u8] = &[222, 173, 190, 239];
    let expected = Value::Bytes(vec![222, 173, 190, 239]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [22, 77, 133, 185, 104, 215, 206, 213, 28, 232, 107, 14, 193, 239, 250, 39, 186, 126, 187, 91, 1, 8, 177, 188, 181, 57, 151, 183, 104, 206, 207, 3]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [22, 77, 133, 185, 104, 215, 206, 213, 28, 232, 107, 14, 193, 239, 250, 39, 186, 126, 187, 91, 1, 8, 177, 188, 181, 57, 151, 183, 104, 206, 207, 3]);
}
#[test] fn vector_64() {
    let s = Schema::ByteList(524288);
    let input: &[u8] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255];
    let expected = Value::Bytes(vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [251, 211, 218, 80, 205, 92, 96, 0, 194, 111, 128, 93, 37, 23, 115, 151, 127, 20, 29, 19, 13, 36, 119, 10, 163, 17, 51, 78, 227, 221, 78, 46]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [251, 211, 218, 80, 205, 92, 96, 0, 194, 111, 128, 93, 37, 23, 115, 151, 127, 20, 29, 19, 13, 36, 119, 10, 163, 17, 51, 78, 227, 221, 78, 46]);
}
#[test] fn vector_65() {
    let s = Schema::ByteList(524288);
    let input: &[u8] = &[];
    let expected = Value::Bytes(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [224, 90, 192, 44, 10, 143, 136, 153, 9, 253, 181, 255, 68, 168, 38, 126, 8, 139, 14, 126, 182, 193, 27, 190, 160, 150, 2, 56, 132, 218, 39, 184]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [224, 90, 192, 44, 10, 143, 136, 153, 9, 253, 181, 255, 68, 168, 38, 126, 8, 139, 14, 126, 182, 193, 27, 190, 160, 150, 2, 56, 132, 218, 39, 184]);
}
#[test] fn vector_66() {
    let s = Schema::ByteList(524288);
    let input: &[u8] = &[1, 2, 3, 4];
    let expected = Value::Bytes(vec![1, 2, 3, 4]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [124, 176, 250, 235, 4, 1, 220, 255, 29, 186, 138, 61, 46, 136, 54, 175, 14, 65, 172, 34, 33, 60, 153, 2, 165, 47, 7, 180, 136, 51, 199, 146]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [124, 176, 250, 235, 4, 1, 220, 255, 29, 186, 138, 61, 46, 136, 54, 175, 14, 65, 172, 34, 33, 60, 153, 2, 165, 47, 7, 180, 136, 51, 199, 146]);
}
#[test] fn vector_67() {
    let s = Schema::ByteList(96);
    let input: &[u8] = &[160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255];
    let expected = Value::Bytes(vec![160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [181, 4, 93, 242, 147, 254, 192, 31, 230, 136, 169, 54, 192, 171, 72, 218, 27, 68, 122, 71, 91, 111, 153, 48, 5, 219, 159, 94, 60, 66, 132, 214]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [181, 4, 93, 242, 147, 254, 192, 31, 230, 136, 169, 54, 192, 171, 72, 218, 27, 68, 122, 71, 91, 111, 153, 48, 5, 219, 159, 94, 60, 66, 132, 214]);
}
#[test] fn vector_68() {
    let s = Schema::ByteList(96);
    let input: &[u8] = &[160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192];
    let expected = Value::Bytes(vec![160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [104, 173, 18, 154, 93, 99, 252, 203, 228, 53, 205, 236, 25, 135, 96, 86, 172, 81, 127, 106, 130, 190, 135, 40, 55, 30, 28, 144, 21, 74, 0, 65]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [104, 173, 18, 154, 93, 99, 252, 203, 228, 53, 205, 236, 25, 135, 96, 86, 172, 81, 127, 106, 130, 190, 135, 40, 55, 30, 28, 144, 21, 74, 0, 65]);
}
#[test] fn vector_69() {
    let s = Schema::ByteList(96);
    let input: &[u8] = &[160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254];
    let expected = Value::Bytes(vec![160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [137, 47, 167, 104, 214, 66, 216, 252, 228, 187, 239, 69, 131, 155, 184, 83, 46, 135, 159, 129, 43, 80, 36, 54, 221, 135, 110, 141, 123, 220, 207, 223]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [137, 47, 167, 104, 214, 66, 216, 252, 228, 187, 239, 69, 131, 155, 184, 83, 46, 135, 159, 129, 43, 80, 36, 54, 221, 135, 110, 141, 123, 220, 207, 223]);
}
#[test] fn vector_70() {
    let s = Schema::ByteList(96);
    let input: &[u8] = &[160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191];
    let expected = Value::Bytes(vec![160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [244, 138, 178, 143, 194, 244, 60, 26, 208, 55, 233, 173, 23, 9, 111, 17, 199, 38, 217, 114, 77, 202, 72, 134, 182, 17, 161, 230, 211, 79, 20, 93]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [244, 138, 178, 143, 194, 244, 60, 26, 208, 55, 233, 173, 23, 9, 111, 17, 199, 38, 217, 114, 77, 202, 72, 134, 182, 17, 161, 230, 211, 79, 20, 93]);
}
#[test] fn vector_71() {
    let s = Schema::ByteList(80);
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80];
    let expected = Value::Bytes(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [179, 115, 102, 64, 63, 56, 17, 94, 182, 198, 86, 195, 5, 176, 140, 244, 137, 208, 97, 112, 10, 200, 249, 171, 95, 228, 0, 194, 106, 46, 2, 103]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [179, 115, 102, 64, 63, 56, 17, 94, 182, 198, 86, 195, 5, 176, 140, 244, 137, 208, 97, 112, 10, 200, 249, 171, 95, 228, 0, 194, 106, 46, 2, 103]);
}
#[test] fn vector_72() {
    let s = Schema::ByteList(32);
    let input: &[u8] = &[];
    let expected = Value::Bytes(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_73() {
    let s = Schema::ByteList(0);
    let input: &[u8] = &[];
    let expected = Value::Bytes(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_74() {
    let s = Schema::ByteVector(4);
    let input: &[u8] = &[222, 173, 190, 239, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_75() {
    let s = Schema::ByteVector(4);
    let input: &[u8] = &[222, 173, 190];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_76() {
    let s = Schema::ByteVector(4);
    let input: &[u8] = &[];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_77() {
    let s = Schema::ByteVector(32);
    let input: &[u8] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31];
    let expected = Value::Bytes(vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31]);
}
#[test] fn vector_78() {
    let s = Schema::ByteVector(32);
    let input: &[u8] = &[171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171];
    let expected = Value::Bytes(vec![171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171]);
}
#[test] fn vector_79() {
    let s = Schema::ByteVector(32);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Bytes(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_80() {
    let s = Schema::ByteVector(4);
    let input: &[u8] = &[222, 173, 190, 239];
    let expected = Value::Bytes(vec![222, 173, 190, 239]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [222, 173, 190, 239, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [222, 173, 190, 239, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_81() {
    let s = Schema::ByteVector(4);
    let input: &[u8] = &[0, 0, 0, 0];
    let expected = Value::Bytes(vec![0, 0, 0, 0]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_82() {
    let s = Schema::ByteVector(52);
    let input: &[u8] = &[205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205];
    let expected = Value::Bytes(vec![205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205, 205]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [197, 89, 49, 73, 149, 119, 244, 112, 247, 67, 226, 60, 122, 2, 251, 182, 66, 42, 136, 161, 41, 84, 135, 13, 149, 9, 227, 231, 2, 99, 222, 150]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [197, 89, 49, 73, 149, 119, 244, 112, 247, 67, 226, 60, 122, 2, 251, 182, 66, 42, 136, 161, 41, 84, 135, 13, 149, 9, 227, 231, 2, 99, 222, 150]);
}
#[test] fn vector_83() {
    let s = Schema::ByteVector(52);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Bytes(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_84() {
    let s = Schema::ByteVector(64);
    let input: &[u8] = &[239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239];
    let expected = Value::Bytes(vec![239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [188, 198, 130, 191, 33, 169, 161, 42, 67, 87, 163, 84, 83, 217, 216, 115, 145, 243, 65, 140, 163, 194, 214, 159, 104, 86, 124, 147, 211, 225, 209, 66]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [188, 198, 130, 191, 33, 169, 161, 42, 67, 87, 163, 84, 83, 217, 216, 115, 145, 243, 65, 140, 163, 194, 214, 159, 104, 86, 124, 147, 211, 225, 209, 66]);
}
#[test] fn vector_85() {
    let s = Schema::ByteVector(64);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Bytes(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_86() {
    let s = Schema::ByteVector(1);
    let input: &[u8] = &[160];
    let expected = Value::Bytes(vec![160]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [160, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [160, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_87() {
    let s = Schema::ByteVector(31);
    let input: &[u8] = &[160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190];
    let expected = Value::Bytes(vec![160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 0]);
}
#[test] fn vector_88() {
    let s = Schema::ByteVector(33);
    let input: &[u8] = &[160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192];
    let expected = Value::Bytes(vec![160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [134, 47, 65, 141, 51, 111, 64, 10, 50, 220, 190, 201, 52, 7, 127, 111, 190, 253, 77, 223, 252, 79, 34, 12, 173, 170, 160, 138, 71, 159, 47, 84]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [134, 47, 65, 141, 51, 111, 64, 10, 50, 220, 190, 201, 52, 7, 127, 111, 190, 253, 77, 223, 252, 79, 34, 12, 173, 170, 160, 138, 71, 159, 47, 84]);
}
#[test] fn vector_89() {
    let s = Schema::ByteVector(96);
    let input: &[u8] = &[160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255];
    let expected = Value::Bytes(vec![160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [21, 67, 211, 95, 54, 110, 26, 137, 32, 111, 127, 98, 244, 137, 101, 108, 109, 186, 89, 216, 221, 68, 41, 81, 171, 156, 238, 14, 153, 156, 235, 228]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [21, 67, 211, 95, 54, 110, 26, 137, 32, 111, 127, 98, 244, 137, 101, 108, 109, 186, 89, 216, 221, 68, 41, 81, 171, 156, 238, 14, 153, 156, 235, 228]);
}
#[test] fn vector_90() {
    let s = Schema::ByteVector(32);
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32];
    let expected = Value::Bytes(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
}
#[test] fn vector_91() {
    let s = Schema::ByteVector(32);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Bytes(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_92() {
    let s = Schema::ByteVector(4);
    let input: &[u8] = &[0, 127, 128, 255];
    let expected = Value::Bytes(vec![0, 127, 128, 255]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 127, 128, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 127, 128, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_93() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true])),(127, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true]))]);
    let input: &[u8] = &[];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_94() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Uint32),(2, Schema::Uint32)]);
    let input: &[u8] = &[2, 1, 2, 3, 4, 5];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_95() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Uint32),(2, Schema::Uint32)]);
    let input: &[u8] = &[1, 1, 2, 3];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_96() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Bool),(2, Schema::Bool)]);
    let input: &[u8] = &[1, 2];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_97() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::ByteList(4)),(2, Schema::ByteList(4))]);
    let input: &[u8] = &[2, 170, 187, 204, 221, 238];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_98() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::BitVector(4)),(2, Schema::BitVector(4))]);
    let input: &[u8] = &[2, 16];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_99() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::BitList(8)),(2, Schema::BitList(8))]);
    let input: &[u8] = &[2, 3, 0];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_100() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Bool),(2, Schema::Bool)]);
    let input: &[u8] = &[128, 1];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_101() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Bool),(2, Schema::Bool)]);
    let input: &[u8] = &[255, 1];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_102() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true])),(127, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true]))]);
    let input: &[u8] = &[0, 52, 18, 66];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_103() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true])),(127, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true]))]);
    let input: &[u8] = &[1, 52, 18, 66, 0];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_104() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true])),(127, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true]))]);
    let input: &[u8] = &[1, 52];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_105() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true])),(127, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true]))]);
    let input: &[u8] = &[3, 52, 18, 66];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_106() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::Uint8])), vec![true,false,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::Uint8,Schema::Uint8])), vec![false,true,true,true]))]);
    let input: &[u8] = &[1, 6, 0, 0, 0, 238, 7, 170];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_107() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::Uint8])), vec![true,false,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::Uint8,Schema::Uint8])), vec![false,true,true,true]))]);
    let input: &[u8] = &[2, 5, 0, 0, 0, 7, 170, 187];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_108() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::Uint8])), vec![true,false,false,false,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::Uint8,Schema::Uint8])), vec![false,true,true,false,false,true])),(9, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::ByteList(4),Schema::Uint8])), vec![false,false,false,true,true,true]))]);
    let input: &[u8] = &[2, 9, 0, 0, 0, 9, 0, 0, 0, 7, 170];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_109() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::Uint8])), vec![true,false,false,false,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::Uint8,Schema::Uint8])), vec![false,true,true,false,false,true])),(9, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::ByteList(4),Schema::Uint8])), vec![false,false,false,true,true,true]))]);
    let input: &[u8] = &[9, 0, 0, 0, 9, 0, 0, 0, 7, 170];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_110() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::Uint8])), vec![true,false,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::Uint8,Schema::Uint8])), vec![false,true,true,true]))]);
    let input: &[u8] = &[1];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_111() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::Uint8])), vec![true,false,false,false,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::Uint8,Schema::Uint8])), vec![false,true,true,false,false,true])),(9, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::ByteList(4),Schema::Uint8])), vec![false,false,false,true,true,true]))]);
    let input: &[u8] = &[9, 6, 0, 0, 0, 238, 7, 170, 187, 204, 221];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_112() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::ByteVector(4)),(2, Schema::Vector(Box::new(Schema::Uint8), 4))]);
    let input: &[u8] = &[1, 222, 173, 190, 239];
    let expected = Value::CompatibleSelected(1, Box::new(Value::Bytes(vec![222, 173, 190, 239])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [62, 90, 37, 184, 117, 133, 207, 75, 209, 39, 156, 198, 106, 54, 24, 207, 99, 50, 100, 204, 149, 149, 55, 99, 164, 146, 122, 56, 121, 74, 60, 38]);
}
#[test] fn vector_113() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::ByteVector(4)),(2, Schema::Vector(Box::new(Schema::Uint8), 4))]);
    let input: &[u8] = &[2, 222, 173, 190, 239];
    let expected = Value::CompatibleSelected(2, Box::new(Value::Sequence(vec![Value::Uint8(222),Value::Uint8(173),Value::Uint8(190),Value::Uint8(239)])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [195, 169, 197, 19, 187, 100, 225, 120, 253, 64, 83, 83, 239, 213, 191, 191, 15, 246, 70, 34, 42, 165, 181, 208, 31, 38, 37, 2, 19, 119, 112, 166]);
}
#[test] fn vector_114() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Container(vec![Schema::Uint8,Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Uint8])), vec![true,false,true])])),(2, Schema::Container(vec![Schema::Uint8,Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Uint8])), vec![false,true,true])]))]);
    let input: &[u8] = &[2, 9, 5, 0, 0, 0, 0, 0, 0, 0, 6];
    let expected = Value::CompatibleSelected(2, Box::new(Value::Sequence(vec![Value::Uint8(9),Value::Sequence(vec![Value::Uint64(5),Value::Uint8(6)])])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [33, 172, 119, 187, 204, 125, 182, 68, 108, 211, 25, 141, 244, 143, 31, 102, 138, 242, 126, 158, 224, 235, 76, 117, 190, 47, 150, 140, 245, 133, 8, 94]);
}
#[test] fn vector_115() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Container(vec![Schema::Uint8,Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Uint8])), vec![true,false,true])])),(2, Schema::Container(vec![Schema::Uint8,Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Uint8])), vec![false,true,true])]))]);
    let input: &[u8] = &[1, 9, 5, 0, 0, 0, 0, 0, 0, 0, 6];
    let expected = Value::CompatibleSelected(1, Box::new(Value::Sequence(vec![Value::Uint8(9),Value::Sequence(vec![Value::Uint64(5),Value::Uint8(6)])])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [201, 10, 217, 171, 215, 180, 177, 122, 72, 59, 20, 216, 238, 105, 18, 218, 170, 43, 28, 156, 233, 165, 126, 160, 164, 16, 151, 35, 255, 159, 186, 73]);
}
#[test] fn vector_116() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Uint8])), vec![true,false,true])), usize::MAX)), vec![])),(2, Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Uint8])), vec![false,true,true])), usize::MAX)), vec![]))]);
    let input: &[u8] = &[2, 3, 0, 0, 0, 0, 0, 0, 0, 1, 4, 0, 0, 0, 0, 0, 0, 0, 2];
    let expected = Value::CompatibleSelected(2, Box::new(Value::Sequence(vec![Value::Sequence(vec![Value::Uint64(3),Value::Uint8(1)]),Value::Sequence(vec![Value::Uint64(4),Value::Uint8(2)])])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [208, 175, 170, 98, 6, 84, 234, 117, 79, 76, 94, 203, 246, 208, 120, 235, 57, 68, 123, 147, 125, 69, 22, 223, 174, 140, 213, 96, 101, 252, 184, 212]);
}
#[test] fn vector_117() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Uint8])), vec![true,false,true])), usize::MAX)), vec![])),(2, Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Uint8])), vec![false,true,true])), usize::MAX)), vec![]))]);
    let input: &[u8] = &[1, 3, 0, 0, 0, 0, 0, 0, 0, 1, 4, 0, 0, 0, 0, 0, 0, 0, 2];
    let expected = Value::CompatibleSelected(1, Box::new(Value::Sequence(vec![Value::Sequence(vec![Value::Uint64(3),Value::Uint8(1)]),Value::Sequence(vec![Value::Uint64(4),Value::Uint8(2)])])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [53, 183, 84, 190, 0, 251, 107, 107, 91, 166, 51, 180, 228, 85, 7, 204, 27, 253, 255, 107, 200, 0, 25, 11, 13, 17, 90, 71, 40, 77, 23, 28]);
}
#[test] fn vector_118() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])), usize::MAX)), vec![])),(2, Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true])), usize::MAX)), vec![]))]);
    let input: &[u8] = &[1];
    let expected = Value::CompatibleSelected(1, Box::new(Value::Sequence(vec![])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [232, 50, 210, 99, 170, 168, 249, 65, 125, 159, 69, 167, 2, 131, 79, 105, 97, 238, 123, 21, 173, 77, 61, 39, 242, 176, 244, 254, 121, 211, 48, 49]);
}
#[test] fn vector_119() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])), usize::MAX)), vec![])),(2, Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true])), usize::MAX)), vec![]))]);
    let input: &[u8] = &[2];
    let expected = Value::CompatibleSelected(2, Box::new(Value::Sequence(vec![])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [103, 53, 99, 12, 13, 208, 174, 66, 245, 5, 207, 46, 34, 152, 81, 144, 46, 87, 4, 142, 15, 227, 11, 134, 20, 74, 61, 151, 165, 240, 244, 106]);
}
#[test] fn vector_120() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::List(Box::new(Schema::Uint16), 4)),(2, Schema::List(Box::new(Schema::Uint16), 4))]);
    let input: &[u8] = &[2];
    let expected = Value::CompatibleSelected(2, Box::new(Value::Sequence(vec![])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [103, 53, 99, 12, 13, 208, 174, 66, 245, 5, 207, 46, 34, 152, 81, 144, 46, 87, 4, 142, 15, 227, 11, 134, 20, 74, 61, 151, 165, 240, 244, 106]);
}
#[test] fn vector_121() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true])),(127, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true]))]);
    let input: &[u8] = &[1, 52, 18, 66];
    let expected = Value::CompatibleSelected(1, Box::new(Value::Sequence(vec![Value::Uint16(4660),Value::Uint8(66)])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [24, 239, 66, 156, 149, 224, 120, 70, 189, 196, 237, 111, 171, 238, 114, 137, 127, 146, 115, 80, 207, 97, 250, 161, 86, 130, 231, 118, 228, 70, 84, 120]);
}
#[test] fn vector_122() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true])),(127, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true]))]);
    let input: &[u8] = &[2, 52, 18, 66];
    let expected = Value::CompatibleSelected(2, Box::new(Value::Sequence(vec![Value::Uint16(4660),Value::Uint8(66)])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [8, 58, 239, 211, 32, 79, 109, 31, 8, 139, 60, 14, 170, 13, 201, 103, 180, 20, 171, 23, 126, 208, 221, 90, 126, 170, 6, 198, 114, 157, 26, 216]);
}
#[test] fn vector_123() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true])),(127, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true]))]);
    let input: &[u8] = &[127, 52, 18, 66];
    let expected = Value::CompatibleSelected(127, Box::new(Value::Sequence(vec![Value::Uint16(4660),Value::Uint8(66)])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [207, 85, 154, 172, 113, 90, 93, 128, 49, 93, 174, 136, 179, 114, 114, 82, 194, 64, 114, 66, 190, 41, 96, 64, 58, 166, 184, 163, 25, 126, 160, 1]);
}
#[test] fn vector_124() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true])),(127, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true]))])),(2, Schema::CompatibleUnion(vec![(5, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true]))]))]);
    let input: &[u8] = &[1, 2, 52, 18, 66];
    let expected = Value::CompatibleSelected(1, Box::new(Value::CompatibleSelected(2, Box::new(Value::Sequence(vec![Value::Uint16(4660),Value::Uint8(66)])))));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [180, 91, 7, 253, 6, 127, 202, 168, 211, 157, 122, 131, 114, 60, 134, 128, 66, 79, 90, 209, 12, 118, 45, 99, 154, 74, 55, 160, 105, 127, 191, 52]);
}
#[test] fn vector_125() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::List(Box::new(Schema::Uint16), 4)),(2, Schema::List(Box::new(Schema::Uint16), 4))]);
    let input: &[u8] = &[1, 1, 0, 2, 0];
    let expected = Value::CompatibleSelected(1, Box::new(Value::Sequence(vec![Value::Uint16(1),Value::Uint16(2)])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [190, 153, 246, 86, 89, 3, 116, 38, 14, 243, 121, 121, 86, 27, 111, 20, 70, 162, 57, 178, 123, 18, 163, 138, 201, 111, 244, 205, 17, 156, 31, 13]);
}
#[test] fn vector_126() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint32,Schema::Uint8])), vec![false,true,true]))]);
    let input: &[u8] = &[1, 5, 0, 0, 0, 7];
    let expected = Value::CompatibleSelected(1, Box::new(Value::Sequence(vec![Value::Bytes(vec![]),Value::Uint8(7)])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [193, 68, 171, 11, 136, 129, 255, 241, 61, 45, 34, 198, 184, 237, 4, 220, 138, 83, 24, 201, 101, 134, 5, 139, 232, 108, 136, 184, 204, 79, 106, 13]);
}
#[test] fn vector_127() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::ByteList(4),Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint32,Schema::Uint8])), vec![false,true,true]))]);
    let input: &[u8] = &[2, 5, 0, 0, 0, 7];
    let expected = Value::CompatibleSelected(2, Box::new(Value::Sequence(vec![Value::Uint32(5),Value::Uint8(7)])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 223, 236, 203, 144, 177, 118, 251, 94, 36, 215, 45, 183, 150, 28, 134, 8, 250, 240, 213, 35, 120, 187, 247, 227, 230, 158, 232, 72, 163, 101, 57]);
}
#[test] fn vector_128() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::BitList(16)),(2, Schema::BitList(16))]);
    let input: &[u8] = &[2, 51];
    let expected = Value::CompatibleSelected(2, Box::new(Value::Bits(vec![true,true,false,false,true])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [139, 225, 32, 151, 156, 116, 219, 193, 163, 12, 143, 136, 241, 200, 72, 167, 156, 21, 139, 216, 167, 162, 221, 211, 240, 147, 116, 104, 19, 162, 141, 148]);
}
#[test] fn vector_129() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::BitVector(8)),(2, Schema::BitVector(8))]);
    let input: &[u8] = &[1, 141];
    let expected = Value::CompatibleSelected(1, Box::new(Value::Bits(vec![true,false,true,true,false,false,false,true])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [165, 31, 238, 82, 74, 227, 45, 154, 57, 249, 185, 32, 36, 219, 86, 174, 98, 11, 233, 72, 188, 135, 188, 121, 124, 4, 157, 170, 171, 88, 112, 253]);
}
#[test] fn vector_130() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::ByteList(8)),(2, Schema::ByteList(8))]);
    let input: &[u8] = &[2, 1, 2, 3];
    let expected = Value::CompatibleSelected(2, Box::new(Value::Bytes(vec![1, 2, 3])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [6, 253, 54, 97, 190, 227, 112, 213, 85, 202, 83, 235, 35, 82, 70, 89, 236, 5, 31, 143, 98, 82, 243, 191, 187, 49, 102, 53, 134, 44, 138, 92]);
}
#[test] fn vector_131() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::ByteVector(4)),(2, Schema::ByteVector(4))]);
    let input: &[u8] = &[1, 222, 173, 190, 239];
    let expected = Value::CompatibleSelected(1, Box::new(Value::Bytes(vec![222, 173, 190, 239])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [62, 90, 37, 184, 117, 133, 207, 75, 209, 39, 156, 198, 106, 54, 24, 207, 99, 50, 100, 204, 149, 149, 55, 99, 164, 146, 122, 56, 121, 74, 60, 38]);
}
#[test] fn vector_132() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Container(vec![Schema::Uint32,Schema::Uint32])),(2, Schema::Container(vec![Schema::Uint32,Schema::Uint32]))]);
    let input: &[u8] = &[2, 13, 12, 11, 10, 4, 3, 2, 1];
    let expected = Value::CompatibleSelected(2, Box::new(Value::Sequence(vec![Value::Uint32(168496141),Value::Uint32(16909060)])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [25, 77, 111, 143, 243, 154, 167, 120, 233, 152, 28, 6, 247, 208, 192, 22, 235, 238, 115, 132, 57, 53, 70, 55, 156, 253, 129, 249, 10, 109, 213, 226]);
}
#[test] fn vector_133() {
    let s = Schema::CompatibleUnion(vec![(42, Schema::Uint8)]);
    let input: &[u8] = &[42, 171];
    let expected = Value::CompatibleSelected(42, Box::new(Value::Uint8(171)));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [78, 208, 54, 169, 119, 2, 11, 118, 43, 184, 91, 172, 90, 147, 96, 70, 122, 242, 69, 35, 123, 213, 32, 55, 151, 147, 54, 116, 250, 232, 105, 101]);
}
#[test] fn vector_134() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Uint64),(64, Schema::Uint64)]);
    let input: &[u8] = &[1, 239, 205, 171, 144, 120, 86, 52, 18];
    let expected = Value::CompatibleSelected(1, Box::new(Value::Uint64(1311768467294899695)));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [44, 126, 10, 215, 69, 24, 32, 106, 85, 72, 72, 201, 39, 107, 225, 67, 50, 157, 192, 201, 217, 127, 149, 186, 159, 68, 153, 197, 202, 134, 29, 39]);
}
#[test] fn vector_135() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Uint64),(64, Schema::Uint64)]);
    let input: &[u8] = &[64, 239, 205, 171, 144, 120, 86, 52, 18];
    let expected = Value::CompatibleSelected(64, Box::new(Value::Uint64(1311768467294899695)));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [199, 175, 27, 11, 226, 209, 209, 75, 29, 45, 104, 212, 39, 246, 97, 54, 46, 211, 119, 154, 37, 155, 248, 78, 188, 169, 158, 52, 174, 224, 83, 255]);
}
#[test] fn vector_136() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Vector(Box::new(Schema::Uint16), 3)),(2, Schema::Vector(Box::new(Schema::Uint16), 3))]);
    let input: &[u8] = &[1, 17, 17, 34, 34, 51, 51];
    let expected = Value::CompatibleSelected(1, Box::new(Value::Sequence(vec![Value::Uint16(4369),Value::Uint16(8738),Value::Uint16(13107)])));
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [2, 191, 32, 253, 86, 12, 40, 135, 217, 168, 214, 79, 106, 188, 144, 123, 67, 28, 42, 219, 125, 182, 34, 130, 98, 207, 46, 26, 75, 84, 253, 97]);
}
#[test] fn vector_137() {
    let s = Schema::Container(vec![Schema::BitList(5),Schema::BitVector(2),Schema::BitVector(1),Schema::BitList(6),Schema::BitVector(8)]);
    let input: &[u8] = &[19, 0, 0, 0, 1, 1, 12, 0, 0, 0, 85, 13, 118];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_138() {
    let s = Schema::Container(vec![Schema::BitList(5),Schema::BitVector(2),Schema::BitVector(1),Schema::BitList(6),Schema::BitVector(8)]);
    let input: &[u8] = &[9, 0, 0, 0, 1, 1, 12, 0, 0, 0, 85, 13, 118];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_139() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::BitList(12)]);
    let input: &[u8] = &[42, 5, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_140() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::BitList(12)]);
    let input: &[u8] = &[42, 5, 0, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_141() {
    let s = Schema::Container(vec![Schema::ByteList(1),Schema::Bool]);
    let input: &[u8] = &[5, 0, 0, 0, 2, 9, 9];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_142() {
    let s = Schema::Container(vec![Schema::Uint32,Schema::CompatibleUnion(vec![(1, Schema::Bool),(2, Schema::Bool)])]);
    let input: &[u8] = &[7, 0, 0, 0, 8, 0, 0, 0];
    assert!(s.decode(input).is_err());
}
#[test] fn vector_143() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::Uint64]);
    let input: &[u8] = &[];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_144() {
    let s = Schema::Container(vec![Schema::Uint32,Schema::Uint16]);
    let input: &[u8] = &[1, 0, 0, 0, 2, 0, 255, 255];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_145() {
    let s = Schema::Container(vec![Schema::Uint32,Schema::Uint16]);
    let input: &[u8] = &[1, 0, 0, 0, 2];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_146() {
    let s = Schema::Container(vec![Schema::Bool,Schema::ByteList(1)]);
    let input: &[u8] = &[2, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_147() {
    let s = Schema::Container(vec![Schema::Bool,Schema::ByteList(1)]);
    let input: &[u8] = &[2, 0, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_148() {
    let s = Schema::Container(vec![Schema::Container(vec![Schema::ByteList(8),Schema::ByteList(8)]),Schema::Container(vec![Schema::ByteList(8),Schema::ByteList(8)]),Schema::Container(vec![Schema::ByteList(8),Schema::ByteList(8)])]);
    let input: &[u8] = &[12, 0, 0, 0, 12, 0, 0, 0, 28, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_149() {
    let s = Schema::Container(vec![Schema::Container(vec![Schema::ByteList(8),Schema::ByteList(8)]),Schema::Container(vec![Schema::ByteList(8),Schema::ByteList(8)]),Schema::Container(vec![Schema::ByteList(8),Schema::ByteList(8)])]);
    let input: &[u8] = &[12, 0, 0, 0, 28, 0, 0, 0, 28, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_150() {
    let s = Schema::Container(vec![Schema::Container(vec![Schema::ByteList(8),Schema::ByteList(8)]),Schema::Container(vec![Schema::ByteList(8),Schema::ByteList(8)]),Schema::Container(vec![Schema::ByteList(8),Schema::ByteList(8)])]);
    let input: &[u8] = &[12, 0, 0, 0, 8, 0, 0, 0, 28, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_151() {
    let s = Schema::Container(vec![Schema::Container(vec![Schema::ByteList(8),Schema::ByteList(8)]),Schema::Container(vec![Schema::ByteList(8),Schema::ByteList(8)]),Schema::Container(vec![Schema::ByteList(8),Schema::ByteList(8)])]);
    let input: &[u8] = &[12, 0, 0, 0, 32, 0, 0, 0, 28, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_152() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::List(Box::new(Schema::BitVector(12)), 4)]);
    let input: &[u8] = &[170, 5, 0, 0, 0, 255, 128, 255, 15];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_153() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::List(Box::new(Schema::Uint16), 4),Schema::Uint32,Schema::List(Box::new(Schema::Uint16), 4)]);
    let input: &[u8] = &[255, 13, 0, 0, 0, 170, 187, 204, 221, 13, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_154() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::List(Box::new(Schema::Uint16), 4),Schema::Uint32,Schema::List(Box::new(Schema::Uint16), 4)]);
    let input: &[u8] = &[255, 14, 0, 0, 0, 170, 187, 204, 221, 14, 0, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_155() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::List(Box::new(Schema::Uint16), 4),Schema::Uint32,Schema::List(Box::new(Schema::Uint16), 4)]);
    let input: &[u8] = &[255, 12, 0, 0, 0, 170, 187, 204, 221, 13, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_156() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::List(Box::new(Schema::Uint16), 4),Schema::Uint32,Schema::List(Box::new(Schema::Uint16), 4)]);
    let input: &[u8] = &[255, 13, 0, 0, 0, 170, 187, 204, 221, 21, 0, 0, 0, 17, 17, 34, 34];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_157() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::List(Box::new(Schema::Uint16), 4),Schema::Uint32,Schema::List(Box::new(Schema::Uint16), 4)]);
    let input: &[u8] = &[255, 13, 0, 0, 0, 170, 187, 204, 221, 12, 0, 0, 0, 17, 17, 34, 34];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_158() {
    let s = Schema::Container(vec![Schema::ByteList(512),Schema::ByteList(512)]);
    let input: &[u8] = &[8, 0, 1, 0, 8, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_159() {
    let s = Schema::Container(vec![Schema::BitList(5),Schema::BitVector(2),Schema::BitVector(1),Schema::BitList(6),Schema::BitVector(8)]);
    let input: &[u8] = &[11, 0, 0, 0, 1, 1, 12, 0, 0, 0, 85, 13, 118];
    let expected = Value::Sequence(vec![Value::Bits(vec![true,false,true]),Value::Bits(vec![true,false]),Value::Bits(vec![true]),Value::Bits(vec![false,true,true,false,true,true]),Value::Bits(vec![true,false,true,false,true,false,true,false])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [219, 141, 125, 164, 142, 66, 128, 181, 92, 237, 147, 206, 99, 89, 106, 140, 10, 123, 168, 26, 105, 110, 195, 98, 153, 78, 2, 212, 195, 146, 122, 27]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [219, 141, 125, 164, 142, 66, 128, 181, 92, 237, 147, 206, 99, 89, 106, 140, 10, 123, 168, 26, 105, 110, 195, 98, 153, 78, 2, 212, 195, 146, 122, 27]);
}
#[test] fn vector_160() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::BitList(12)]);
    let input: &[u8] = &[42, 5, 0, 0, 0, 141, 13];
    let expected = Value::Sequence(vec![Value::Uint8(42),Value::Bits(vec![true,false,true,true,false,false,false,true,true,false,true])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [190, 35, 80, 118, 154, 145, 76, 218, 100, 187, 230, 241, 225, 3, 55, 17, 181, 28, 146, 172, 208, 0, 144, 231, 155, 175, 12, 193, 221, 153, 173, 117]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [190, 35, 80, 118, 154, 145, 76, 218, 100, 187, 230, 241, 225, 3, 55, 17, 181, 28, 146, 172, 208, 0, 144, 231, 155, 175, 12, 193, 221, 153, 173, 117]);
}
#[test] fn vector_161() {
    let s = Schema::Container(vec![Schema::Uint64,Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true])),(127, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true]))])]);
    let input: &[u8] = &[7, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 1, 52, 18, 66];
    let expected = Value::Sequence(vec![Value::Uint64(7),Value::CompatibleSelected(1, Box::new(Value::Sequence(vec![Value::Uint16(4660),Value::Uint8(66)])))]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [107, 209, 188, 140, 9, 4, 108, 50, 156, 201, 47, 145, 117, 174, 227, 79, 156, 142, 163, 172, 57, 41, 11, 67, 102, 252, 44, 197, 244, 209, 171, 18]);
}
#[test] fn vector_162() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::List(Box::new(Schema::Uint64), 6),Schema::Uint32,Schema::List(Box::new(Schema::Uint16), 5),Schema::Uint16]);
    let input: &[u8] = &[42, 15, 0, 0, 0, 170, 187, 204, 221, 39, 0, 0, 0, 52, 18, 136, 119, 102, 85, 68, 51, 34, 17, 0, 255, 238, 221, 204, 187, 170, 153, 8, 7, 6, 5, 4, 3, 2, 1, 239, 190, 254, 202];
    let expected = Value::Sequence(vec![Value::Uint8(42),Value::Sequence(vec![Value::Uint64(1234605616436508552),Value::Uint64(11072869122414935808),Value::Uint64(72623859790382856)]),Value::Uint32(3721182122),Value::Sequence(vec![Value::Uint16(48879),Value::Uint16(51966)]),Value::Uint16(4660)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [146, 224, 9, 252, 136, 88, 38, 77, 229, 235, 182, 144, 254, 100, 105, 8, 60, 161, 50, 80, 16, 162, 165, 42, 142, 125, 29, 62, 200, 55, 44, 45]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [146, 224, 9, 252, 136, 88, 38, 77, 229, 235, 182, 144, 254, 100, 105, 8, 60, 161, 50, 80, 16, 162, 165, 42, 142, 125, 29, 62, 200, 55, 44, 45]);
}
#[test] fn vector_163() {
    let s = Schema::Container(vec![Schema::List(Box::new(Schema::Uint16), 5),Schema::Uint32]);
    let input: &[u8] = &[8, 0, 0, 0, 170, 187, 204, 221, 239, 190, 254, 202];
    let expected = Value::Sequence(vec![Value::Sequence(vec![Value::Uint16(48879),Value::Uint16(51966)]),Value::Uint32(3721182122)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [20, 111, 134, 14, 6, 106, 163, 156, 142, 50, 145, 105, 55, 169, 166, 108, 44, 130, 241, 101, 65, 206, 5, 54, 145, 172, 130, 150, 178, 26, 50, 194]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [20, 111, 134, 14, 6, 106, 163, 156, 142, 50, 145, 105, 55, 169, 166, 108, 44, 130, 241, 101, 65, 206, 5, 54, 145, 172, 130, 150, 178, 26, 50, 194]);
}
#[test] fn vector_164() {
    let s = Schema::Container(vec![Schema::List(Box::new(Schema::Uint64), 6)]);
    let input: &[u8] = &[4, 0, 0, 0, 136, 119, 102, 85, 68, 51, 34, 17, 0, 255, 238, 221, 204, 187, 170, 153, 8, 7, 6, 5, 4, 3, 2, 1];
    let expected = Value::Sequence(vec![Value::Sequence(vec![Value::Uint64(1234605616436508552),Value::Uint64(11072869122414935808),Value::Uint64(72623859790382856)])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [145, 169, 104, 82, 206, 196, 124, 8, 242, 52, 178, 110, 183, 225, 221, 99, 239, 201, 151, 224, 199, 200, 197, 251, 128, 133, 244, 131, 176, 211, 107, 7]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [145, 169, 104, 82, 206, 196, 124, 8, 242, 52, 178, 110, 183, 225, 221, 99, 239, 201, 151, 224, 199, 200, 197, 251, 128, 133, 244, 131, 176, 211, 107, 7]);
}
#[test] fn vector_165() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::Container(vec![Schema::Uint16,Schema::List(Box::new(Schema::Uint16), 5)]),Schema::Uint32]);
    let input: &[u8] = &[42, 9, 0, 0, 0, 170, 187, 204, 221, 52, 18, 6, 0, 0, 0, 239, 190, 254, 202];
    let expected = Value::Sequence(vec![Value::Uint8(42),Value::Sequence(vec![Value::Uint16(4660),Value::Sequence(vec![Value::Uint16(48879),Value::Uint16(51966)])]),Value::Uint32(3721182122)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [132, 225, 161, 197, 191, 159, 253, 167, 196, 124, 149, 58, 153, 207, 254, 39, 105, 39, 205, 79, 181, 170, 189, 102, 81, 48, 10, 247, 120, 236, 180, 188]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [132, 225, 161, 197, 191, 159, 253, 167, 196, 124, 149, 58, 153, 207, 254, 39, 105, 39, 205, 79, 181, 170, 189, 102, 81, 48, 10, 247, 120, 236, 180, 188]);
}
#[test] fn vector_166() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::List(Box::new(Schema::Uint64), 6),Schema::List(Box::new(Schema::Uint16), 5)]);
    let input: &[u8] = &[42, 9, 0, 0, 0, 9, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint8(42),Value::Sequence(vec![]),Value::Sequence(vec![])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [34, 185, 239, 203, 162, 158, 57, 167, 246, 176, 239, 192, 231, 120, 63, 128, 229, 207, 160, 213, 45, 28, 188, 40, 9, 60, 255, 31, 167, 69, 123, 147]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [34, 185, 239, 203, 162, 158, 57, 167, 246, 176, 239, 192, 231, 120, 63, 128, 229, 207, 160, 213, 45, 28, 188, 40, 9, 60, 255, 31, 167, 69, 123, 147]);
}
#[test] fn vector_167() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::List(Box::new(Schema::Uint64), 6),Schema::List(Box::new(Schema::Uint16), 5)]);
    let input: &[u8] = &[42, 9, 0, 0, 0, 33, 0, 0, 0, 136, 119, 102, 85, 68, 51, 34, 17, 0, 255, 238, 221, 204, 187, 170, 153, 8, 7, 6, 5, 4, 3, 2, 1, 239, 190, 254, 202];
    let expected = Value::Sequence(vec![Value::Uint8(42),Value::Sequence(vec![Value::Uint64(1234605616436508552),Value::Uint64(11072869122414935808),Value::Uint64(72623859790382856)]),Value::Sequence(vec![Value::Uint16(48879),Value::Uint16(51966)])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [136, 199, 227, 113, 218, 117, 72, 169, 120, 52, 189, 78, 88, 238, 129, 174, 200, 121, 160, 39, 209, 154, 32, 4, 148, 111, 16, 3, 61, 223, 161, 98]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [136, 199, 227, 113, 218, 117, 72, 169, 120, 52, 189, 78, 88, 238, 129, 174, 200, 121, 160, 39, 209, 154, 32, 4, 148, 111, 16, 3, 61, 223, 161, 98]);
}
#[test] fn vector_168() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::List(Box::new(Schema::Uint64), 6),Schema::List(Box::new(Schema::Uint16), 5)]);
    let input: &[u8] = &[42, 9, 0, 0, 0, 9, 0, 0, 0, 239, 190, 254, 202];
    let expected = Value::Sequence(vec![Value::Uint8(42),Value::Sequence(vec![]),Value::Sequence(vec![Value::Uint16(48879),Value::Uint16(51966)])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [32, 68, 16, 80, 105, 125, 106, 253, 252, 27, 197, 86, 73, 55, 125, 130, 138, 221, 202, 232, 61, 180, 120, 151, 233, 42, 138, 251, 214, 95, 103, 64]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [32, 68, 16, 80, 105, 125, 106, 253, 252, 27, 197, 86, 73, 55, 125, 130, 138, 221, 202, 232, 61, 180, 120, 151, 233, 42, 138, 251, 214, 95, 103, 64]);
}
#[test] fn vector_169() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::List(Box::new(Schema::Uint64), 6),Schema::List(Box::new(Schema::Uint16), 5)]);
    let input: &[u8] = &[42, 9, 0, 0, 0, 33, 0, 0, 0, 136, 119, 102, 85, 68, 51, 34, 17, 0, 255, 238, 221, 204, 187, 170, 153, 8, 7, 6, 5, 4, 3, 2, 1];
    let expected = Value::Sequence(vec![Value::Uint8(42),Value::Sequence(vec![Value::Uint64(1234605616436508552),Value::Uint64(11072869122414935808),Value::Uint64(72623859790382856)]),Value::Sequence(vec![])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [186, 145, 148, 3, 129, 214, 23, 190, 83, 49, 98, 145, 172, 165, 102, 8, 246, 27, 82, 131, 232, 183, 231, 21, 93, 39, 246, 124, 232, 219, 148, 242]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [186, 145, 148, 3, 129, 214, 23, 190, 83, 49, 98, 145, 172, 165, 102, 8, 246, 27, 82, 131, 232, 183, 231, 21, 93, 39, 246, 124, 232, 219, 148, 242]);
}
#[test] fn vector_170() {
    let s = Schema::Container(vec![Schema::Uint64,Schema::List(Box::new(Schema::Uint64), 16),Schema::BitList(2048)]);
    let input: &[u8] = &[52, 18, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 40, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 45, 3];
    let expected = Value::Sequence(vec![Value::Uint64(4660),Value::Sequence(vec![Value::Uint64(1),Value::Uint64(2),Value::Uint64(3)]),Value::Bits(vec![true,false,true,true,false,true,false,false,true])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [198, 139, 29, 210, 79, 85, 181, 121, 65, 135, 161, 136, 60, 254, 40, 11, 177, 138, 245, 182, 218, 205, 245, 176, 194, 64, 58, 176, 42, 205, 204, 215]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [198, 139, 29, 210, 79, 85, 181, 121, 65, 135, 161, 136, 60, 254, 40, 11, 177, 138, 245, 182, 218, 205, 245, 176, 194, 64, 58, 176, 42, 205, 204, 215]);
}
#[test] fn vector_171() {
    let s = Schema::Container(vec![Schema::Uint64,Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]),Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![])]);
    let input: &[u8] = &[52, 18, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 40, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 45, 3];
    let expected = Value::Sequence(vec![Value::Uint64(4660),Value::Sequence(vec![Value::Uint64(1),Value::Uint64(2),Value::Uint64(3)]),Value::Bits(vec![true,false,true,true,false,true,false,false,true])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [66, 7, 56, 49, 162, 251, 222, 72, 161, 156, 129, 35, 204, 192, 167, 24, 82, 229, 249, 220, 152, 155, 91, 160, 39, 58, 54, 239, 86, 9, 238, 129]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [66, 7, 56, 49, 162, 251, 222, 72, 161, 156, 129, 35, 204, 192, 167, 24, 82, 229, 249, 220, 152, 155, 91, 160, 39, 58, 54, 239, 86, 9, 238, 129]);
}
#[test] fn vector_172() {
    let s = Schema::Container(vec![Schema::Uint64,Schema::List(Box::new(Schema::Uint64), 8),Schema::ByteVector(4)]);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(0),Value::Sequence(vec![]),Value::Bytes(vec![0, 0, 0, 0])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [20, 92, 38, 219, 29, 13, 98, 240, 224, 7, 53, 23, 94, 232, 148, 153, 95, 10, 247, 169, 214, 156, 55, 141, 83, 145, 71, 194, 114, 157, 83, 109]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [20, 92, 38, 219, 29, 13, 98, 240, 224, 7, 53, 23, 94, 232, 148, 153, 95, 10, 247, 169, 214, 156, 55, 141, 83, 145, 71, 194, 114, 157, 83, 109]);
}
#[test] fn vector_173() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::Uint16,Schema::Uint32,Schema::Uint64,Schema::Uint128,Schema::Uint256]);
    let input: &[u8] = &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255];
    let expected = Value::Sequence(vec![Value::Uint8(255),Value::Uint16(65535),Value::Uint32(4294967295),Value::Uint64(18446744073709551615),Value::Uint128(340282366920938463463374607431768211455),Value::Uint256([255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [203, 150, 247, 145, 157, 191, 14, 73, 109, 139, 173, 71, 232, 155, 156, 23, 34, 180, 204, 55, 183, 255, 152, 14, 199, 42, 95, 216, 162, 217, 95, 59]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [203, 150, 247, 145, 157, 191, 14, 73, 109, 139, 173, 71, 232, 155, 156, 23, 34, 180, 204, 55, 183, 255, 152, 14, 199, 42, 95, 216, 162, 217, 95, 59]);
}
#[test] fn vector_174() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::Uint16,Schema::Uint32,Schema::Uint64,Schema::Uint128,Schema::Uint256]);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint8(0),Value::Uint16(0),Value::Uint32(0),Value::Uint64(0),Value::Uint128(0),Value::Uint256([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [199, 128, 9, 253, 240, 127, 197, 106, 17, 241, 34, 55, 6, 88, 163, 83, 170, 165, 66, 237, 99, 228, 76, 75, 193, 95, 244, 205, 16, 90, 179, 60]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [199, 128, 9, 253, 240, 127, 197, 106, 17, 241, 34, 55, 6, 88, 163, 83, 170, 165, 66, 237, 99, 228, 76, 75, 193, 95, 244, 205, 16, 90, 179, 60]);
}
#[test] fn vector_175() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])]);
    let input: &[u8] = &[255, 52, 18, 86];
    let expected = Value::Sequence(vec![Value::Uint8(255),Value::Sequence(vec![Value::Uint16(4660),Value::Uint8(86)])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [130, 163, 175, 117, 146, 47, 255, 36, 140, 110, 36, 116, 95, 195, 127, 137, 70, 206, 62, 90, 247, 184, 191, 71, 120, 242, 151, 236, 72, 234, 83, 60]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [130, 163, 175, 117, 146, 47, 255, 36, 140, 110, 36, 116, 95, 195, 127, 137, 70, 206, 62, 90, 247, 184, 191, 71, 120, 242, 151, 236, 72, 234, 83, 60]);
}
#[test] fn vector_176() {
    let s = Schema::Container(vec![Schema::Uint16,Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]),Schema::Uint8]);
    let input: &[u8] = &[205, 171, 7, 0, 0, 0, 255];
    let expected = Value::Sequence(vec![Value::Uint16(43981),Value::Sequence(vec![]),Value::Uint8(255)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [200, 137, 180, 190, 14, 11, 202, 31, 224, 255, 221, 2, 53, 177, 246, 180, 223, 127, 53, 111, 26, 161, 154, 39, 67, 51, 138, 39, 24, 67, 5, 126]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [200, 137, 180, 190, 14, 11, 202, 31, 224, 255, 221, 2, 53, 177, 246, 180, 223, 127, 53, 111, 26, 161, 154, 39, 67, 51, 138, 39, 24, 67, 5, 126]);
}
#[test] fn vector_177() {
    let s = Schema::Container(vec![Schema::Uint16,Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]),Schema::Uint8]);
    let input: &[u8] = &[205, 171, 7, 0, 0, 0, 255, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint16(43981),Value::Sequence(vec![Value::Uint64(1),Value::Uint64(2),Value::Uint64(3)]),Value::Uint8(255)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [116, 103, 47, 37, 169, 250, 250, 80, 239, 250, 33, 171, 9, 117, 59, 121, 89, 124, 60, 132, 193, 212, 96, 74, 238, 157, 49, 179, 69, 47, 115, 67]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [116, 103, 47, 37, 169, 250, 250, 80, 239, 250, 33, 171, 9, 117, 59, 121, 89, 124, 60, 132, 193, 212, 96, 74, 238, 157, 49, 179, 69, 47, 115, 67]);
}
#[test] fn vector_178() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::Uint16,Schema::Uint32,Schema::Uint64,Schema::Bool]);
    let input: &[u8] = &[17, 34, 34, 51, 51, 51, 51, 68, 68, 68, 68, 68, 68, 68, 68, 1];
    let expected = Value::Sequence(vec![Value::Uint8(17),Value::Uint16(8738),Value::Uint32(858993459),Value::Uint64(4919131752989213764),Value::Bool(true)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [51, 143, 162, 25, 79, 190, 203, 27, 251, 177, 253, 93, 193, 178, 222, 51, 186, 116, 186, 98, 46, 20, 71, 14, 78, 122, 244, 89, 189, 152, 159, 237]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [51, 143, 162, 25, 79, 190, 203, 27, 251, 177, 253, 93, 193, 178, 222, 51, 186, 116, 186, 98, 46, 20, 71, 14, 78, 122, 244, 89, 189, 152, 159, 237]);
}
#[test] fn vector_179() {
    let s = Schema::Container(vec![Schema::Uint8,Schema::Uint16,Schema::Uint32,Schema::Uint64,Schema::Bool,Schema::Uint8,Schema::Uint32]);
    let input: &[u8] = &[17, 34, 34, 51, 51, 51, 51, 68, 68, 68, 68, 68, 68, 68, 68, 1, 85, 102, 102, 102, 102];
    let expected = Value::Sequence(vec![Value::Uint8(17),Value::Uint16(8738),Value::Uint32(858993459),Value::Uint64(4919131752989213764),Value::Bool(true),Value::Uint8(85),Value::Uint32(1717986918)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [243, 177, 20, 55, 16, 231, 11, 215, 7, 210, 169, 161, 133, 111, 128, 43, 47, 253, 238, 124, 180, 42, 222, 39, 202, 9, 211, 241, 4, 117, 236, 43]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [243, 177, 20, 55, 16, 231, 11, 215, 7, 210, 169, 161, 133, 111, 128, 43, 47, 253, 238, 124, 180, 42, 222, 39, 202, 9, 211, 241, 4, 117, 236, 43]);
}
#[test] fn vector_180() {
    let s = Schema::Container(vec![Schema::Uint64,Schema::Container(vec![Schema::Uint64,Schema::ByteVector(32)]),Schema::Bool]);
    let input: &[u8] = &[64, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 1];
    let expected = Value::Sequence(vec![Value::Uint64(64),Value::Sequence(vec![Value::Uint64(9),Value::Bytes(vec![171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171, 171])]),Value::Bool(true)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [198, 196, 255, 40, 197, 35, 201, 230, 3, 97, 223, 153, 128, 68, 119, 33, 214, 146, 17, 175, 150, 161, 202, 76, 66, 9, 132, 207, 27, 102, 231, 77]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [198, 196, 255, 40, 197, 35, 201, 230, 3, 97, 223, 153, 128, 68, 119, 33, 214, 146, 17, 175, 150, 161, 202, 76, 66, 9, 132, 207, 27, 102, 231, 77]);
}
#[test] fn vector_181() {
    let s = Schema::Container(vec![Schema::Uint64,Schema::ByteVector(32),Schema::Bool]);
    let input: &[u8] = &[64, 0, 0, 0, 0, 0, 0, 0, 72, 152, 244, 131, 75, 223, 41, 92, 233, 117, 41, 196, 96, 231, 44, 204, 99, 205, 250, 160, 161, 213, 227, 231, 55, 70, 43, 142, 246, 26, 99, 223, 1];
    let expected = Value::Sequence(vec![Value::Uint64(64),Value::Bytes(vec![72, 152, 244, 131, 75, 223, 41, 92, 233, 117, 41, 196, 96, 231, 44, 204, 99, 205, 250, 160, 161, 213, 227, 231, 55, 70, 43, 142, 246, 26, 99, 223]),Value::Bool(true)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [198, 196, 255, 40, 197, 35, 201, 230, 3, 97, 223, 153, 128, 68, 119, 33, 214, 146, 17, 175, 150, 161, 202, 76, 66, 9, 132, 207, 27, 102, 231, 77]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [198, 196, 255, 40, 197, 35, 201, 230, 3, 97, 223, 153, 128, 68, 119, 33, 214, 146, 17, 175, 150, 161, 202, 76, 66, 9, 132, 207, 27, 102, 231, 77]);
}
#[test] fn vector_182() {
    let s = Schema::Container(vec![Schema::ByteList(512),Schema::ByteList(512)]);
    let input: &[u8] = &[8, 0, 0, 0, 52, 1, 0, 0, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 16, 17, 18, 19];
    let expected = Value::Sequence(vec![Value::Bytes(vec![160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203]),Value::Bytes(vec![16, 17, 18, 19])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [214, 208, 232, 197, 231, 9, 213, 93, 42, 219, 36, 200, 46, 145, 46, 162, 123, 92, 181, 86, 74, 163, 109, 102, 142, 149, 245, 91, 90, 216, 2, 105]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [214, 208, 232, 197, 231, 9, 213, 93, 42, 219, 36, 200, 46, 145, 46, 162, 123, 92, 181, 86, 74, 163, 109, 102, 142, 149, 245, 91, 90, 216, 2, 105]);
}
#[test] fn vector_183() {
    let s = Schema::Container(vec![Schema::ByteList(512),Schema::BitVector(256),Schema::ByteList(512),Schema::BitVector(257),Schema::ByteList(512),Schema::BitVector(1280),Schema::ByteList(512),Schema::BitVector(1281)]);
    let input: &[u8] = &[146, 1, 0, 0, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 150, 1, 0, 0, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 0, 158, 1, 0, 0, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 170, 1, 0, 0, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 0, 16, 17, 18, 19, 32, 33, 34, 35, 36, 37, 38, 39, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79];
    let expected = Value::Sequence(vec![Value::Bytes(vec![16, 17, 18, 19]),Value::Bits(vec![true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true]),Value::Bytes(vec![32, 33, 34, 35, 36, 37, 38, 39]),Value::Bits(vec![true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false]),Value::Bytes(vec![48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59]),Value::Bits(vec![true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false]),Value::Bytes(vec![64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79]),Value::Bits(vec![true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false,true,false,false])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [237, 165, 151, 26, 137, 54, 139, 103, 106, 144, 167, 79, 37, 92, 136, 170, 55, 177, 144, 23, 30, 224, 54, 49, 206, 119, 237, 6, 237, 178, 167, 26]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [237, 165, 151, 26, 137, 54, 139, 103, 106, 144, 167, 79, 37, 92, 136, 170, 55, 177, 144, 23, 30, 224, 54, 49, 206, 119, 237, 6, 237, 178, 167, 26]);
}
#[test] fn vector_184() {
    let s = Schema::List(Box::new(Schema::ByteList(8)), 4);
    let input: &[u8] = &[0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_185() {
    let s = Schema::List(Box::new(Schema::ByteList(8)), 4);
    let input: &[u8] = &[1, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_186() {
    let s = Schema::List(Box::new(Schema::ByteList(8)), 4);
    let input: &[u8] = &[20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_187() {
    let s = Schema::List(Box::new(Schema::ByteList(8)), 4);
    let input: &[u8] = &[8, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_188() {
    let s = Schema::List(Box::new(Schema::ByteList(8)), 4);
    let input: &[u8] = &[6, 0, 0, 0, 170, 187, 204, 221];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_189() {
    let s = Schema::List(Box::new(Schema::ByteList(8)), 4);
    let input: &[u8] = &[0, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_190() {
    let s = Schema::List(Box::new(Schema::ByteList(8)), 4);
    let input: &[u8] = &[8, 0, 0, 0, 12, 0, 0, 0, 170, 187];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_191() {
    let s = Schema::List(Box::new(Schema::ByteList(8)), 4);
    let input: &[u8] = &[12, 0, 0, 0, 15, 0, 0, 0, 13, 0, 0, 0, 170, 187, 204, 221];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_192() {
    let s = Schema::List(Box::new(Schema::Container(vec![Schema::ByteList(8),Schema::ByteList(8)])), 4);
    let input: &[u8] = &[8, 0, 0, 0, 12, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0, 8, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_193() {
    let s = Schema::List(Box::new(Schema::Uint16), 8);
    let input: &[u8] = &[1, 0, 2, 0, 3];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_194() {
    let s = Schema::List(Box::new(Schema::Uint32), 3);
    let input: &[u8] = &[1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_195() {
    let s = Schema::List(Box::new(Schema::Uint64), 4);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_196() {
    let s = Schema::List(Box::new(Schema::ByteList(8)), 64);
    let input: &[u8] = &[240, 255, 255, 255, 222, 173, 190, 239];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_197() {
    let s = Schema::List(Box::new(Schema::Uint8), 8);
    let input: &[u8] = &[222, 173, 190, 239];
    let expected = Value::Sequence(vec![Value::Uint8(222),Value::Uint8(173),Value::Uint8(190),Value::Uint8(239)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [22, 77, 133, 185, 104, 215, 206, 213, 28, 232, 107, 14, 193, 239, 250, 39, 186, 126, 187, 91, 1, 8, 177, 188, 181, 57, 151, 183, 104, 206, 207, 3]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [22, 77, 133, 185, 104, 215, 206, 213, 28, 232, 107, 14, 193, 239, 250, 39, 186, 126, 187, 91, 1, 8, 177, 188, 181, 57, 151, 183, 104, 206, 207, 3]);
}
#[test] fn vector_198() {
    let s = Schema::List(Box::new(Schema::ByteVector(32)), 8);
    let input: &[u8] = &[];
    let expected = Value::Sequence(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [232, 229, 39, 232, 79, 102, 97, 99, 169, 14, 249, 0, 224, 19, 245, 107, 10, 77, 2, 1, 72, 178, 34, 64, 87, 183, 25, 243, 81, 176, 3, 166]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [232, 229, 39, 232, 79, 102, 97, 99, 169, 14, 249, 0, 224, 19, 245, 107, 10, 77, 2, 1, 72, 178, 34, 64, 87, 183, 25, 243, 81, 176, 3, 166]);
}
#[test] fn vector_199() {
    let s = Schema::List(Box::new(Schema::ByteVector(32)), 8);
    let input: &[u8] = &[170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170];
    let expected = Value::Sequence(vec![Value::Bytes(vec![170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [35, 246, 18, 80, 235, 128, 58, 237, 96, 159, 107, 123, 118, 2, 152, 195, 171, 252, 49, 198, 239, 48, 25, 39, 27, 63, 223, 79, 219, 89, 1, 31]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [35, 246, 18, 80, 235, 128, 58, 237, 96, 159, 107, 123, 118, 2, 152, 195, 171, 252, 49, 198, 239, 48, 25, 39, 27, 63, 223, 79, 219, 89, 1, 31]);
}
#[test] fn vector_200() {
    let s = Schema::List(Box::new(Schema::ByteVector(32)), 8);
    let input: &[u8] = &[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Bytes(vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]),Value::Bytes(vec![2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2]),Value::Bytes(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [114, 72, 84, 154, 189, 10, 107, 40, 152, 220, 101, 111, 50, 49, 101, 221, 31, 217, 115, 187, 50, 52, 114, 125, 56, 75, 5, 117, 251, 234, 165, 23]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [114, 72, 84, 154, 189, 10, 107, 40, 152, 220, 101, 111, 50, 49, 101, 221, 31, 217, 115, 187, 50, 52, 114, 125, 56, 75, 5, 117, 251, 234, 165, 23]);
}
#[test] fn vector_201() {
    let s = Schema::List(Box::new(Schema::Vector(Box::new(Schema::Uint64), 6)), 3);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 170, 2, 0, 0, 0, 0, 0, 0, 170, 3, 0, 0, 0, 0, 0, 0, 170, 4, 0, 0, 0, 0, 0, 0, 170, 5, 0, 0, 0, 0, 0, 0, 170, 6, 0, 0, 0, 0, 0, 0, 170, 7, 0, 0, 0, 0, 0, 0, 170, 8, 0, 0, 0, 0, 0, 0, 170, 9, 0, 0, 0, 0, 0, 0, 170, 10, 0, 0, 0, 0, 0, 0, 170, 11, 0, 0, 0, 0, 0, 0, 170, 12, 0, 0, 0, 0, 0, 0, 170, 13, 0, 0, 0, 0, 0, 0, 170, 14, 0, 0, 0, 0, 0, 0, 170, 15, 0, 0, 0, 0, 0, 0, 170, 16, 0, 0, 0, 0, 0, 0, 170, 17, 0, 0, 0, 0, 0, 0, 170, 18, 0, 0, 0, 0, 0, 0, 170];
    let expected = Value::Sequence(vec![Value::Sequence(vec![Value::Uint64(12249790986447749121),Value::Uint64(12249790986447749122),Value::Uint64(12249790986447749123),Value::Uint64(12249790986447749124),Value::Uint64(12249790986447749125),Value::Uint64(12249790986447749126)]),Value::Sequence(vec![Value::Uint64(12249790986447749127),Value::Uint64(12249790986447749128),Value::Uint64(12249790986447749129),Value::Uint64(12249790986447749130),Value::Uint64(12249790986447749131),Value::Uint64(12249790986447749132)]),Value::Sequence(vec![Value::Uint64(12249790986447749133),Value::Uint64(12249790986447749134),Value::Uint64(12249790986447749135),Value::Uint64(12249790986447749136),Value::Uint64(12249790986447749137),Value::Uint64(12249790986447749138)])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [194, 194, 54, 160, 109, 101, 200, 48, 214, 209, 40, 47, 41, 180, 39, 225, 148, 79, 159, 206, 103, 245, 75, 165, 140, 32, 251, 26, 142, 82, 41, 244]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [194, 194, 54, 160, 109, 101, 200, 48, 214, 209, 40, 47, 41, 180, 39, 225, 148, 79, 159, 206, 103, 245, 75, 165, 140, 32, 251, 26, 142, 82, 41, 244]);
}
#[test] fn vector_202() {
    let s = Schema::List(Box::new(Schema::Uint64), 12);
    let input: &[u8] = &[17, 17, 17, 17, 17, 17, 17, 17, 34, 34, 34, 34, 34, 34, 34, 34, 51, 51, 51, 51, 51, 51, 51, 51, 68, 68, 68, 68, 68, 68, 68, 68, 85, 85, 85, 85, 85, 85, 85, 85, 102, 102, 102, 102, 102, 102, 102, 102, 119, 119, 119, 119, 119, 119, 119, 119, 136, 136, 136, 136, 136, 136, 136, 136, 153, 153, 153, 153, 153, 153, 153, 153, 170, 170, 170, 170, 170, 170, 170, 170, 187, 187, 187, 187, 187, 187, 187, 187, 204, 204, 204, 204, 204, 204, 204, 204];
    let expected = Value::Sequence(vec![Value::Uint64(1229782938247303441),Value::Uint64(2459565876494606882),Value::Uint64(3689348814741910323),Value::Uint64(4919131752989213764),Value::Uint64(6148914691236517205),Value::Uint64(7378697629483820646),Value::Uint64(8608480567731124087),Value::Uint64(9838263505978427528),Value::Uint64(11068046444225730969),Value::Uint64(12297829382473034410),Value::Uint64(13527612320720337851),Value::Uint64(14757395258967641292)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [105, 33, 21, 100, 50, 55, 38, 21, 74, 231, 199, 17, 125, 129, 172, 151, 158, 16, 249, 144, 3, 197, 248, 65, 211, 200, 200, 163, 69, 144, 204, 207]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [105, 33, 21, 100, 50, 55, 38, 21, 74, 231, 199, 17, 125, 129, 172, 151, 158, 16, 249, 144, 3, 197, 248, 65, 211, 200, 200, 163, 69, 144, 204, 207]);
}
#[test] fn vector_203() {
    let s = Schema::List(Box::new(Schema::Uint64), 8);
    let input: &[u8] = &[17, 17, 17, 17, 17, 17, 17, 17, 34, 34, 34, 34, 34, 34, 34, 34, 51, 51, 51, 51, 51, 51, 51, 51, 68, 68, 68, 68, 68, 68, 68, 68, 85, 85, 85, 85, 85, 85, 85, 85, 102, 102, 102, 102, 102, 102, 102, 102, 119, 119, 119, 119, 119, 119, 119, 119, 136, 136, 136, 136, 136, 136, 136, 136];
    let expected = Value::Sequence(vec![Value::Uint64(1229782938247303441),Value::Uint64(2459565876494606882),Value::Uint64(3689348814741910323),Value::Uint64(4919131752989213764),Value::Uint64(6148914691236517205),Value::Uint64(7378697629483820646),Value::Uint64(8608480567731124087),Value::Uint64(9838263505978427528)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [131, 186, 202, 203, 212, 129, 99, 47, 194, 198, 154, 255, 102, 206, 23, 183, 142, 227, 170, 21, 4, 95, 47, 9, 239, 196, 9, 110, 43, 118, 141, 83]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [131, 186, 202, 203, 212, 129, 99, 47, 194, 198, 154, 255, 102, 206, 23, 183, 142, 227, 170, 21, 4, 95, 47, 9, 239, 196, 9, 110, 43, 118, 141, 83]);
}
#[test] fn vector_204() {
    let s = Schema::List(Box::new(Schema::Uint64), 8);
    let input: &[u8] = &[17, 17, 17, 17, 17, 17, 17, 17, 34, 34, 34, 34, 34, 34, 34, 34, 51, 51, 51, 51, 51, 51, 51, 51, 68, 68, 68, 68, 68, 68, 68, 68, 85, 85, 85, 85, 85, 85, 85, 85, 102, 102, 102, 102, 102, 102, 102, 102, 119, 119, 119, 119, 119, 119, 119, 119];
    let expected = Value::Sequence(vec![Value::Uint64(1229782938247303441),Value::Uint64(2459565876494606882),Value::Uint64(3689348814741910323),Value::Uint64(4919131752989213764),Value::Uint64(6148914691236517205),Value::Uint64(7378697629483820646),Value::Uint64(8608480567731124087)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [159, 2, 164, 113, 137, 141, 185, 207, 26, 251, 49, 33, 26, 125, 5, 67, 235, 61, 3, 207, 95, 188, 113, 201, 27, 68, 246, 53, 147, 61, 252, 74]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [159, 2, 164, 113, 137, 141, 185, 207, 26, 251, 49, 33, 26, 125, 5, 67, 235, 61, 3, 207, 95, 188, 113, 201, 27, 68, 246, 53, 147, 61, 252, 74]);
}
#[test] fn vector_205() {
    let s = Schema::List(Box::new(Schema::List(Box::new(Schema::Uint16), 4)), 4);
    let input: &[u8] = &[12, 0, 0, 0, 16, 0, 0, 0, 16, 0, 0, 0, 1, 0, 2, 0, 3, 0, 4, 0, 5, 0];
    let expected = Value::Sequence(vec![Value::Sequence(vec![Value::Uint16(1),Value::Uint16(2)]),Value::Sequence(vec![]),Value::Sequence(vec![Value::Uint16(3),Value::Uint16(4),Value::Uint16(5)])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [41, 192, 210, 181, 197, 206, 134, 96, 10, 203, 68, 65, 132, 39, 106, 203, 171, 211, 212, 206, 11, 53, 17, 42, 97, 218, 184, 65, 40, 164, 26, 110]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [41, 192, 210, 181, 197, 206, 134, 96, 10, 203, 68, 65, 132, 39, 106, 203, 171, 211, 212, 206, 11, 53, 17, 42, 97, 218, 184, 65, 40, 164, 26, 110]);
}
#[test] fn vector_206() {
    let s = Schema::List(Box::new(Schema::Uint64), 16);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(1),Value::Uint64(2),Value::Uint64(3)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [237, 17, 75, 175, 66, 170, 196, 45, 92, 17, 94, 208, 23, 134, 46, 38, 19, 133, 68, 216, 232, 251, 217, 181, 132, 102, 218, 157, 250, 11, 47, 85]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [237, 17, 75, 175, 66, 170, 196, 45, 92, 17, 94, 208, 23, 134, 46, 38, 19, 133, 68, 216, 232, 251, 217, 181, 132, 102, 218, 157, 250, 11, 47, 85]);
}
#[test] fn vector_207() {
    let s = Schema::List(Box::new(Schema::Uint64), 8);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(1),Value::Uint64(2),Value::Uint64(3)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [126, 10, 222, 204, 234, 139, 23, 240, 124, 61, 21, 49, 164, 20, 208, 177, 242, 85, 67, 213, 221, 213, 25, 96, 76, 227, 13, 90, 248, 59, 24, 89]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [126, 10, 222, 204, 234, 139, 23, 240, 124, 61, 21, 49, 164, 20, 208, 177, 242, 85, 67, 213, 221, 213, 25, 96, 76, 227, 13, 90, 248, 59, 24, 89]);
}
#[test] fn vector_208() {
    let s = Schema::List(Box::new(Schema::Uint64), 16);
    let input: &[u8] = &[];
    let expected = Value::Sequence(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [40, 186, 24, 52, 163, 167, 182, 87, 70, 12, 231, 159, 163, 161, 217, 9, 171, 136, 40, 253, 85, 118, 89, 212, 208, 85, 74, 155, 219, 192, 236, 48]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [40, 186, 24, 52, 163, 167, 182, 87, 70, 12, 231, 159, 163, 161, 217, 9, 171, 136, 40, 253, 85, 118, 89, 212, 208, 85, 74, 155, 219, 192, 236, 48]);
}
#[test] fn vector_209() {
    let s = Schema::List(Box::new(Schema::Uint64), 8);
    let input: &[u8] = &[];
    let expected = Value::Sequence(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [122, 5, 1, 245, 149, 123, 223, 156, 179, 168, 255, 73, 102, 240, 34, 101, 249, 104, 101, 139, 122, 156, 98, 100, 44, 186, 17, 101, 232, 102, 66, 245]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [122, 5, 1, 245, 149, 123, 223, 156, 179, 168, 255, 73, 102, 240, 34, 101, 249, 104, 101, 139, 122, 156, 98, 100, 44, 186, 17, 101, 232, 102, 66, 245]);
}
#[test] fn vector_210() {
    let s = Schema::List(Box::new(Schema::Bool), 8);
    let input: &[u8] = &[1, 0, 1, 1, 0, 0, 0, 1];
    let expected = Value::Sequence(vec![Value::Bool(true),Value::Bool(false),Value::Bool(true),Value::Bool(true),Value::Bool(false),Value::Bool(false),Value::Bool(false),Value::Bool(true)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [76, 161, 60, 185, 107, 242, 51, 30, 200, 227, 221, 148, 98, 109, 24, 14, 122, 23, 201, 156, 65, 23, 224, 166, 253, 45, 225, 225, 17, 251, 232, 6]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [76, 161, 60, 185, 107, 242, 51, 30, 200, 227, 221, 148, 98, 109, 24, 14, 122, 23, 201, 156, 65, 23, 224, 166, 253, 45, 225, 225, 17, 251, 232, 6]);
}
#[test] fn vector_211() {
    let s = Schema::List(Box::new(Schema::Uint64), 4);
    let input: &[u8] = &[];
    let expected = Value::Sequence(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_212() {
    let s = Schema::List(Box::new(Schema::ByteVector(32)), 300);
    let input: &[u8] = &[17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68];
    let expected = Value::Sequence(vec![Value::Bytes(vec![17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17]),Value::Bytes(vec![34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34]),Value::Bytes(vec![51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51]),Value::Bytes(vec![68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [140, 196, 141, 116, 231, 216, 112, 148, 168, 248, 135, 57, 30, 46, 24, 8, 247, 113, 209, 153, 130, 71, 74, 157, 252, 21, 178, 218, 209, 31, 132, 66]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [140, 196, 141, 116, 231, 216, 112, 148, 168, 248, 135, 57, 30, 46, 24, 8, 247, 113, 209, 153, 130, 71, 74, 157, 252, 21, 178, 218, 209, 31, 132, 66]);
}
#[test] fn vector_213() {
    let s = Schema::List(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Uint32])), 5);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Sequence(vec![Value::Uint64(1),Value::Uint32(2)]),Value::Sequence(vec![Value::Uint64(3),Value::Uint32(4)]),Value::Sequence(vec![Value::Uint64(5),Value::Uint32(6)])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [36, 134, 97, 238, 164, 32, 140, 160, 105, 135, 22, 54, 126, 213, 127, 244, 129, 230, 241, 52, 201, 26, 119, 128, 183, 190, 2, 244, 219, 9, 76, 218]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [36, 134, 97, 238, 164, 32, 140, 160, 105, 135, 22, 54, 126, 213, 127, 244, 129, 230, 241, 52, 201, 26, 119, 128, 183, 190, 2, 244, 219, 9, 76, 218]);
}
#[test] fn vector_214() {
    let s = Schema::List(Box::new(Schema::Uint32), 16);
    let input: &[u8] = &[];
    let expected = Value::Sequence(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [122, 5, 1, 245, 149, 123, 223, 156, 179, 168, 255, 73, 102, 240, 34, 101, 249, 104, 101, 139, 122, 156, 98, 100, 44, 186, 17, 101, 232, 102, 66, 245]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [122, 5, 1, 245, 149, 123, 223, 156, 179, 168, 255, 73, 102, 240, 34, 101, 249, 104, 101, 139, 122, 156, 98, 100, 44, 186, 17, 101, 232, 102, 66, 245]);
}
#[test] fn vector_215() {
    let s = Schema::List(Box::new(Schema::Uint32), 16);
    let input: &[u8] = &[42, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint32(42)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [206, 143, 227, 1, 222, 40, 12, 90, 115, 100, 131, 108, 242, 152, 194, 133, 234, 71, 238, 246, 236, 59, 72, 242, 44, 67, 254, 41, 187, 160, 42, 195]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [206, 143, 227, 1, 222, 40, 12, 90, 115, 100, 131, 108, 242, 152, 194, 133, 234, 71, 238, 246, 236, 59, 72, 242, 44, 67, 254, 41, 187, 160, 42, 195]);
}
#[test] fn vector_216() {
    let s = Schema::List(Box::new(Schema::Uint32), 16);
    let input: &[u8] = &[0, 0, 0, 0, 100, 0, 0, 0, 255, 255, 255, 255];
    let expected = Value::Sequence(vec![Value::Uint32(0),Value::Uint32(100),Value::Uint32(4294967295)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [65, 115, 80, 2, 133, 38, 161, 16, 201, 112, 172, 223, 189, 204, 124, 149, 163, 115, 89, 100, 217, 195, 80, 16, 154, 38, 255, 59, 36, 131, 126, 251]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [65, 115, 80, 2, 133, 38, 161, 16, 201, 112, 172, 223, 189, 204, 124, 149, 163, 115, 89, 100, 217, 195, 80, 16, 154, 38, 255, 59, 36, 131, 126, 251]);
}
#[test] fn vector_217() {
    let s = Schema::List(Box::new(Schema::Uint64), 32);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(1),Value::Uint64(2),Value::Uint64(3)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [234, 197, 65, 237, 117, 173, 213, 150, 243, 78, 125, 73, 31, 81, 35, 151, 173, 120, 231, 49, 38, 219, 48, 80, 90, 198, 17, 234, 126, 236, 160, 156]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [234, 197, 65, 237, 117, 173, 213, 150, 243, 78, 125, 73, 31, 81, 35, 151, 173, 120, 231, 49, 38, 219, 48, 80, 90, 198, 17, 234, 126, 236, 160, 156]);
}
#[test] fn vector_218() {
    let s = Schema::List(Box::new(Schema::Uint64), 16);
    let input: &[u8] = &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255];
    let expected = Value::Sequence(vec![Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [107, 167, 55, 219, 138, 88, 243, 49, 219, 96, 13, 91, 71, 7, 220, 57, 118, 2, 214, 125, 126, 242, 58, 179, 23, 120, 224, 83, 52, 41, 45, 102]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [107, 167, 55, 219, 138, 88, 243, 49, 219, 96, 13, 91, 71, 7, 220, 57, 118, 2, 214, 125, 126, 242, 58, 179, 23, 120, 224, 83, 52, 41, 45, 102]);
}
#[test] fn vector_219() {
    let s = Schema::List(Box::new(Schema::Uint8), 1024);
    let input: &[u8] = &[170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187];
    let expected = Value::Sequence(vec![Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [224, 220, 151, 33, 251, 153, 49, 78, 221, 147, 99, 188, 62, 81, 82, 206, 128, 56, 135, 133, 19, 161, 84, 172, 98, 243, 37, 60, 60, 239, 177, 245]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [224, 220, 151, 33, 251, 153, 49, 78, 221, 147, 99, 188, 62, 81, 82, 206, 128, 56, 135, 133, 19, 161, 84, 172, 98, 243, 37, 60, 60, 239, 177, 245]);
}
#[test] fn vector_220() {
    let s = Schema::List(Box::new(Schema::ByteList(8)), 5);
    let input: &[u8] = &[20, 0, 0, 0, 21, 0, 0, 0, 23, 0, 0, 0, 26, 0, 0, 0, 30, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 11, 11, 11, 11, 11, 11, 11];
    let expected = Value::Sequence(vec![Value::Bytes(vec![1]),Value::Bytes(vec![2, 3]),Value::Bytes(vec![4, 5, 6]),Value::Bytes(vec![7, 8, 9, 10]),Value::Bytes(vec![11, 11, 11, 11, 11, 11, 11, 11])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [193, 158, 59, 131, 160, 187, 172, 180, 93, 254, 246, 200, 220, 171, 82, 59, 34, 7, 102, 7, 92, 78, 116, 237, 215, 16, 223, 230, 177, 17, 193, 22]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [193, 158, 59, 131, 160, 187, 172, 180, 93, 254, 246, 200, 220, 171, 82, 59, 34, 7, 102, 7, 92, 78, 116, 237, 215, 16, 223, 230, 177, 17, 193, 22]);
}
#[test] fn vector_221() {
    let s = Schema::List(Box::new(Schema::ByteList(8)), 5);
    let input: &[u8] = &[];
    let expected = Value::Sequence(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [232, 229, 39, 232, 79, 102, 97, 99, 169, 14, 249, 0, 224, 19, 245, 107, 10, 77, 2, 1, 72, 178, 34, 64, 87, 183, 25, 243, 81, 176, 3, 166]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [232, 229, 39, 232, 79, 102, 97, 99, 169, 14, 249, 0, 224, 19, 245, 107, 10, 77, 2, 1, 72, 178, 34, 64, 87, 183, 25, 243, 81, 176, 3, 166]);
}
#[test] fn vector_222() {
    let s = Schema::List(Box::new(Schema::ByteList(8)), 5);
    let input: &[u8] = &[12, 0, 0, 0, 14, 0, 0, 0, 14, 0, 0, 0, 170, 187, 204, 221, 238];
    let expected = Value::Sequence(vec![Value::Bytes(vec![170, 187]),Value::Bytes(vec![]),Value::Bytes(vec![204, 221, 238])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [212, 183, 70, 226, 16, 177, 86, 190, 181, 217, 72, 180, 171, 90, 26, 156, 26, 38, 74, 202, 212, 212, 43, 239, 52, 253, 221, 108, 154, 247, 120, 197]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [212, 183, 70, 226, 16, 177, 86, 190, 181, 217, 72, 180, 171, 90, 26, 156, 26, 38, 74, 202, 212, 212, 43, 239, 52, 253, 221, 108, 154, 247, 120, 197]);
}
#[test] fn vector_223() {
    let s = Schema::List(Box::new(Schema::ByteList(8)), 5);
    let input: &[u8] = &[4, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Bytes(vec![])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [240, 137, 68, 52, 98, 239, 41, 12, 80, 91, 116, 137, 51, 174, 83, 249, 180, 242, 5, 96, 198, 1, 193, 117, 91, 64, 30, 111, 139, 158, 68, 152]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [240, 137, 68, 52, 98, 239, 41, 12, 80, 91, 116, 137, 51, 174, 83, 249, 180, 242, 5, 96, 198, 1, 193, 117, 91, 64, 30, 111, 139, 158, 68, 152]);
}
#[test] fn vector_224() {
    let s = Schema::List(Box::new(Schema::ByteList(8)), 5);
    let input: &[u8] = &[12, 0, 0, 0, 13, 0, 0, 0, 17, 0, 0, 0, 170, 187, 204, 221, 238, 17, 34];
    let expected = Value::Sequence(vec![Value::Bytes(vec![170]),Value::Bytes(vec![187, 204, 221, 238]),Value::Bytes(vec![17, 34])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [165, 135, 18, 41, 87, 181, 15, 200, 14, 225, 49, 177, 123, 207, 126, 219, 215, 161, 62, 92, 159, 118, 91, 32, 100, 174, 183, 35, 3, 187, 178, 230]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [165, 135, 18, 41, 87, 181, 15, 200, 14, 225, 49, 177, 123, 207, 126, 219, 215, 161, 62, 92, 159, 118, 91, 32, 100, 174, 183, 35, 3, 187, 178, 230]);
}
#[test] fn vector_225() {
    let s = Schema::List(Box::new(Schema::List(Box::new(Schema::ByteList(8)), 4)), 3);
    let input: &[u8] = &[12, 0, 0, 0, 18, 0, 0, 0, 18, 0, 0, 0, 4, 0, 0, 0, 170, 187, 8, 0, 0, 0, 9, 0, 0, 0, 204, 221, 238, 255];
    let expected = Value::Sequence(vec![Value::Sequence(vec![Value::Bytes(vec![170, 187])]),Value::Sequence(vec![]),Value::Sequence(vec![Value::Bytes(vec![204]),Value::Bytes(vec![221, 238, 255])])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [207, 94, 154, 237, 234, 40, 66, 91, 42, 2, 47, 5, 52, 100, 134, 55, 155, 86, 53, 245, 56, 196, 220, 231, 41, 119, 29, 100, 191, 25, 66, 128]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [207, 94, 154, 237, 234, 40, 66, 91, 42, 2, 47, 5, 52, 100, 134, 55, 155, 86, 53, 245, 56, 196, 220, 231, 41, 119, 29, 100, 191, 25, 66, 128]);
}
#[test] fn vector_226() {
    let s = Schema::List(Box::new(Schema::Container(vec![Schema::Uint32,Schema::ByteList(8)])), 4);
    let input: &[u8] = &[16, 0, 0, 0, 25, 0, 0, 0, 33, 0, 0, 0, 44, 0, 0, 0, 1, 0, 0, 0, 8, 0, 0, 0, 161, 3, 2, 1, 0, 8, 0, 0, 0, 255, 255, 255, 255, 8, 0, 0, 0, 177, 178, 179, 7, 0, 0, 0, 8, 0, 0, 0, 193, 193, 193, 193, 193, 193, 193, 193];
    let expected = Value::Sequence(vec![Value::Sequence(vec![Value::Uint32(1),Value::Bytes(vec![161])]),Value::Sequence(vec![Value::Uint32(66051),Value::Bytes(vec![])]),Value::Sequence(vec![Value::Uint32(4294967295),Value::Bytes(vec![177, 178, 179])]),Value::Sequence(vec![Value::Uint32(7),Value::Bytes(vec![193, 193, 193, 193, 193, 193, 193, 193])])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [85, 91, 9, 174, 115, 213, 192, 174, 101, 139, 252, 110, 229, 89, 72, 134, 25, 213, 130, 70, 146, 89, 11, 249, 217, 225, 226, 143, 97, 160, 98, 52]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [85, 91, 9, 174, 115, 213, 192, 174, 101, 139, 252, 110, 229, 89, 72, 134, 25, 213, 130, 70, 146, 89, 11, 249, 217, 225, 226, 143, 97, 160, 98, 52]);
}
#[test] fn vector_227() {
    let s = Schema::List(Box::new(Schema::ByteList(8)), 64);
    let input: &[u8] = &[0, 1, 0, 0, 1, 1, 0, 0, 2, 1, 0, 0, 3, 1, 0, 0, 4, 1, 0, 0, 5, 1, 0, 0, 6, 1, 0, 0, 7, 1, 0, 0, 8, 1, 0, 0, 9, 1, 0, 0, 10, 1, 0, 0, 11, 1, 0, 0, 12, 1, 0, 0, 13, 1, 0, 0, 14, 1, 0, 0, 15, 1, 0, 0, 16, 1, 0, 0, 17, 1, 0, 0, 18, 1, 0, 0, 19, 1, 0, 0, 20, 1, 0, 0, 21, 1, 0, 0, 22, 1, 0, 0, 23, 1, 0, 0, 24, 1, 0, 0, 25, 1, 0, 0, 26, 1, 0, 0, 27, 1, 0, 0, 28, 1, 0, 0, 29, 1, 0, 0, 30, 1, 0, 0, 31, 1, 0, 0, 32, 1, 0, 0, 33, 1, 0, 0, 34, 1, 0, 0, 35, 1, 0, 0, 36, 1, 0, 0, 37, 1, 0, 0, 38, 1, 0, 0, 39, 1, 0, 0, 40, 1, 0, 0, 41, 1, 0, 0, 42, 1, 0, 0, 43, 1, 0, 0, 44, 1, 0, 0, 45, 1, 0, 0, 46, 1, 0, 0, 47, 1, 0, 0, 48, 1, 0, 0, 49, 1, 0, 0, 50, 1, 0, 0, 51, 1, 0, 0, 52, 1, 0, 0, 53, 1, 0, 0, 54, 1, 0, 0, 55, 1, 0, 0, 56, 1, 0, 0, 57, 1, 0, 0, 58, 1, 0, 0, 59, 1, 0, 0, 60, 1, 0, 0, 61, 1, 0, 0, 62, 1, 0, 0, 63, 1, 0, 0, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223];
    let expected = Value::Sequence(vec![Value::Bytes(vec![160]),Value::Bytes(vec![161]),Value::Bytes(vec![162]),Value::Bytes(vec![163]),Value::Bytes(vec![164]),Value::Bytes(vec![165]),Value::Bytes(vec![166]),Value::Bytes(vec![167]),Value::Bytes(vec![168]),Value::Bytes(vec![169]),Value::Bytes(vec![170]),Value::Bytes(vec![171]),Value::Bytes(vec![172]),Value::Bytes(vec![173]),Value::Bytes(vec![174]),Value::Bytes(vec![175]),Value::Bytes(vec![176]),Value::Bytes(vec![177]),Value::Bytes(vec![178]),Value::Bytes(vec![179]),Value::Bytes(vec![180]),Value::Bytes(vec![181]),Value::Bytes(vec![182]),Value::Bytes(vec![183]),Value::Bytes(vec![184]),Value::Bytes(vec![185]),Value::Bytes(vec![186]),Value::Bytes(vec![187]),Value::Bytes(vec![188]),Value::Bytes(vec![189]),Value::Bytes(vec![190]),Value::Bytes(vec![191]),Value::Bytes(vec![192]),Value::Bytes(vec![193]),Value::Bytes(vec![194]),Value::Bytes(vec![195]),Value::Bytes(vec![196]),Value::Bytes(vec![197]),Value::Bytes(vec![198]),Value::Bytes(vec![199]),Value::Bytes(vec![200]),Value::Bytes(vec![201]),Value::Bytes(vec![202]),Value::Bytes(vec![203]),Value::Bytes(vec![204]),Value::Bytes(vec![205]),Value::Bytes(vec![206]),Value::Bytes(vec![207]),Value::Bytes(vec![208]),Value::Bytes(vec![209]),Value::Bytes(vec![210]),Value::Bytes(vec![211]),Value::Bytes(vec![212]),Value::Bytes(vec![213]),Value::Bytes(vec![214]),Value::Bytes(vec![215]),Value::Bytes(vec![216]),Value::Bytes(vec![217]),Value::Bytes(vec![218]),Value::Bytes(vec![219]),Value::Bytes(vec![220]),Value::Bytes(vec![221]),Value::Bytes(vec![222]),Value::Bytes(vec![223])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [199, 48, 94, 31, 77, 214, 108, 241, 221, 246, 7, 108, 128, 18, 18, 55, 4, 124, 28, 38, 160, 82, 80, 67, 86, 123, 62, 59, 4, 115, 67, 211]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [199, 48, 94, 31, 77, 214, 108, 241, 221, 246, 7, 108, 128, 18, 18, 55, 4, 124, 28, 38, 160, 82, 80, 67, 86, 123, 62, 59, 4, 115, 67, 211]);
}
#[test] fn vector_228() {
    let s = Schema::List(Box::new(Schema::Uint64), 0);
    let input: &[u8] = &[];
    let expected = Value::Sequence(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_229() {
    let s = Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![]);
    let input: &[u8] = &[];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_230() {
    let s = Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![]);
    let input: &[u8] = &[0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_231() {
    let s = Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![]);
    let input: &[u8] = &[43, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_232() {
    let s = Schema::Progressive(Box::new(Schema::BitList(4)), vec![]);
    let input: &[u8] = &[47];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_233() {
    let s = Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![]);
    let input: &[u8] = &[1];
    let expected = Value::Bits(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_234() {
    let s = Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![]);
    let input: &[u8] = &[45, 3];
    let expected = Value::Bits(vec![true,false,true,true,false,true,false,false,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [81, 239, 209, 234, 148, 154, 201, 6, 190, 212, 180, 49, 102, 137, 249, 82, 78, 93, 212, 78, 136, 107, 139, 240, 146, 7, 234, 44, 3, 235, 175, 73]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [81, 239, 209, 234, 148, 154, 201, 6, 190, 212, 180, 49, 102, 137, 249, 82, 78, 93, 212, 78, 136, 107, 139, 240, 146, 7, 234, 44, 3, 235, 175, 73]);
}
#[test] fn vector_235() {
    let s = Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![]);
    let input: &[u8] = &[1];
    let expected = Value::Bits(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_236() {
    let s = Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![]);
    let input: &[u8] = &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 1];
    let expected = Value::Bits(vec![true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [179, 50, 116, 6, 133, 79, 250, 185, 106, 245, 152, 50, 223, 163, 246, 144, 247, 44, 79, 137, 142, 47, 253, 78, 243, 233, 12, 194, 251, 135, 107, 67]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [179, 50, 116, 6, 133, 79, 250, 185, 106, 245, 152, 50, 223, 163, 246, 144, 247, 44, 79, 137, 142, 47, 253, 78, 243, 233, 12, 194, 251, 135, 107, 67]);
}
#[test] fn vector_237() {
    let s = Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![]);
    let input: &[u8] = &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 3];
    let expected = Value::Bits(vec![true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [190, 112, 124, 55, 90, 73, 67, 31, 219, 6, 192, 15, 122, 77, 204, 146, 0, 213, 97, 62, 160, 41, 153, 220, 94, 8, 25, 19, 23, 27, 184, 208]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [190, 112, 124, 55, 90, 73, 67, 31, 219, 6, 192, 15, 122, 77, 204, 146, 0, 213, 97, 62, 160, 41, 153, 220, 94, 8, 25, 19, 23, 27, 184, 208]);
}
#[test] fn vector_238() {
    let s = Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![]);
    let input: &[u8] = &[13];
    let expected = Value::Bits(vec![true,false,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [69, 25, 35, 128, 232, 58, 75, 158, 233, 57, 172, 56, 54, 166, 220, 204, 81, 211, 69, 29, 184, 136, 109, 83, 102, 130, 100, 234, 46, 44, 184, 119]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [69, 25, 35, 128, 232, 58, 75, 158, 233, 57, 172, 56, 54, 166, 220, 204, 81, 211, 69, 29, 184, 136, 109, 83, 102, 130, 100, 234, 46, 44, 184, 119]);
}
#[test] fn vector_239() {
    let s = Schema::Progressive(Box::new(Schema::BitList(4)), vec![]);
    let input: &[u8] = &[31];
    let expected = Value::Bits(vec![true,true,true,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [192, 37, 125, 252, 170, 233, 125, 145, 169, 63, 245, 65, 177, 88, 190, 13, 85, 50, 180, 31, 154, 228, 6, 249, 79, 207, 81, 182, 168, 54, 26, 84]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [192, 37, 125, 252, 170, 233, 125, 145, 169, 63, 245, 65, 177, 88, 190, 13, 85, 50, 180, 31, 154, 228, 6, 249, 79, 207, 81, 182, 168, 54, 26, 84]);
}
#[test] fn vector_240() {
    let s = Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![]);
    let input: &[u8] = &[219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 1];
    let expected = Value::Bits(vec![true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [212, 96, 104, 205, 231, 242, 45, 63, 183, 82, 37, 8, 144, 139, 217, 176, 173, 81, 109, 249, 212, 24, 239, 64, 70, 41, 82, 72, 159, 2, 9, 119]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [212, 96, 104, 205, 231, 242, 45, 63, 183, 82, 37, 8, 144, 139, 217, 176, 173, 81, 109, 249, 212, 24, 239, 64, 70, 41, 82, 72, 159, 2, 9, 119]);
}
#[test] fn vector_241() {
    let s = Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![]);
    let input: &[u8] = &[219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 1];
    let expected = Value::Bits(vec![true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 203, 213, 247, 126, 203, 252, 213, 163, 140, 81, 255, 72, 45, 56, 81, 190, 35, 154, 0, 71, 112, 175, 108, 111, 107, 104, 46, 116, 238, 199, 92]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 203, 213, 247, 126, 203, 252, 213, 163, 140, 81, 255, 72, 45, 56, 81, 190, 35, 154, 0, 71, 112, 175, 108, 111, 107, 104, 46, 116, 238, 199, 92]);
}
#[test] fn vector_242() {
    let s = Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![]);
    let input: &[u8] = &[219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 3];
    let expected = Value::Bits(vec![true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [251, 191, 116, 17, 192, 112, 98, 205, 155, 127, 146, 13, 36, 188, 41, 169, 39, 101, 153, 19, 81, 140, 121, 174, 122, 131, 5, 79, 251, 148, 166, 102]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [251, 191, 116, 17, 192, 112, 98, 205, 155, 127, 146, 13, 36, 188, 41, 169, 39, 101, 153, 19, 81, 140, 121, 174, 122, 131, 5, 79, 251, 148, 166, 102]);
}
#[test] fn vector_243() {
    let s = Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![]);
    let input: &[u8] = &[219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 182, 109, 219, 2];
    let expected = Value::Bits(vec![true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false,true,true,false]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [122, 80, 84, 87, 136, 15, 160, 184, 29, 189, 209, 120, 97, 137, 69, 21, 135, 103, 201, 174, 195, 11, 203, 12, 242, 14, 81, 158, 151, 25, 154, 160]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [122, 80, 84, 87, 136, 15, 160, 184, 29, 189, 209, 120, 97, 137, 69, 21, 135, 103, 201, 174, 195, 11, 203, 12, 242, 14, 81, 158, 151, 25, 154, 160]);
}
#[test] fn vector_244() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Bool,Schema::Uint64])), vec![true,true,true]);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_245() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Uint64])), vec![true,false,true]);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 1, 2, 0, 0, 0, 0, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_246() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::List(Box::new(Schema::Uint16), 4),Schema::Uint64])), vec![false,true,true]);
    let input: &[u8] = &[7, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 1, 0, 2, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_247() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Bool,Schema::Uint64])), vec![true,true,true]);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 1];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_248() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::List(Box::new(Schema::Uint16), 4),Schema::List(Box::new(Schema::Uint16), 4)])), vec![true,false,true,true]);
    let input: &[u8] = &[7, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 20, 0, 0, 0, 1, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_249() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::List(Box::new(Schema::Uint16), 4),Schema::List(Box::new(Schema::Uint16), 4)])), vec![true,false,true,true]);
    let input: &[u8] = &[7, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 12, 0, 0, 0, 1, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_250() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Bool,Schema::Uint8])), vec![true,true,false,true]);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 9];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_251() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Bool])), vec![true,true]);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 1, 2, 0, 0, 0, 0, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_252() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::List(Box::new(Schema::Uint16), 4)])), vec![true,false,true]);
    let input: &[u8] = &[7, 0, 0, 0, 0, 0, 0, 0, 13, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_253() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::List(Box::new(Schema::Uint16), 4)])), vec![true,false,true]);
    let input: &[u8] = &[7, 0, 0, 0, 0, 0, 0, 0, 11, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_254() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true]);
    let input: &[u8] = &[52, 18, 86, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_255() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true]);
    let input: &[u8] = &[52];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_256() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Bool,Schema::ByteList(1)])), vec![true,true]);
    let input: &[u8] = &[2, 0, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_257() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true])),(127, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true]))])])), vec![true,false,true]);
    let input: &[u8] = &[7, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 1, 52, 18, 66];
    let expected = Value::Sequence(vec![Value::Uint64(7),Value::CompatibleSelected(1, Box::new(Value::Sequence(vec![Value::Uint16(4660),Value::Uint8(66)])))]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [225, 182, 48, 33, 91, 137, 197, 94, 20, 18, 140, 36, 148, 100, 203, 95, 194, 134, 0, 181, 234, 16, 185, 108, 222, 72, 248, 168, 159, 209, 101, 176]);
}
#[test] fn vector_258() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![])])), vec![true,false,true]);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 1];
    let expected = Value::Sequence(vec![Value::Uint64(0),Value::Bits(vec![])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [139, 201, 142, 187, 146, 35, 202, 0, 72, 91, 209, 54, 88, 12, 70, 220, 42, 175, 157, 123, 97, 13, 176, 149, 212, 10, 72, 211, 20, 60, 100, 42]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [139, 201, 142, 187, 146, 35, 202, 0, 72, 91, 209, 54, 88, 12, 70, 220, 42, 175, 157, 123, 97, 13, 176, 149, 212, 10, 72, 211, 20, 60, 100, 42]);
}
#[test] fn vector_259() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint8,Schema::List(Box::new(Schema::Uint16), 4)])), vec![false,true,false,true]);
    let input: &[u8] = &[7, 5, 0, 0, 0, 1, 0, 2, 0];
    let expected = Value::Sequence(vec![Value::Uint8(7),Value::Sequence(vec![Value::Uint16(1),Value::Uint16(2)])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [99, 85, 88, 215, 133, 50, 56, 10, 153, 218, 14, 229, 114, 169, 59, 53, 55, 216, 89, 122, 230, 213, 93, 201, 160, 149, 155, 133, 68, 254, 150, 147]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [99, 85, 88, 215, 133, 50, 56, 10, 153, 218, 14, 229, 114, 169, 59, 53, 55, 216, 89, 122, 230, 213, 93, 201, 160, 149, 155, 133, 68, 254, 150, 147]);
}
#[test] fn vector_260() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint8,Schema::List(Box::new(Schema::Uint16), 4)])), vec![true,false,true]);
    let input: &[u8] = &[7, 5, 0, 0, 0, 1, 0, 2, 0];
    let expected = Value::Sequence(vec![Value::Uint8(7),Value::Sequence(vec![Value::Uint16(1),Value::Uint16(2)])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [171, 198, 26, 199, 97, 65, 80, 170, 171, 50, 213, 168, 239, 27, 113, 186, 166, 10, 61, 127, 72, 165, 110, 51, 89, 154, 221, 0, 79, 186, 160, 234]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [171, 198, 26, 199, 97, 65, 80, 170, 171, 50, 213, 168, 239, 27, 113, 186, 166, 10, 61, 127, 72, 165, 110, 51, 89, 154, 221, 0, 79, 186, 160, 234]);
}
#[test] fn vector_261() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::List(Box::new(Schema::Uint16), 4)])), vec![true,false,true]);
    let input: &[u8] = &[7, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 1, 0, 2, 0];
    let expected = Value::Sequence(vec![Value::Uint64(7),Value::Sequence(vec![Value::Uint16(1),Value::Uint16(2)])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [171, 198, 26, 199, 97, 65, 80, 170, 171, 50, 213, 168, 239, 27, 113, 186, 166, 10, 61, 127, 72, 165, 110, 51, 89, 154, 221, 0, 79, 186, 160, 234]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [171, 198, 26, 199, 97, 65, 80, 170, 171, 50, 213, 168, 239, 27, 113, 186, 166, 10, 61, 127, 72, 165, 110, 51, 89, 154, 221, 0, 79, 186, 160, 234]);
}
#[test] fn vector_262() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,true]);
    let input: &[u8] = &[52, 18, 86];
    let expected = Value::Sequence(vec![Value::Uint16(4660),Value::Uint8(86)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [76, 237, 80, 235, 112, 247, 84, 112, 0, 34, 123, 2, 110, 135, 92, 135, 223, 228, 212, 218, 163, 190, 63, 48, 143, 87, 2, 104, 197, 165, 93, 199]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [76, 237, 80, 235, 112, 247, 84, 112, 0, 34, 123, 2, 110, 135, 92, 135, 223, 228, 212, 218, 163, 190, 63, 48, 143, 87, 2, 104, 197, 165, 93, 199]);
}
#[test] fn vector_263() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::List(Box::new(Schema::Uint16), 4)])), vec![true,false,true]);
    let input: &[u8] = &[7, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(7),Value::Sequence(vec![])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [161, 230, 183, 62, 73, 27, 37, 12, 65, 50, 139, 191, 243, 248, 188, 49, 211, 180, 79, 61, 208, 108, 190, 211, 90, 195, 112, 162, 227, 134, 246, 157]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [161, 230, 183, 62, 73, 27, 37, 12, 65, 50, 139, 191, 243, 248, 188, 49, 211, 180, 79, 61, 208, 108, 190, 211, 90, 195, 112, 162, 227, 134, 246, 157]);
}
#[test] fn vector_264() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true]);
    let input: &[u8] = &[52, 18, 86];
    let expected = Value::Sequence(vec![Value::Uint16(4660),Value::Uint8(86)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [94, 189, 3, 130, 21, 214, 198, 134, 139, 239, 190, 23, 47, 251, 148, 66, 178, 245, 173, 226, 118, 189, 150, 235, 48, 76, 29, 163, 141, 239, 248, 35]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [94, 189, 3, 130, 21, 214, 198, 134, 139, 239, 190, 23, 47, 251, 148, 66, 178, 245, 173, 226, 118, 189, 150, 235, 48, 76, 29, 163, 141, 239, 248, 35]);
}
#[test] fn vector_265() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true]);
    let input: &[u8] = &[52, 18, 86];
    let expected = Value::Sequence(vec![Value::Uint16(4660),Value::Uint8(86)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [68, 221, 1, 89, 63, 255, 79, 11, 234, 49, 123, 98, 169, 231, 13, 32, 240, 99, 231, 65, 63, 51, 21, 152, 214, 129, 217, 230, 69, 250, 142, 174]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [68, 221, 1, 89, 63, 255, 79, 11, 234, 49, 123, 98, 169, 231, 13, 32, 240, 99, 231, 65, 63, 51, 21, 152, 214, 129, 217, 230, 69, 250, 142, 174]);
}
#[test] fn vector_266() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint8,Schema::Uint16,Schema::Uint32])), vec![true,false,false,true,false,true]);
    let input: &[u8] = &[1, 3, 2, 7, 6, 5, 4];
    let expected = Value::Sequence(vec![Value::Uint8(1),Value::Uint16(515),Value::Uint32(67438087)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [76, 88, 25, 52, 33, 103, 81, 210, 236, 41, 234, 91, 186, 242, 56, 167, 138, 232, 194, 64, 197, 148, 175, 168, 102, 43, 68, 158, 181, 28, 212, 85]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [76, 88, 25, 52, 33, 103, 81, 210, 236, 41, 234, 91, 186, 242, 56, 167, 138, 232, 194, 64, 197, 148, 175, 168, 102, 43, 68, 158, 181, 28, 212, 85]);
}
#[test] fn vector_267() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint8,Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])])), vec![true,false,true]);
    let input: &[u8] = &[1, 3, 2, 4];
    let expected = Value::Sequence(vec![Value::Uint8(1),Value::Sequence(vec![Value::Uint16(515),Value::Uint8(4)])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [204, 244, 84, 172, 136, 176, 231, 2, 33, 196, 69, 141, 45, 247, 245, 63, 245, 71, 234, 207, 216, 209, 91, 0, 163, 7, 123, 214, 17, 183, 246, 161]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [204, 244, 84, 172, 136, 176, 231, 2, 33, 196, 69, 141, 45, 247, 245, 63, 245, 71, 234, 207, 216, 209, 91, 0, 163, 7, 123, 214, 17, 183, 246, 161]);
}
#[test] fn vector_268() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]),Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![])])), vec![true,true,true]);
    let input: &[u8] = &[7, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 40, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 13];
    let expected = Value::Sequence(vec![Value::Uint64(7),Value::Sequence(vec![Value::Uint64(1),Value::Uint64(2),Value::Uint64(3)]),Value::Bits(vec![true,false,true])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [12, 98, 31, 5, 121, 23, 67, 194, 99, 190, 90, 113, 124, 69, 222, 200, 27, 76, 23, 93, 25, 87, 46, 76, 202, 13, 89, 51, 247, 4, 79, 14]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [12, 98, 31, 5, 121, 23, 67, 194, 99, 190, 90, 113, 124, 69, 222, 200, 27, 76, 23, 93, 25, 87, 46, 76, 202, 13, 89, 51, 247, 4, 79, 14]);
}
#[test] fn vector_269() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16])), vec![true]);
    let input: &[u8] = &[239, 190];
    let expected = Value::Sequence(vec![Value::Uint16(48879)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [168, 143, 8, 62, 120, 106, 156, 85, 191, 70, 110, 73, 84, 196, 226, 91, 49, 18, 202, 213, 165, 162, 248, 82, 72, 211, 168, 141, 66, 185, 252, 88]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [168, 143, 8, 62, 120, 106, 156, 85, 191, 70, 110, 73, 84, 196, 226, 91, 49, 18, 202, 213, 165, 162, 248, 82, 72, 211, 168, 141, 66, 185, 252, 88]);
}
#[test] fn vector_270() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint32])), vec![false,false,true]);
    let input: &[u8] = &[68, 51, 34, 17];
    let expected = Value::Sequence(vec![Value::Uint32(287454020)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [238, 65, 124, 139, 94, 122, 48, 81, 148, 94, 69, 78, 224, 159, 195, 227, 179, 42, 38, 53, 35, 50, 162, 214, 105, 168, 145, 43, 207, 67, 131, 210]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [238, 65, 124, 139, 94, 122, 48, 81, 148, 94, 69, 78, 224, 159, 195, 227, 179, 42, 38, 53, 35, 50, 162, 214, 105, 168, 145, 43, 207, 67, 131, 210]);
}
#[test] fn vector_271() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint8])), vec![false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,true]);
    let input: &[u8] = &[171];
    let expected = Value::Sequence(vec![Value::Uint8(171)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [27, 249, 53, 227, 117, 180, 235, 241, 81, 111, 224, 218, 227, 230, 217, 89, 22, 143, 215, 79, 71, 11, 105, 75, 6, 78, 45, 80, 68, 145, 251, 160]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [27, 249, 53, 227, 117, 180, 235, 241, 81, 111, 224, 218, 227, 230, 217, 89, 22, 143, 215, 79, 71, 11, 105, 75, 6, 78, 45, 80, 68, 145, 251, 160]);
}
#[test] fn vector_272() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64])), vec![true,true,true,true,true,true,true,true,false,false,false,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,false,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true,true]);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 11, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 13, 0, 0, 0, 0, 0, 0, 0, 14, 0, 0, 0, 0, 0, 0, 0, 15, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 17, 0, 0, 0, 0, 0, 0, 0, 18, 0, 0, 0, 0, 0, 0, 0, 19, 0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0, 0, 0, 0, 0, 21, 0, 0, 0, 0, 0, 0, 0, 22, 0, 0, 0, 0, 0, 0, 0, 23, 0, 0, 0, 0, 0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 25, 0, 0, 0, 0, 0, 0, 0, 26, 0, 0, 0, 0, 0, 0, 0, 27, 0, 0, 0, 0, 0, 0, 0, 29, 0, 0, 0, 0, 0, 0, 0, 30, 0, 0, 0, 0, 0, 0, 0, 31, 0, 0, 0, 0, 0, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 33, 0, 0, 0, 0, 0, 0, 0, 34, 0, 0, 0, 0, 0, 0, 0, 35, 0, 0, 0, 0, 0, 0, 0, 36, 0, 0, 0, 0, 0, 0, 0, 37, 0, 0, 0, 0, 0, 0, 0, 38, 0, 0, 0, 0, 0, 0, 0, 39, 0, 0, 0, 0, 0, 0, 0, 40, 0, 0, 0, 0, 0, 0, 0, 41, 0, 0, 0, 0, 0, 0, 0, 42, 0, 0, 0, 0, 0, 0, 0, 43, 0, 0, 0, 0, 0, 0, 0, 44, 0, 0, 0, 0, 0, 0, 0, 45, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(0),Value::Uint64(1),Value::Uint64(2),Value::Uint64(3),Value::Uint64(4),Value::Uint64(5),Value::Uint64(6),Value::Uint64(7),Value::Uint64(11),Value::Uint64(12),Value::Uint64(13),Value::Uint64(14),Value::Uint64(15),Value::Uint64(16),Value::Uint64(17),Value::Uint64(18),Value::Uint64(19),Value::Uint64(20),Value::Uint64(21),Value::Uint64(22),Value::Uint64(23),Value::Uint64(24),Value::Uint64(25),Value::Uint64(26),Value::Uint64(27),Value::Uint64(29),Value::Uint64(30),Value::Uint64(31),Value::Uint64(32),Value::Uint64(33),Value::Uint64(34),Value::Uint64(35),Value::Uint64(36),Value::Uint64(37),Value::Uint64(38),Value::Uint64(39),Value::Uint64(40),Value::Uint64(41),Value::Uint64(42),Value::Uint64(43),Value::Uint64(44),Value::Uint64(45)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [142, 171, 35, 112, 194, 253, 136, 248, 7, 197, 156, 138, 200, 166, 99, 93, 24, 106, 213, 46, 159, 45, 235, 63, 56, 118, 81, 28, 129, 151, 31, 241]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [142, 171, 35, 112, 194, 253, 136, 248, 7, 197, 156, 138, 200, 166, 99, 93, 24, 106, 213, 46, 159, 45, 235, 63, 56, 118, 81, 28, 129, 151, 31, 241]);
}
#[test] fn vector_273() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,true]);
    let input: &[u8] = &[52, 18, 86];
    let expected = Value::Sequence(vec![Value::Uint16(4660),Value::Uint8(86)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [11, 114, 212, 173, 198, 150, 183, 139, 181, 59, 21, 50, 197, 204, 142, 227, 127, 94, 138, 185, 196, 209, 146, 154, 102, 86, 7, 86, 10, 114, 211, 38]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [11, 114, 212, 173, 198, 150, 183, 139, 181, 59, 21, 50, 197, 204, 142, 227, 127, 94, 138, 185, 196, 209, 146, 154, 102, 86, 7, 86, 10, 114, 211, 38]);
}
#[test] fn vector_274() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,true]);
    let input: &[u8] = &[52, 18, 86];
    let expected = Value::Sequence(vec![Value::Uint16(4660),Value::Uint8(86)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [71, 222, 112, 209, 190, 91, 164, 122, 97, 81, 214, 213, 215, 202, 71, 106, 61, 95, 189, 70, 231, 208, 67, 215, 112, 124, 108, 172, 211, 18, 22, 162]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [71, 222, 112, 209, 190, 91, 164, 122, 97, 81, 214, 213, 215, 202, 71, 106, 61, 95, 189, 70, 231, 208, 67, 215, 112, 124, 108, 172, 211, 18, 22, 162]);
}
#[test] fn vector_275() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,false,true]);
    let input: &[u8] = &[52, 18, 86];
    let expected = Value::Sequence(vec![Value::Uint16(4660),Value::Uint8(86)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [172, 13, 43, 169, 148, 94, 120, 86, 132, 61, 126, 131, 21, 105, 7, 181, 238, 248, 194, 54, 79, 11, 114, 163, 96, 65, 142, 133, 34, 237, 157, 113]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [172, 13, 43, 169, 148, 94, 120, 86, 132, 61, 126, 131, 21, 105, 7, 181, 238, 248, 194, 54, 79, 11, 114, 163, 96, 65, 142, 133, 34, 237, 157, 113]);
}
#[test] fn vector_276() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), 0)), vec![]);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_277() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), 3)), vec![]);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_278() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::List(Box::new(Schema::Uint16), 4)), 2)), vec![]);
    let input: &[u8] = &[12, 0, 0, 0, 12, 0, 0, 0, 12, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_279() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let input: &[u8] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_280() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true])),(127, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true]))])), usize::MAX)), vec![]);
    let input: &[u8] = &[8, 0, 0, 0, 12, 0, 0, 0, 1, 1, 0, 2, 2, 3, 0, 4];
    let expected = Value::Sequence(vec![Value::CompatibleSelected(1, Box::new(Value::Sequence(vec![Value::Uint16(1),Value::Uint8(2)]))),Value::CompatibleSelected(2, Box::new(Value::Sequence(vec![Value::Uint16(3),Value::Uint8(4)])))]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [74, 80, 64, 46, 229, 204, 33, 207, 88, 222, 8, 151, 17, 255, 244, 171, 142, 106, 103, 47, 209, 125, 95, 207, 80, 139, 118, 207, 225, 67, 204, 109]);
}
#[test] fn vector_281() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::List(Box::new(Schema::Uint16), 4)), usize::MAX)), vec![]);
    let input: &[u8] = &[12, 0, 0, 0, 16, 0, 0, 0, 16, 0, 0, 0, 1, 0, 2, 0, 3, 0, 4, 0, 5, 0];
    let expected = Value::Sequence(vec![Value::Sequence(vec![Value::Uint16(1),Value::Uint16(2)]),Value::Sequence(vec![]),Value::Sequence(vec![Value::Uint16(3),Value::Uint16(4),Value::Uint16(5)])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [215, 124, 174, 90, 92, 28, 154, 191, 148, 197, 84, 191, 49, 54, 254, 135, 208, 138, 59, 241, 176, 182, 38, 156, 63, 216, 66, 227, 18, 109, 158, 138]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [215, 124, 174, 90, 92, 28, 154, 191, 148, 197, 84, 191, 49, 54, 254, 135, 208, 138, 59, 241, 176, 182, 38, 156, 63, 216, 66, 227, 18, 109, 158, 138]);
}
#[test] fn vector_282() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let input: &[u8] = &[];
    let expected = Value::Sequence(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_283() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(1),Value::Uint64(2),Value::Uint64(3)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [126, 10, 222, 204, 234, 139, 23, 240, 124, 61, 21, 49, 164, 20, 208, 177, 242, 85, 67, 213, 221, 213, 25, 96, 76, 227, 13, 90, 248, 59, 24, 89]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [126, 10, 222, 204, 234, 139, 23, 240, 124, 61, 21, 49, 164, 20, 208, 177, 242, 85, 67, 213, 221, 213, 25, 96, 76, 227, 13, 90, 248, 59, 24, 89]);
}
#[test] fn vector_284() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let input: &[u8] = &[];
    let expected = Value::Sequence(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_285() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint128), usize::MAX)), vec![]);
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48];
    let expected = Value::Sequence(vec![Value::Uint128(21345817372864405881847059188222722561),Value::Uint128(42696867846335054569745073772176806417),Value::Uint128(64047918319805703257643088356130890273)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [70, 20, 124, 243, 220, 61, 20, 234, 54, 2, 240, 206, 64, 188, 122, 56, 237, 243, 54, 23, 13, 60, 55, 207, 68, 218, 8, 126, 227, 29, 1, 129]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [70, 20, 124, 243, 220, 61, 20, 234, 54, 2, 240, 206, 64, 188, 122, 56, 237, 243, 54, 23, 13, 60, 55, 207, 68, 218, 8, 126, 227, 29, 1, 129]);
}
#[test] fn vector_286() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint8), usize::MAX)), vec![]);
    let input: &[u8] = &[];
    let expected = Value::Sequence(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let b = Schema::Progressive(Box::new(Schema::ByteList(usize::MAX)), vec![]);
    let bytes = Value::Bytes(vec![]);
    assert_eq!(b.decode(input).unwrap(), bytes);
    assert_eq!(b.encode(&bytes).unwrap().as_slice(), input);
    assert_eq!(b.hash_tree_root(&bytes).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_287() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint8), usize::MAX)), vec![]);
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32];
    let expected = Value::Sequence(vec![Value::Uint8(1),Value::Uint8(2),Value::Uint8(3),Value::Uint8(4),Value::Uint8(5),Value::Uint8(6),Value::Uint8(7),Value::Uint8(8),Value::Uint8(9),Value::Uint8(10),Value::Uint8(11),Value::Uint8(12),Value::Uint8(13),Value::Uint8(14),Value::Uint8(15),Value::Uint8(16),Value::Uint8(17),Value::Uint8(18),Value::Uint8(19),Value::Uint8(20),Value::Uint8(21),Value::Uint8(22),Value::Uint8(23),Value::Uint8(24),Value::Uint8(25),Value::Uint8(26),Value::Uint8(27),Value::Uint8(28),Value::Uint8(29),Value::Uint8(30),Value::Uint8(31),Value::Uint8(32)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [119, 168, 197, 179, 236, 123, 136, 128, 104, 240, 210, 240, 35, 123, 83, 91, 122, 198, 220, 56, 201, 206, 117, 237, 64, 163, 187, 98, 80, 83, 123, 201]);
    let b = Schema::Progressive(Box::new(Schema::ByteList(usize::MAX)), vec![]);
    let bytes = Value::Bytes(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
    assert_eq!(b.decode(input).unwrap(), bytes);
    assert_eq!(b.encode(&bytes).unwrap().as_slice(), input);
    assert_eq!(b.hash_tree_root(&bytes).unwrap(), [119, 168, 197, 179, 236, 123, 136, 128, 104, 240, 210, 240, 35, 123, 83, 91, 122, 198, 220, 56, 201, 206, 117, 237, 64, 163, 187, 98, 80, 83, 123, 201]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [119, 168, 197, 179, 236, 123, 136, 128, 104, 240, 210, 240, 35, 123, 83, 91, 122, 198, 220, 56, 201, 206, 117, 237, 64, 163, 187, 98, 80, 83, 123, 201]);
}
#[test] fn vector_288() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint8), usize::MAX)), vec![]);
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164];
    let expected = Value::Sequence(vec![Value::Uint8(1),Value::Uint8(2),Value::Uint8(3),Value::Uint8(4),Value::Uint8(5),Value::Uint8(6),Value::Uint8(7),Value::Uint8(8),Value::Uint8(9),Value::Uint8(10),Value::Uint8(11),Value::Uint8(12),Value::Uint8(13),Value::Uint8(14),Value::Uint8(15),Value::Uint8(16),Value::Uint8(17),Value::Uint8(18),Value::Uint8(19),Value::Uint8(20),Value::Uint8(21),Value::Uint8(22),Value::Uint8(23),Value::Uint8(24),Value::Uint8(25),Value::Uint8(26),Value::Uint8(27),Value::Uint8(28),Value::Uint8(29),Value::Uint8(30),Value::Uint8(31),Value::Uint8(32),Value::Uint8(34),Value::Uint8(35),Value::Uint8(36),Value::Uint8(37),Value::Uint8(38),Value::Uint8(39),Value::Uint8(40),Value::Uint8(41),Value::Uint8(42),Value::Uint8(43),Value::Uint8(44),Value::Uint8(45),Value::Uint8(46),Value::Uint8(47),Value::Uint8(48),Value::Uint8(49),Value::Uint8(50),Value::Uint8(51),Value::Uint8(52),Value::Uint8(53),Value::Uint8(54),Value::Uint8(55),Value::Uint8(56),Value::Uint8(57),Value::Uint8(58),Value::Uint8(59),Value::Uint8(60),Value::Uint8(61),Value::Uint8(62),Value::Uint8(63),Value::Uint8(64),Value::Uint8(65),Value::Uint8(67),Value::Uint8(68),Value::Uint8(69),Value::Uint8(70),Value::Uint8(71),Value::Uint8(72),Value::Uint8(73),Value::Uint8(74),Value::Uint8(75),Value::Uint8(76),Value::Uint8(77),Value::Uint8(78),Value::Uint8(79),Value::Uint8(80),Value::Uint8(81),Value::Uint8(82),Value::Uint8(83),Value::Uint8(84),Value::Uint8(85),Value::Uint8(86),Value::Uint8(87),Value::Uint8(88),Value::Uint8(89),Value::Uint8(90),Value::Uint8(91),Value::Uint8(92),Value::Uint8(93),Value::Uint8(94),Value::Uint8(95),Value::Uint8(96),Value::Uint8(97),Value::Uint8(98),Value::Uint8(100),Value::Uint8(101),Value::Uint8(102),Value::Uint8(103),Value::Uint8(104),Value::Uint8(105),Value::Uint8(106),Value::Uint8(107),Value::Uint8(108),Value::Uint8(109),Value::Uint8(110),Value::Uint8(111),Value::Uint8(112),Value::Uint8(113),Value::Uint8(114),Value::Uint8(115),Value::Uint8(116),Value::Uint8(117),Value::Uint8(118),Value::Uint8(119),Value::Uint8(120),Value::Uint8(121),Value::Uint8(122),Value::Uint8(123),Value::Uint8(124),Value::Uint8(125),Value::Uint8(126),Value::Uint8(127),Value::Uint8(128),Value::Uint8(129),Value::Uint8(130),Value::Uint8(131),Value::Uint8(133),Value::Uint8(134),Value::Uint8(135),Value::Uint8(136),Value::Uint8(137),Value::Uint8(138),Value::Uint8(139),Value::Uint8(140),Value::Uint8(141),Value::Uint8(142),Value::Uint8(143),Value::Uint8(144),Value::Uint8(145),Value::Uint8(146),Value::Uint8(147),Value::Uint8(148),Value::Uint8(149),Value::Uint8(150),Value::Uint8(151),Value::Uint8(152),Value::Uint8(153),Value::Uint8(154),Value::Uint8(155),Value::Uint8(156),Value::Uint8(157),Value::Uint8(158),Value::Uint8(159),Value::Uint8(160),Value::Uint8(161),Value::Uint8(162),Value::Uint8(163),Value::Uint8(164)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [174, 77, 3, 81, 70, 37, 191, 218, 162, 49, 7, 110, 99, 141, 239, 140, 133, 73, 204, 18, 131, 129, 12, 156, 113, 233, 199, 232, 80, 71, 76, 209]);
    let b = Schema::Progressive(Box::new(Schema::ByteList(usize::MAX)), vec![]);
    let bytes = Value::Bytes(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164]);
    assert_eq!(b.decode(input).unwrap(), bytes);
    assert_eq!(b.encode(&bytes).unwrap().as_slice(), input);
    assert_eq!(b.hash_tree_root(&bytes).unwrap(), [174, 77, 3, 81, 70, 37, 191, 218, 162, 49, 7, 110, 99, 141, 239, 140, 133, 73, 204, 18, 131, 129, 12, 156, 113, 233, 199, 232, 80, 71, 76, 209]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [174, 77, 3, 81, 70, 37, 191, 218, 162, 49, 7, 110, 99, 141, 239, 140, 133, 73, 204, 18, 131, 129, 12, 156, 113, 233, 199, 232, 80, 71, 76, 209]);
}
#[test] fn vector_289() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint8), usize::MAX)), vec![]);
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180];
    let expected = Value::Sequence(vec![Value::Uint8(1),Value::Uint8(2),Value::Uint8(3),Value::Uint8(4),Value::Uint8(5),Value::Uint8(6),Value::Uint8(7),Value::Uint8(8),Value::Uint8(9),Value::Uint8(10),Value::Uint8(11),Value::Uint8(12),Value::Uint8(13),Value::Uint8(14),Value::Uint8(15),Value::Uint8(16),Value::Uint8(17),Value::Uint8(18),Value::Uint8(19),Value::Uint8(20),Value::Uint8(21),Value::Uint8(22),Value::Uint8(23),Value::Uint8(24),Value::Uint8(25),Value::Uint8(26),Value::Uint8(27),Value::Uint8(28),Value::Uint8(29),Value::Uint8(30),Value::Uint8(31),Value::Uint8(32),Value::Uint8(34),Value::Uint8(35),Value::Uint8(36),Value::Uint8(37),Value::Uint8(38),Value::Uint8(39),Value::Uint8(40),Value::Uint8(41),Value::Uint8(42),Value::Uint8(43),Value::Uint8(44),Value::Uint8(45),Value::Uint8(46),Value::Uint8(47),Value::Uint8(48),Value::Uint8(49),Value::Uint8(50),Value::Uint8(51),Value::Uint8(52),Value::Uint8(53),Value::Uint8(54),Value::Uint8(55),Value::Uint8(56),Value::Uint8(57),Value::Uint8(58),Value::Uint8(59),Value::Uint8(60),Value::Uint8(61),Value::Uint8(62),Value::Uint8(63),Value::Uint8(64),Value::Uint8(65),Value::Uint8(67),Value::Uint8(68),Value::Uint8(69),Value::Uint8(70),Value::Uint8(71),Value::Uint8(72),Value::Uint8(73),Value::Uint8(74),Value::Uint8(75),Value::Uint8(76),Value::Uint8(77),Value::Uint8(78),Value::Uint8(79),Value::Uint8(80),Value::Uint8(81),Value::Uint8(82),Value::Uint8(83),Value::Uint8(84),Value::Uint8(85),Value::Uint8(86),Value::Uint8(87),Value::Uint8(88),Value::Uint8(89),Value::Uint8(90),Value::Uint8(91),Value::Uint8(92),Value::Uint8(93),Value::Uint8(94),Value::Uint8(95),Value::Uint8(96),Value::Uint8(97),Value::Uint8(98),Value::Uint8(100),Value::Uint8(101),Value::Uint8(102),Value::Uint8(103),Value::Uint8(104),Value::Uint8(105),Value::Uint8(106),Value::Uint8(107),Value::Uint8(108),Value::Uint8(109),Value::Uint8(110),Value::Uint8(111),Value::Uint8(112),Value::Uint8(113),Value::Uint8(114),Value::Uint8(115),Value::Uint8(116),Value::Uint8(117),Value::Uint8(118),Value::Uint8(119),Value::Uint8(120),Value::Uint8(121),Value::Uint8(122),Value::Uint8(123),Value::Uint8(124),Value::Uint8(125),Value::Uint8(126),Value::Uint8(127),Value::Uint8(128),Value::Uint8(129),Value::Uint8(130),Value::Uint8(131),Value::Uint8(133),Value::Uint8(134),Value::Uint8(135),Value::Uint8(136),Value::Uint8(137),Value::Uint8(138),Value::Uint8(139),Value::Uint8(140),Value::Uint8(141),Value::Uint8(142),Value::Uint8(143),Value::Uint8(144),Value::Uint8(145),Value::Uint8(146),Value::Uint8(147),Value::Uint8(148),Value::Uint8(149),Value::Uint8(150),Value::Uint8(151),Value::Uint8(152),Value::Uint8(153),Value::Uint8(154),Value::Uint8(155),Value::Uint8(156),Value::Uint8(157),Value::Uint8(158),Value::Uint8(159),Value::Uint8(160),Value::Uint8(161),Value::Uint8(162),Value::Uint8(163),Value::Uint8(164),Value::Uint8(166),Value::Uint8(167),Value::Uint8(168),Value::Uint8(169),Value::Uint8(170),Value::Uint8(171),Value::Uint8(172),Value::Uint8(173),Value::Uint8(174),Value::Uint8(175),Value::Uint8(176),Value::Uint8(177),Value::Uint8(178),Value::Uint8(179),Value::Uint8(180),Value::Uint8(181),Value::Uint8(182),Value::Uint8(183),Value::Uint8(184),Value::Uint8(185),Value::Uint8(186),Value::Uint8(187),Value::Uint8(188),Value::Uint8(189),Value::Uint8(190),Value::Uint8(191),Value::Uint8(192),Value::Uint8(193),Value::Uint8(194),Value::Uint8(195),Value::Uint8(196),Value::Uint8(197),Value::Uint8(199),Value::Uint8(200),Value::Uint8(201),Value::Uint8(202),Value::Uint8(203),Value::Uint8(204),Value::Uint8(205),Value::Uint8(206),Value::Uint8(207),Value::Uint8(208),Value::Uint8(209),Value::Uint8(210),Value::Uint8(211),Value::Uint8(212),Value::Uint8(213),Value::Uint8(214),Value::Uint8(215),Value::Uint8(216),Value::Uint8(217),Value::Uint8(218),Value::Uint8(219),Value::Uint8(220),Value::Uint8(221),Value::Uint8(222),Value::Uint8(223),Value::Uint8(224),Value::Uint8(225),Value::Uint8(226),Value::Uint8(227),Value::Uint8(228),Value::Uint8(229),Value::Uint8(230),Value::Uint8(232),Value::Uint8(233),Value::Uint8(234),Value::Uint8(235),Value::Uint8(236),Value::Uint8(237),Value::Uint8(238),Value::Uint8(239),Value::Uint8(240),Value::Uint8(241),Value::Uint8(242),Value::Uint8(243),Value::Uint8(244),Value::Uint8(245),Value::Uint8(246),Value::Uint8(247),Value::Uint8(248),Value::Uint8(249),Value::Uint8(250),Value::Uint8(251),Value::Uint8(252),Value::Uint8(253),Value::Uint8(254),Value::Uint8(255),Value::Uint8(0),Value::Uint8(1),Value::Uint8(2),Value::Uint8(3),Value::Uint8(4),Value::Uint8(5),Value::Uint8(6),Value::Uint8(7),Value::Uint8(9),Value::Uint8(10),Value::Uint8(11),Value::Uint8(12),Value::Uint8(13),Value::Uint8(14),Value::Uint8(15),Value::Uint8(16),Value::Uint8(17),Value::Uint8(18),Value::Uint8(19),Value::Uint8(20),Value::Uint8(21),Value::Uint8(22),Value::Uint8(23),Value::Uint8(24),Value::Uint8(25),Value::Uint8(26),Value::Uint8(27),Value::Uint8(28),Value::Uint8(29),Value::Uint8(30),Value::Uint8(31),Value::Uint8(32),Value::Uint8(33),Value::Uint8(34),Value::Uint8(35),Value::Uint8(36),Value::Uint8(37),Value::Uint8(38),Value::Uint8(39),Value::Uint8(40),Value::Uint8(42),Value::Uint8(43),Value::Uint8(44),Value::Uint8(45),Value::Uint8(46),Value::Uint8(47),Value::Uint8(48),Value::Uint8(49),Value::Uint8(50),Value::Uint8(51),Value::Uint8(52),Value::Uint8(53),Value::Uint8(54),Value::Uint8(55),Value::Uint8(56),Value::Uint8(57),Value::Uint8(58),Value::Uint8(59),Value::Uint8(60),Value::Uint8(61),Value::Uint8(62),Value::Uint8(63),Value::Uint8(64),Value::Uint8(65),Value::Uint8(66),Value::Uint8(67),Value::Uint8(68),Value::Uint8(69),Value::Uint8(70),Value::Uint8(71),Value::Uint8(72),Value::Uint8(73),Value::Uint8(75),Value::Uint8(76),Value::Uint8(77),Value::Uint8(78),Value::Uint8(79),Value::Uint8(80),Value::Uint8(81),Value::Uint8(82),Value::Uint8(83),Value::Uint8(84),Value::Uint8(85),Value::Uint8(86),Value::Uint8(87),Value::Uint8(88),Value::Uint8(89),Value::Uint8(90),Value::Uint8(91),Value::Uint8(92),Value::Uint8(93),Value::Uint8(94),Value::Uint8(95),Value::Uint8(96),Value::Uint8(97),Value::Uint8(98),Value::Uint8(99),Value::Uint8(100),Value::Uint8(101),Value::Uint8(102),Value::Uint8(103),Value::Uint8(104),Value::Uint8(105),Value::Uint8(106),Value::Uint8(108),Value::Uint8(109),Value::Uint8(110),Value::Uint8(111),Value::Uint8(112),Value::Uint8(113),Value::Uint8(114),Value::Uint8(115),Value::Uint8(116),Value::Uint8(117),Value::Uint8(118),Value::Uint8(119),Value::Uint8(120),Value::Uint8(121),Value::Uint8(122),Value::Uint8(123),Value::Uint8(124),Value::Uint8(125),Value::Uint8(126),Value::Uint8(127),Value::Uint8(128),Value::Uint8(129),Value::Uint8(130),Value::Uint8(131),Value::Uint8(132),Value::Uint8(133),Value::Uint8(134),Value::Uint8(135),Value::Uint8(136),Value::Uint8(137),Value::Uint8(138),Value::Uint8(139),Value::Uint8(141),Value::Uint8(142),Value::Uint8(143),Value::Uint8(144),Value::Uint8(145),Value::Uint8(146),Value::Uint8(147),Value::Uint8(148),Value::Uint8(149),Value::Uint8(150),Value::Uint8(151),Value::Uint8(152),Value::Uint8(153),Value::Uint8(154),Value::Uint8(155),Value::Uint8(156),Value::Uint8(157),Value::Uint8(158),Value::Uint8(159),Value::Uint8(160),Value::Uint8(161),Value::Uint8(162),Value::Uint8(163),Value::Uint8(164),Value::Uint8(165),Value::Uint8(166),Value::Uint8(167),Value::Uint8(168),Value::Uint8(169),Value::Uint8(170),Value::Uint8(171),Value::Uint8(172),Value::Uint8(174),Value::Uint8(175),Value::Uint8(176),Value::Uint8(177),Value::Uint8(178),Value::Uint8(179),Value::Uint8(180),Value::Uint8(181),Value::Uint8(182),Value::Uint8(183),Value::Uint8(184),Value::Uint8(185),Value::Uint8(186),Value::Uint8(187),Value::Uint8(188),Value::Uint8(189),Value::Uint8(190),Value::Uint8(191),Value::Uint8(192),Value::Uint8(193),Value::Uint8(194),Value::Uint8(195),Value::Uint8(196),Value::Uint8(197),Value::Uint8(198),Value::Uint8(199),Value::Uint8(200),Value::Uint8(201),Value::Uint8(202),Value::Uint8(203),Value::Uint8(204),Value::Uint8(205),Value::Uint8(207),Value::Uint8(208),Value::Uint8(209),Value::Uint8(210),Value::Uint8(211),Value::Uint8(212),Value::Uint8(213),Value::Uint8(214),Value::Uint8(215),Value::Uint8(216),Value::Uint8(217),Value::Uint8(218),Value::Uint8(219),Value::Uint8(220),Value::Uint8(221),Value::Uint8(222),Value::Uint8(223),Value::Uint8(224),Value::Uint8(225),Value::Uint8(226),Value::Uint8(227),Value::Uint8(228),Value::Uint8(229),Value::Uint8(230),Value::Uint8(231),Value::Uint8(232),Value::Uint8(233),Value::Uint8(234),Value::Uint8(235),Value::Uint8(236),Value::Uint8(237),Value::Uint8(238),Value::Uint8(240),Value::Uint8(241),Value::Uint8(242),Value::Uint8(243),Value::Uint8(244),Value::Uint8(245),Value::Uint8(246),Value::Uint8(247),Value::Uint8(248),Value::Uint8(249),Value::Uint8(250),Value::Uint8(251),Value::Uint8(252),Value::Uint8(253),Value::Uint8(254),Value::Uint8(255),Value::Uint8(0),Value::Uint8(1),Value::Uint8(2),Value::Uint8(3),Value::Uint8(4),Value::Uint8(5),Value::Uint8(6),Value::Uint8(7),Value::Uint8(8),Value::Uint8(9),Value::Uint8(10),Value::Uint8(11),Value::Uint8(12),Value::Uint8(13),Value::Uint8(14),Value::Uint8(15),Value::Uint8(17),Value::Uint8(18),Value::Uint8(19),Value::Uint8(20),Value::Uint8(21),Value::Uint8(22),Value::Uint8(23),Value::Uint8(24),Value::Uint8(25),Value::Uint8(26),Value::Uint8(27),Value::Uint8(28),Value::Uint8(29),Value::Uint8(30),Value::Uint8(31),Value::Uint8(32),Value::Uint8(33),Value::Uint8(34),Value::Uint8(35),Value::Uint8(36),Value::Uint8(37),Value::Uint8(38),Value::Uint8(39),Value::Uint8(40),Value::Uint8(41),Value::Uint8(42),Value::Uint8(43),Value::Uint8(44),Value::Uint8(45),Value::Uint8(46),Value::Uint8(47),Value::Uint8(48),Value::Uint8(50),Value::Uint8(51),Value::Uint8(52),Value::Uint8(53),Value::Uint8(54),Value::Uint8(55),Value::Uint8(56),Value::Uint8(57),Value::Uint8(58),Value::Uint8(59),Value::Uint8(60),Value::Uint8(61),Value::Uint8(62),Value::Uint8(63),Value::Uint8(64),Value::Uint8(65),Value::Uint8(66),Value::Uint8(67),Value::Uint8(68),Value::Uint8(69),Value::Uint8(70),Value::Uint8(71),Value::Uint8(72),Value::Uint8(73),Value::Uint8(74),Value::Uint8(75),Value::Uint8(76),Value::Uint8(77),Value::Uint8(78),Value::Uint8(79),Value::Uint8(80),Value::Uint8(81),Value::Uint8(83),Value::Uint8(84),Value::Uint8(85),Value::Uint8(86),Value::Uint8(87),Value::Uint8(88),Value::Uint8(89),Value::Uint8(90),Value::Uint8(91),Value::Uint8(92),Value::Uint8(93),Value::Uint8(94),Value::Uint8(95),Value::Uint8(96),Value::Uint8(97),Value::Uint8(98),Value::Uint8(99),Value::Uint8(100),Value::Uint8(101),Value::Uint8(102),Value::Uint8(103),Value::Uint8(104),Value::Uint8(105),Value::Uint8(106),Value::Uint8(107),Value::Uint8(108),Value::Uint8(109),Value::Uint8(110),Value::Uint8(111),Value::Uint8(112),Value::Uint8(113),Value::Uint8(114),Value::Uint8(116),Value::Uint8(117),Value::Uint8(118),Value::Uint8(119),Value::Uint8(120),Value::Uint8(121),Value::Uint8(122),Value::Uint8(123),Value::Uint8(124),Value::Uint8(125),Value::Uint8(126),Value::Uint8(127),Value::Uint8(128),Value::Uint8(129),Value::Uint8(130),Value::Uint8(131),Value::Uint8(132),Value::Uint8(133),Value::Uint8(134),Value::Uint8(135),Value::Uint8(136),Value::Uint8(137),Value::Uint8(138),Value::Uint8(139),Value::Uint8(140),Value::Uint8(141),Value::Uint8(142),Value::Uint8(143),Value::Uint8(144),Value::Uint8(145),Value::Uint8(146),Value::Uint8(147),Value::Uint8(149),Value::Uint8(150),Value::Uint8(151),Value::Uint8(152),Value::Uint8(153),Value::Uint8(154),Value::Uint8(155),Value::Uint8(156),Value::Uint8(157),Value::Uint8(158),Value::Uint8(159),Value::Uint8(160),Value::Uint8(161),Value::Uint8(162),Value::Uint8(163),Value::Uint8(164),Value::Uint8(165),Value::Uint8(166),Value::Uint8(167),Value::Uint8(168),Value::Uint8(169),Value::Uint8(170),Value::Uint8(171),Value::Uint8(172),Value::Uint8(173),Value::Uint8(174),Value::Uint8(175),Value::Uint8(176),Value::Uint8(177),Value::Uint8(178),Value::Uint8(179),Value::Uint8(180)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [92, 36, 110, 91, 29, 100, 179, 122, 83, 79, 14, 29, 146, 247, 254, 233, 175, 108, 46, 0, 215, 182, 25, 34, 120, 26, 197, 220, 3, 28, 29, 157]);
    let b = Schema::Progressive(Box::new(Schema::ByteList(usize::MAX)), vec![]);
    let bytes = Value::Bytes(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180]);
    assert_eq!(b.decode(input).unwrap(), bytes);
    assert_eq!(b.encode(&bytes).unwrap().as_slice(), input);
    assert_eq!(b.hash_tree_root(&bytes).unwrap(), [92, 36, 110, 91, 29, 100, 179, 122, 83, 79, 14, 29, 146, 247, 254, 233, 175, 108, 46, 0, 215, 182, 25, 34, 120, 26, 197, 220, 3, 28, 29, 157]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [92, 36, 110, 91, 29, 100, 179, 122, 83, 79, 14, 29, 146, 247, 254, 233, 175, 108, 46, 0, 215, 182, 25, 34, 120, 26, 197, 220, 3, 28, 29, 157]);
}
#[test] fn vector_290() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint8), usize::MAX)), vec![]);
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 182];
    let expected = Value::Sequence(vec![Value::Uint8(1),Value::Uint8(2),Value::Uint8(3),Value::Uint8(4),Value::Uint8(5),Value::Uint8(6),Value::Uint8(7),Value::Uint8(8),Value::Uint8(9),Value::Uint8(10),Value::Uint8(11),Value::Uint8(12),Value::Uint8(13),Value::Uint8(14),Value::Uint8(15),Value::Uint8(16),Value::Uint8(17),Value::Uint8(18),Value::Uint8(19),Value::Uint8(20),Value::Uint8(21),Value::Uint8(22),Value::Uint8(23),Value::Uint8(24),Value::Uint8(25),Value::Uint8(26),Value::Uint8(27),Value::Uint8(28),Value::Uint8(29),Value::Uint8(30),Value::Uint8(31),Value::Uint8(32),Value::Uint8(34),Value::Uint8(35),Value::Uint8(36),Value::Uint8(37),Value::Uint8(38),Value::Uint8(39),Value::Uint8(40),Value::Uint8(41),Value::Uint8(42),Value::Uint8(43),Value::Uint8(44),Value::Uint8(45),Value::Uint8(46),Value::Uint8(47),Value::Uint8(48),Value::Uint8(49),Value::Uint8(50),Value::Uint8(51),Value::Uint8(52),Value::Uint8(53),Value::Uint8(54),Value::Uint8(55),Value::Uint8(56),Value::Uint8(57),Value::Uint8(58),Value::Uint8(59),Value::Uint8(60),Value::Uint8(61),Value::Uint8(62),Value::Uint8(63),Value::Uint8(64),Value::Uint8(65),Value::Uint8(67),Value::Uint8(68),Value::Uint8(69),Value::Uint8(70),Value::Uint8(71),Value::Uint8(72),Value::Uint8(73),Value::Uint8(74),Value::Uint8(75),Value::Uint8(76),Value::Uint8(77),Value::Uint8(78),Value::Uint8(79),Value::Uint8(80),Value::Uint8(81),Value::Uint8(82),Value::Uint8(83),Value::Uint8(84),Value::Uint8(85),Value::Uint8(86),Value::Uint8(87),Value::Uint8(88),Value::Uint8(89),Value::Uint8(90),Value::Uint8(91),Value::Uint8(92),Value::Uint8(93),Value::Uint8(94),Value::Uint8(95),Value::Uint8(96),Value::Uint8(97),Value::Uint8(98),Value::Uint8(100),Value::Uint8(101),Value::Uint8(102),Value::Uint8(103),Value::Uint8(104),Value::Uint8(105),Value::Uint8(106),Value::Uint8(107),Value::Uint8(108),Value::Uint8(109),Value::Uint8(110),Value::Uint8(111),Value::Uint8(112),Value::Uint8(113),Value::Uint8(114),Value::Uint8(115),Value::Uint8(116),Value::Uint8(117),Value::Uint8(118),Value::Uint8(119),Value::Uint8(120),Value::Uint8(121),Value::Uint8(122),Value::Uint8(123),Value::Uint8(124),Value::Uint8(125),Value::Uint8(126),Value::Uint8(127),Value::Uint8(128),Value::Uint8(129),Value::Uint8(130),Value::Uint8(131),Value::Uint8(133),Value::Uint8(134),Value::Uint8(135),Value::Uint8(136),Value::Uint8(137),Value::Uint8(138),Value::Uint8(139),Value::Uint8(140),Value::Uint8(141),Value::Uint8(142),Value::Uint8(143),Value::Uint8(144),Value::Uint8(145),Value::Uint8(146),Value::Uint8(147),Value::Uint8(148),Value::Uint8(149),Value::Uint8(150),Value::Uint8(151),Value::Uint8(152),Value::Uint8(153),Value::Uint8(154),Value::Uint8(155),Value::Uint8(156),Value::Uint8(157),Value::Uint8(158),Value::Uint8(159),Value::Uint8(160),Value::Uint8(161),Value::Uint8(162),Value::Uint8(163),Value::Uint8(164),Value::Uint8(166),Value::Uint8(167),Value::Uint8(168),Value::Uint8(169),Value::Uint8(170),Value::Uint8(171),Value::Uint8(172),Value::Uint8(173),Value::Uint8(174),Value::Uint8(175),Value::Uint8(176),Value::Uint8(177),Value::Uint8(178),Value::Uint8(179),Value::Uint8(180),Value::Uint8(181),Value::Uint8(182),Value::Uint8(183),Value::Uint8(184),Value::Uint8(185),Value::Uint8(186),Value::Uint8(187),Value::Uint8(188),Value::Uint8(189),Value::Uint8(190),Value::Uint8(191),Value::Uint8(192),Value::Uint8(193),Value::Uint8(194),Value::Uint8(195),Value::Uint8(196),Value::Uint8(197),Value::Uint8(199),Value::Uint8(200),Value::Uint8(201),Value::Uint8(202),Value::Uint8(203),Value::Uint8(204),Value::Uint8(205),Value::Uint8(206),Value::Uint8(207),Value::Uint8(208),Value::Uint8(209),Value::Uint8(210),Value::Uint8(211),Value::Uint8(212),Value::Uint8(213),Value::Uint8(214),Value::Uint8(215),Value::Uint8(216),Value::Uint8(217),Value::Uint8(218),Value::Uint8(219),Value::Uint8(220),Value::Uint8(221),Value::Uint8(222),Value::Uint8(223),Value::Uint8(224),Value::Uint8(225),Value::Uint8(226),Value::Uint8(227),Value::Uint8(228),Value::Uint8(229),Value::Uint8(230),Value::Uint8(232),Value::Uint8(233),Value::Uint8(234),Value::Uint8(235),Value::Uint8(236),Value::Uint8(237),Value::Uint8(238),Value::Uint8(239),Value::Uint8(240),Value::Uint8(241),Value::Uint8(242),Value::Uint8(243),Value::Uint8(244),Value::Uint8(245),Value::Uint8(246),Value::Uint8(247),Value::Uint8(248),Value::Uint8(249),Value::Uint8(250),Value::Uint8(251),Value::Uint8(252),Value::Uint8(253),Value::Uint8(254),Value::Uint8(255),Value::Uint8(0),Value::Uint8(1),Value::Uint8(2),Value::Uint8(3),Value::Uint8(4),Value::Uint8(5),Value::Uint8(6),Value::Uint8(7),Value::Uint8(9),Value::Uint8(10),Value::Uint8(11),Value::Uint8(12),Value::Uint8(13),Value::Uint8(14),Value::Uint8(15),Value::Uint8(16),Value::Uint8(17),Value::Uint8(18),Value::Uint8(19),Value::Uint8(20),Value::Uint8(21),Value::Uint8(22),Value::Uint8(23),Value::Uint8(24),Value::Uint8(25),Value::Uint8(26),Value::Uint8(27),Value::Uint8(28),Value::Uint8(29),Value::Uint8(30),Value::Uint8(31),Value::Uint8(32),Value::Uint8(33),Value::Uint8(34),Value::Uint8(35),Value::Uint8(36),Value::Uint8(37),Value::Uint8(38),Value::Uint8(39),Value::Uint8(40),Value::Uint8(42),Value::Uint8(43),Value::Uint8(44),Value::Uint8(45),Value::Uint8(46),Value::Uint8(47),Value::Uint8(48),Value::Uint8(49),Value::Uint8(50),Value::Uint8(51),Value::Uint8(52),Value::Uint8(53),Value::Uint8(54),Value::Uint8(55),Value::Uint8(56),Value::Uint8(57),Value::Uint8(58),Value::Uint8(59),Value::Uint8(60),Value::Uint8(61),Value::Uint8(62),Value::Uint8(63),Value::Uint8(64),Value::Uint8(65),Value::Uint8(66),Value::Uint8(67),Value::Uint8(68),Value::Uint8(69),Value::Uint8(70),Value::Uint8(71),Value::Uint8(72),Value::Uint8(73),Value::Uint8(75),Value::Uint8(76),Value::Uint8(77),Value::Uint8(78),Value::Uint8(79),Value::Uint8(80),Value::Uint8(81),Value::Uint8(82),Value::Uint8(83),Value::Uint8(84),Value::Uint8(85),Value::Uint8(86),Value::Uint8(87),Value::Uint8(88),Value::Uint8(89),Value::Uint8(90),Value::Uint8(91),Value::Uint8(92),Value::Uint8(93),Value::Uint8(94),Value::Uint8(95),Value::Uint8(96),Value::Uint8(97),Value::Uint8(98),Value::Uint8(99),Value::Uint8(100),Value::Uint8(101),Value::Uint8(102),Value::Uint8(103),Value::Uint8(104),Value::Uint8(105),Value::Uint8(106),Value::Uint8(108),Value::Uint8(109),Value::Uint8(110),Value::Uint8(111),Value::Uint8(112),Value::Uint8(113),Value::Uint8(114),Value::Uint8(115),Value::Uint8(116),Value::Uint8(117),Value::Uint8(118),Value::Uint8(119),Value::Uint8(120),Value::Uint8(121),Value::Uint8(122),Value::Uint8(123),Value::Uint8(124),Value::Uint8(125),Value::Uint8(126),Value::Uint8(127),Value::Uint8(128),Value::Uint8(129),Value::Uint8(130),Value::Uint8(131),Value::Uint8(132),Value::Uint8(133),Value::Uint8(134),Value::Uint8(135),Value::Uint8(136),Value::Uint8(137),Value::Uint8(138),Value::Uint8(139),Value::Uint8(141),Value::Uint8(142),Value::Uint8(143),Value::Uint8(144),Value::Uint8(145),Value::Uint8(146),Value::Uint8(147),Value::Uint8(148),Value::Uint8(149),Value::Uint8(150),Value::Uint8(151),Value::Uint8(152),Value::Uint8(153),Value::Uint8(154),Value::Uint8(155),Value::Uint8(156),Value::Uint8(157),Value::Uint8(158),Value::Uint8(159),Value::Uint8(160),Value::Uint8(161),Value::Uint8(162),Value::Uint8(163),Value::Uint8(164),Value::Uint8(165),Value::Uint8(166),Value::Uint8(167),Value::Uint8(168),Value::Uint8(169),Value::Uint8(170),Value::Uint8(171),Value::Uint8(172),Value::Uint8(174),Value::Uint8(175),Value::Uint8(176),Value::Uint8(177),Value::Uint8(178),Value::Uint8(179),Value::Uint8(180),Value::Uint8(181),Value::Uint8(182),Value::Uint8(183),Value::Uint8(184),Value::Uint8(185),Value::Uint8(186),Value::Uint8(187),Value::Uint8(188),Value::Uint8(189),Value::Uint8(190),Value::Uint8(191),Value::Uint8(192),Value::Uint8(193),Value::Uint8(194),Value::Uint8(195),Value::Uint8(196),Value::Uint8(197),Value::Uint8(198),Value::Uint8(199),Value::Uint8(200),Value::Uint8(201),Value::Uint8(202),Value::Uint8(203),Value::Uint8(204),Value::Uint8(205),Value::Uint8(207),Value::Uint8(208),Value::Uint8(209),Value::Uint8(210),Value::Uint8(211),Value::Uint8(212),Value::Uint8(213),Value::Uint8(214),Value::Uint8(215),Value::Uint8(216),Value::Uint8(217),Value::Uint8(218),Value::Uint8(219),Value::Uint8(220),Value::Uint8(221),Value::Uint8(222),Value::Uint8(223),Value::Uint8(224),Value::Uint8(225),Value::Uint8(226),Value::Uint8(227),Value::Uint8(228),Value::Uint8(229),Value::Uint8(230),Value::Uint8(231),Value::Uint8(232),Value::Uint8(233),Value::Uint8(234),Value::Uint8(235),Value::Uint8(236),Value::Uint8(237),Value::Uint8(238),Value::Uint8(240),Value::Uint8(241),Value::Uint8(242),Value::Uint8(243),Value::Uint8(244),Value::Uint8(245),Value::Uint8(246),Value::Uint8(247),Value::Uint8(248),Value::Uint8(249),Value::Uint8(250),Value::Uint8(251),Value::Uint8(252),Value::Uint8(253),Value::Uint8(254),Value::Uint8(255),Value::Uint8(0),Value::Uint8(1),Value::Uint8(2),Value::Uint8(3),Value::Uint8(4),Value::Uint8(5),Value::Uint8(6),Value::Uint8(7),Value::Uint8(8),Value::Uint8(9),Value::Uint8(10),Value::Uint8(11),Value::Uint8(12),Value::Uint8(13),Value::Uint8(14),Value::Uint8(15),Value::Uint8(17),Value::Uint8(18),Value::Uint8(19),Value::Uint8(20),Value::Uint8(21),Value::Uint8(22),Value::Uint8(23),Value::Uint8(24),Value::Uint8(25),Value::Uint8(26),Value::Uint8(27),Value::Uint8(28),Value::Uint8(29),Value::Uint8(30),Value::Uint8(31),Value::Uint8(32),Value::Uint8(33),Value::Uint8(34),Value::Uint8(35),Value::Uint8(36),Value::Uint8(37),Value::Uint8(38),Value::Uint8(39),Value::Uint8(40),Value::Uint8(41),Value::Uint8(42),Value::Uint8(43),Value::Uint8(44),Value::Uint8(45),Value::Uint8(46),Value::Uint8(47),Value::Uint8(48),Value::Uint8(50),Value::Uint8(51),Value::Uint8(52),Value::Uint8(53),Value::Uint8(54),Value::Uint8(55),Value::Uint8(56),Value::Uint8(57),Value::Uint8(58),Value::Uint8(59),Value::Uint8(60),Value::Uint8(61),Value::Uint8(62),Value::Uint8(63),Value::Uint8(64),Value::Uint8(65),Value::Uint8(66),Value::Uint8(67),Value::Uint8(68),Value::Uint8(69),Value::Uint8(70),Value::Uint8(71),Value::Uint8(72),Value::Uint8(73),Value::Uint8(74),Value::Uint8(75),Value::Uint8(76),Value::Uint8(77),Value::Uint8(78),Value::Uint8(79),Value::Uint8(80),Value::Uint8(81),Value::Uint8(83),Value::Uint8(84),Value::Uint8(85),Value::Uint8(86),Value::Uint8(87),Value::Uint8(88),Value::Uint8(89),Value::Uint8(90),Value::Uint8(91),Value::Uint8(92),Value::Uint8(93),Value::Uint8(94),Value::Uint8(95),Value::Uint8(96),Value::Uint8(97),Value::Uint8(98),Value::Uint8(99),Value::Uint8(100),Value::Uint8(101),Value::Uint8(102),Value::Uint8(103),Value::Uint8(104),Value::Uint8(105),Value::Uint8(106),Value::Uint8(107),Value::Uint8(108),Value::Uint8(109),Value::Uint8(110),Value::Uint8(111),Value::Uint8(112),Value::Uint8(113),Value::Uint8(114),Value::Uint8(116),Value::Uint8(117),Value::Uint8(118),Value::Uint8(119),Value::Uint8(120),Value::Uint8(121),Value::Uint8(122),Value::Uint8(123),Value::Uint8(124),Value::Uint8(125),Value::Uint8(126),Value::Uint8(127),Value::Uint8(128),Value::Uint8(129),Value::Uint8(130),Value::Uint8(131),Value::Uint8(132),Value::Uint8(133),Value::Uint8(134),Value::Uint8(135),Value::Uint8(136),Value::Uint8(137),Value::Uint8(138),Value::Uint8(139),Value::Uint8(140),Value::Uint8(141),Value::Uint8(142),Value::Uint8(143),Value::Uint8(144),Value::Uint8(145),Value::Uint8(146),Value::Uint8(147),Value::Uint8(149),Value::Uint8(150),Value::Uint8(151),Value::Uint8(152),Value::Uint8(153),Value::Uint8(154),Value::Uint8(155),Value::Uint8(156),Value::Uint8(157),Value::Uint8(158),Value::Uint8(159),Value::Uint8(160),Value::Uint8(161),Value::Uint8(162),Value::Uint8(163),Value::Uint8(164),Value::Uint8(165),Value::Uint8(166),Value::Uint8(167),Value::Uint8(168),Value::Uint8(169),Value::Uint8(170),Value::Uint8(171),Value::Uint8(172),Value::Uint8(173),Value::Uint8(174),Value::Uint8(175),Value::Uint8(176),Value::Uint8(177),Value::Uint8(178),Value::Uint8(179),Value::Uint8(180),Value::Uint8(182)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [216, 132, 83, 72, 99, 110, 115, 2, 211, 110, 129, 184, 240, 15, 209, 81, 157, 224, 10, 86, 131, 101, 153, 135, 206, 185, 150, 238, 37, 118, 54, 5]);
    let b = Schema::Progressive(Box::new(Schema::ByteList(usize::MAX)), vec![]);
    let bytes = Value::Bytes(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 182]);
    assert_eq!(b.decode(input).unwrap(), bytes);
    assert_eq!(b.encode(&bytes).unwrap().as_slice(), input);
    assert_eq!(b.hash_tree_root(&bytes).unwrap(), [216, 132, 83, 72, 99, 110, 115, 2, 211, 110, 129, 184, 240, 15, 209, 81, 157, 224, 10, 86, 131, 101, 153, 135, 206, 185, 150, 238, 37, 118, 54, 5]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [216, 132, 83, 72, 99, 110, 115, 2, 211, 110, 129, 184, 240, 15, 209, 81, 157, 224, 10, 86, 131, 101, 153, 135, 206, 185, 150, 238, 37, 118, 54, 5]);
}
#[test] fn vector_291() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint8), usize::MAX)), vec![]);
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 34];
    let expected = Value::Sequence(vec![Value::Uint8(1),Value::Uint8(2),Value::Uint8(3),Value::Uint8(4),Value::Uint8(5),Value::Uint8(6),Value::Uint8(7),Value::Uint8(8),Value::Uint8(9),Value::Uint8(10),Value::Uint8(11),Value::Uint8(12),Value::Uint8(13),Value::Uint8(14),Value::Uint8(15),Value::Uint8(16),Value::Uint8(17),Value::Uint8(18),Value::Uint8(19),Value::Uint8(20),Value::Uint8(21),Value::Uint8(22),Value::Uint8(23),Value::Uint8(24),Value::Uint8(25),Value::Uint8(26),Value::Uint8(27),Value::Uint8(28),Value::Uint8(29),Value::Uint8(30),Value::Uint8(31),Value::Uint8(32),Value::Uint8(34)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [223, 0, 116, 157, 62, 130, 217, 74, 115, 135, 8, 155, 215, 48, 82, 86, 26, 14, 241, 100, 88, 137, 45, 146, 129, 39, 122, 160, 22, 231, 161, 33]);
    let b = Schema::Progressive(Box::new(Schema::ByteList(usize::MAX)), vec![]);
    let bytes = Value::Bytes(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 34]);
    assert_eq!(b.decode(input).unwrap(), bytes);
    assert_eq!(b.encode(&bytes).unwrap().as_slice(), input);
    assert_eq!(b.hash_tree_root(&bytes).unwrap(), [223, 0, 116, 157, 62, 130, 217, 74, 115, 135, 8, 155, 215, 48, 82, 86, 26, 14, 241, 100, 88, 137, 45, 146, 129, 39, 122, 160, 22, 231, 161, 33]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [223, 0, 116, 157, 62, 130, 217, 74, 115, 135, 8, 155, 215, 48, 82, 86, 26, 14, 241, 100, 88, 137, 45, 146, 129, 39, 122, 160, 22, 231, 161, 33]);
}
#[test] fn vector_292() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint8), usize::MAX)), vec![]);
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 166];
    let expected = Value::Sequence(vec![Value::Uint8(1),Value::Uint8(2),Value::Uint8(3),Value::Uint8(4),Value::Uint8(5),Value::Uint8(6),Value::Uint8(7),Value::Uint8(8),Value::Uint8(9),Value::Uint8(10),Value::Uint8(11),Value::Uint8(12),Value::Uint8(13),Value::Uint8(14),Value::Uint8(15),Value::Uint8(16),Value::Uint8(17),Value::Uint8(18),Value::Uint8(19),Value::Uint8(20),Value::Uint8(21),Value::Uint8(22),Value::Uint8(23),Value::Uint8(24),Value::Uint8(25),Value::Uint8(26),Value::Uint8(27),Value::Uint8(28),Value::Uint8(29),Value::Uint8(30),Value::Uint8(31),Value::Uint8(32),Value::Uint8(34),Value::Uint8(35),Value::Uint8(36),Value::Uint8(37),Value::Uint8(38),Value::Uint8(39),Value::Uint8(40),Value::Uint8(41),Value::Uint8(42),Value::Uint8(43),Value::Uint8(44),Value::Uint8(45),Value::Uint8(46),Value::Uint8(47),Value::Uint8(48),Value::Uint8(49),Value::Uint8(50),Value::Uint8(51),Value::Uint8(52),Value::Uint8(53),Value::Uint8(54),Value::Uint8(55),Value::Uint8(56),Value::Uint8(57),Value::Uint8(58),Value::Uint8(59),Value::Uint8(60),Value::Uint8(61),Value::Uint8(62),Value::Uint8(63),Value::Uint8(64),Value::Uint8(65),Value::Uint8(67),Value::Uint8(68),Value::Uint8(69),Value::Uint8(70),Value::Uint8(71),Value::Uint8(72),Value::Uint8(73),Value::Uint8(74),Value::Uint8(75),Value::Uint8(76),Value::Uint8(77),Value::Uint8(78),Value::Uint8(79),Value::Uint8(80),Value::Uint8(81),Value::Uint8(82),Value::Uint8(83),Value::Uint8(84),Value::Uint8(85),Value::Uint8(86),Value::Uint8(87),Value::Uint8(88),Value::Uint8(89),Value::Uint8(90),Value::Uint8(91),Value::Uint8(92),Value::Uint8(93),Value::Uint8(94),Value::Uint8(95),Value::Uint8(96),Value::Uint8(97),Value::Uint8(98),Value::Uint8(100),Value::Uint8(101),Value::Uint8(102),Value::Uint8(103),Value::Uint8(104),Value::Uint8(105),Value::Uint8(106),Value::Uint8(107),Value::Uint8(108),Value::Uint8(109),Value::Uint8(110),Value::Uint8(111),Value::Uint8(112),Value::Uint8(113),Value::Uint8(114),Value::Uint8(115),Value::Uint8(116),Value::Uint8(117),Value::Uint8(118),Value::Uint8(119),Value::Uint8(120),Value::Uint8(121),Value::Uint8(122),Value::Uint8(123),Value::Uint8(124),Value::Uint8(125),Value::Uint8(126),Value::Uint8(127),Value::Uint8(128),Value::Uint8(129),Value::Uint8(130),Value::Uint8(131),Value::Uint8(133),Value::Uint8(134),Value::Uint8(135),Value::Uint8(136),Value::Uint8(137),Value::Uint8(138),Value::Uint8(139),Value::Uint8(140),Value::Uint8(141),Value::Uint8(142),Value::Uint8(143),Value::Uint8(144),Value::Uint8(145),Value::Uint8(146),Value::Uint8(147),Value::Uint8(148),Value::Uint8(149),Value::Uint8(150),Value::Uint8(151),Value::Uint8(152),Value::Uint8(153),Value::Uint8(154),Value::Uint8(155),Value::Uint8(156),Value::Uint8(157),Value::Uint8(158),Value::Uint8(159),Value::Uint8(160),Value::Uint8(161),Value::Uint8(162),Value::Uint8(163),Value::Uint8(164),Value::Uint8(166)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [233, 28, 90, 155, 139, 97, 152, 105, 72, 223, 196, 181, 163, 192, 255, 155, 114, 235, 27, 254, 75, 15, 4, 104, 171, 255, 248, 176, 244, 122, 185, 255]);
    let b = Schema::Progressive(Box::new(Schema::ByteList(usize::MAX)), vec![]);
    let bytes = Value::Bytes(vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 166]);
    assert_eq!(b.decode(input).unwrap(), bytes);
    assert_eq!(b.encode(&bytes).unwrap().as_slice(), input);
    assert_eq!(b.hash_tree_root(&bytes).unwrap(), [233, 28, 90, 155, 139, 97, 152, 105, 72, 223, 196, 181, 163, 192, 255, 155, 114, 235, 27, 254, 75, 15, 4, 104, 171, 255, 248, 176, 244, 122, 185, 255]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [233, 28, 90, 155, 139, 97, 152, 105, 72, 223, 196, 181, 163, 192, 255, 155, 114, 235, 27, 254, 75, 15, 4, 104, 171, 255, 248, 176, 244, 122, 185, 255]);
}
#[test] fn vector_293() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint8), usize::MAX)), vec![]);
    let input: &[u8] = &[1];
    let expected = Value::Sequence(vec![Value::Uint8(1)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [144, 94, 251, 81, 194, 118, 76, 44, 122, 78, 251, 5, 72, 227, 114, 86, 157, 240, 109, 184, 33, 21, 195, 177, 137, 108, 24, 102, 50, 243, 254, 91]);
    let b = Schema::Progressive(Box::new(Schema::ByteList(usize::MAX)), vec![]);
    let bytes = Value::Bytes(vec![1]);
    assert_eq!(b.decode(input).unwrap(), bytes);
    assert_eq!(b.encode(&bytes).unwrap().as_slice(), input);
    assert_eq!(b.hash_tree_root(&bytes).unwrap(), [144, 94, 251, 81, 194, 118, 76, 44, 122, 78, 251, 5, 72, 227, 114, 86, 157, 240, 109, 184, 33, 21, 195, 177, 137, 108, 24, 102, 50, 243, 254, 91]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [144, 94, 251, 81, 194, 118, 76, 44, 122, 78, 251, 5, 72, 227, 114, 86, 157, 240, 109, 184, 33, 21, 195, 177, 137, 108, 24, 102, 50, 243, 254, 91]);
}
#[test] fn vector_294() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])), usize::MAX)), vec![]);
    let input: &[u8] = &[1, 0, 2, 3, 0, 4];
    let expected = Value::Sequence(vec![Value::Sequence(vec![Value::Uint16(1),Value::Uint8(2)]),Value::Sequence(vec![Value::Uint16(3),Value::Uint8(4)])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [168, 146, 213, 212, 240, 239, 155, 31, 78, 12, 63, 159, 217, 97, 127, 6, 212, 5, 86, 29, 86, 246, 118, 220, 217, 222, 34, 139, 47, 188, 190, 89]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [168, 146, 213, 212, 240, 239, 155, 31, 78, 12, 63, 159, 217, 97, 127, 6, 212, 5, 86, 29, 86, 246, 118, 220, 217, 222, 34, 139, 47, 188, 190, 89]);
}
#[test] fn vector_295() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), 3)), vec![]);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(1),Value::Uint64(2),Value::Uint64(3)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [126, 10, 222, 204, 234, 139, 23, 240, 124, 61, 21, 49, 164, 20, 208, 177, 242, 85, 67, 213, 221, 213, 25, 96, 76, 227, 13, 90, 248, 59, 24, 89]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [126, 10, 222, 204, 234, 139, 23, 240, 124, 61, 21, 49, 164, 20, 208, 177, 242, 85, 67, 213, 221, 213, 25, 96, 76, 227, 13, 90, 248, 59, 24, 89]);
}
#[test] fn vector_296() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(1),Value::Uint64(2),Value::Uint64(3)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [126, 10, 222, 204, 234, 139, 23, 240, 124, 61, 21, 49, 164, 20, 208, 177, 242, 85, 67, 213, 221, 213, 25, 96, 76, 227, 13, 90, 248, 59, 24, 89]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [126, 10, 222, 204, 234, 139, 23, 240, 124, 61, 21, 49, 164, 20, 208, 177, 242, 85, 67, 213, 221, 213, 25, 96, 76, 227, 13, 90, 248, 59, 24, 89]);
}
#[test] fn vector_297() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::ByteVector(32)), usize::MAX)), vec![]);
    let input: &[u8] = &[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6];
    let expected = Value::Sequence(vec![Value::Bytes(vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]),Value::Bytes(vec![2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2]),Value::Bytes(vec![3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3]),Value::Bytes(vec![4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4]),Value::Bytes(vec![5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5]),Value::Bytes(vec![6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [105, 11, 235, 127, 7, 94, 45, 201, 22, 153, 170, 62, 233, 53, 70, 135, 119, 41, 35, 136, 156, 231, 85, 69, 140, 180, 5, 174, 149, 227, 64, 85]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [105, 11, 235, 127, 7, 94, 45, 201, 22, 153, 170, 62, 233, 53, 70, 135, 119, 41, 35, 136, 156, 231, 85, 69, 140, 180, 5, 174, 149, 227, 64, 85]);
}
#[test] fn vector_298() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::ByteVector(32)), usize::MAX)), vec![]);
    let input: &[u8] = &[];
    let expected = Value::Sequence(vec![]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_299() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::ByteVector(32)), usize::MAX)), vec![]);
    let input: &[u8] = &[170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170];
    let expected = Value::Sequence(vec![Value::Bytes(vec![170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [187, 147, 181, 78, 100, 13, 139, 178, 37, 112, 101, 59, 240, 66, 61, 241, 110, 148, 251, 58, 22, 82, 233, 238, 123, 33, 142, 95, 168, 234, 175, 92]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [187, 147, 181, 78, 100, 13, 139, 178, 37, 112, 101, 59, 240, 66, 61, 241, 110, 148, 251, 58, 22, 82, 233, 238, 123, 33, 142, 95, 168, 234, 175, 92]);
}
#[test] fn vector_300() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(0),Value::Uint64(1),Value::Uint64(2),Value::Uint64(3)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [251, 17, 155, 221, 169, 109, 142, 191, 89, 181, 17, 219, 102, 252, 25, 164, 15, 79, 21, 67, 165, 170, 135, 216, 217, 180, 81, 150, 85, 168, 237, 169]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [251, 17, 155, 221, 169, 109, 142, 191, 89, 181, 17, 219, 102, 252, 25, 164, 15, 79, 21, 67, 165, 170, 135, 216, 217, 180, 81, 150, 85, 168, 237, 169]);
}
#[test] fn vector_301() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 11, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 13, 0, 0, 0, 0, 0, 0, 0, 14, 0, 0, 0, 0, 0, 0, 0, 15, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 17, 0, 0, 0, 0, 0, 0, 0, 18, 0, 0, 0, 0, 0, 0, 0, 19, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(0),Value::Uint64(1),Value::Uint64(2),Value::Uint64(3),Value::Uint64(4),Value::Uint64(5),Value::Uint64(6),Value::Uint64(7),Value::Uint64(8),Value::Uint64(9),Value::Uint64(10),Value::Uint64(11),Value::Uint64(12),Value::Uint64(13),Value::Uint64(14),Value::Uint64(15),Value::Uint64(16),Value::Uint64(17),Value::Uint64(18),Value::Uint64(19)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [25, 87, 209, 27, 43, 206, 62, 240, 199, 40, 114, 252, 166, 250, 76, 255, 172, 194, 126, 96, 28, 145, 184, 138, 184, 230, 178, 142, 235, 198, 82, 92]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [25, 87, 209, 27, 43, 206, 62, 240, 199, 40, 114, 252, 166, 250, 76, 255, 172, 194, 126, 96, 28, 145, 184, 138, 184, 230, 178, 142, 235, 198, 82, 92]);
}
#[test] fn vector_302() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 11, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 13, 0, 0, 0, 0, 0, 0, 0, 14, 0, 0, 0, 0, 0, 0, 0, 15, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 17, 0, 0, 0, 0, 0, 0, 0, 18, 0, 0, 0, 0, 0, 0, 0, 19, 0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0, 0, 0, 0, 0, 21, 0, 0, 0, 0, 0, 0, 0, 22, 0, 0, 0, 0, 0, 0, 0, 23, 0, 0, 0, 0, 0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 25, 0, 0, 0, 0, 0, 0, 0, 26, 0, 0, 0, 0, 0, 0, 0, 27, 0, 0, 0, 0, 0, 0, 0, 28, 0, 0, 0, 0, 0, 0, 0, 29, 0, 0, 0, 0, 0, 0, 0, 30, 0, 0, 0, 0, 0, 0, 0, 31, 0, 0, 0, 0, 0, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 33, 0, 0, 0, 0, 0, 0, 0, 34, 0, 0, 0, 0, 0, 0, 0, 35, 0, 0, 0, 0, 0, 0, 0, 36, 0, 0, 0, 0, 0, 0, 0, 37, 0, 0, 0, 0, 0, 0, 0, 38, 0, 0, 0, 0, 0, 0, 0, 39, 0, 0, 0, 0, 0, 0, 0, 40, 0, 0, 0, 0, 0, 0, 0, 41, 0, 0, 0, 0, 0, 0, 0, 42, 0, 0, 0, 0, 0, 0, 0, 43, 0, 0, 0, 0, 0, 0, 0, 44, 0, 0, 0, 0, 0, 0, 0, 45, 0, 0, 0, 0, 0, 0, 0, 46, 0, 0, 0, 0, 0, 0, 0, 47, 0, 0, 0, 0, 0, 0, 0, 48, 0, 0, 0, 0, 0, 0, 0, 49, 0, 0, 0, 0, 0, 0, 0, 50, 0, 0, 0, 0, 0, 0, 0, 51, 0, 0, 0, 0, 0, 0, 0, 52, 0, 0, 0, 0, 0, 0, 0, 53, 0, 0, 0, 0, 0, 0, 0, 54, 0, 0, 0, 0, 0, 0, 0, 55, 0, 0, 0, 0, 0, 0, 0, 56, 0, 0, 0, 0, 0, 0, 0, 57, 0, 0, 0, 0, 0, 0, 0, 58, 0, 0, 0, 0, 0, 0, 0, 59, 0, 0, 0, 0, 0, 0, 0, 60, 0, 0, 0, 0, 0, 0, 0, 61, 0, 0, 0, 0, 0, 0, 0, 62, 0, 0, 0, 0, 0, 0, 0, 63, 0, 0, 0, 0, 0, 0, 0, 64, 0, 0, 0, 0, 0, 0, 0, 65, 0, 0, 0, 0, 0, 0, 0, 66, 0, 0, 0, 0, 0, 0, 0, 67, 0, 0, 0, 0, 0, 0, 0, 68, 0, 0, 0, 0, 0, 0, 0, 69, 0, 0, 0, 0, 0, 0, 0, 70, 0, 0, 0, 0, 0, 0, 0, 71, 0, 0, 0, 0, 0, 0, 0, 72, 0, 0, 0, 0, 0, 0, 0, 73, 0, 0, 0, 0, 0, 0, 0, 74, 0, 0, 0, 0, 0, 0, 0, 75, 0, 0, 0, 0, 0, 0, 0, 76, 0, 0, 0, 0, 0, 0, 0, 77, 0, 0, 0, 0, 0, 0, 0, 78, 0, 0, 0, 0, 0, 0, 0, 79, 0, 0, 0, 0, 0, 0, 0, 80, 0, 0, 0, 0, 0, 0, 0, 81, 0, 0, 0, 0, 0, 0, 0, 82, 0, 0, 0, 0, 0, 0, 0, 83, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(0),Value::Uint64(1),Value::Uint64(2),Value::Uint64(3),Value::Uint64(4),Value::Uint64(5),Value::Uint64(6),Value::Uint64(7),Value::Uint64(8),Value::Uint64(9),Value::Uint64(10),Value::Uint64(11),Value::Uint64(12),Value::Uint64(13),Value::Uint64(14),Value::Uint64(15),Value::Uint64(16),Value::Uint64(17),Value::Uint64(18),Value::Uint64(19),Value::Uint64(20),Value::Uint64(21),Value::Uint64(22),Value::Uint64(23),Value::Uint64(24),Value::Uint64(25),Value::Uint64(26),Value::Uint64(27),Value::Uint64(28),Value::Uint64(29),Value::Uint64(30),Value::Uint64(31),Value::Uint64(32),Value::Uint64(33),Value::Uint64(34),Value::Uint64(35),Value::Uint64(36),Value::Uint64(37),Value::Uint64(38),Value::Uint64(39),Value::Uint64(40),Value::Uint64(41),Value::Uint64(42),Value::Uint64(43),Value::Uint64(44),Value::Uint64(45),Value::Uint64(46),Value::Uint64(47),Value::Uint64(48),Value::Uint64(49),Value::Uint64(50),Value::Uint64(51),Value::Uint64(52),Value::Uint64(53),Value::Uint64(54),Value::Uint64(55),Value::Uint64(56),Value::Uint64(57),Value::Uint64(58),Value::Uint64(59),Value::Uint64(60),Value::Uint64(61),Value::Uint64(62),Value::Uint64(63),Value::Uint64(64),Value::Uint64(65),Value::Uint64(66),Value::Uint64(67),Value::Uint64(68),Value::Uint64(69),Value::Uint64(70),Value::Uint64(71),Value::Uint64(72),Value::Uint64(73),Value::Uint64(74),Value::Uint64(75),Value::Uint64(76),Value::Uint64(77),Value::Uint64(78),Value::Uint64(79),Value::Uint64(80),Value::Uint64(81),Value::Uint64(82),Value::Uint64(83)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [118, 92, 211, 248, 82, 99, 56, 47, 114, 188, 247, 130, 221, 128, 3, 142, 201, 24, 66, 6, 253, 222, 158, 8, 114, 245, 236, 64, 37, 237, 153, 47]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [118, 92, 211, 248, 82, 99, 56, 47, 114, 188, 247, 130, 221, 128, 3, 142, 201, 24, 66, 6, 253, 222, 158, 8, 114, 245, 236, 64, 37, 237, 153, 47]);
}
#[test] fn vector_303() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 11, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 13, 0, 0, 0, 0, 0, 0, 0, 14, 0, 0, 0, 0, 0, 0, 0, 15, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 17, 0, 0, 0, 0, 0, 0, 0, 18, 0, 0, 0, 0, 0, 0, 0, 19, 0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0, 0, 0, 0, 0, 21, 0, 0, 0, 0, 0, 0, 0, 22, 0, 0, 0, 0, 0, 0, 0, 23, 0, 0, 0, 0, 0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 25, 0, 0, 0, 0, 0, 0, 0, 26, 0, 0, 0, 0, 0, 0, 0, 27, 0, 0, 0, 0, 0, 0, 0, 28, 0, 0, 0, 0, 0, 0, 0, 29, 0, 0, 0, 0, 0, 0, 0, 30, 0, 0, 0, 0, 0, 0, 0, 31, 0, 0, 0, 0, 0, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 33, 0, 0, 0, 0, 0, 0, 0, 34, 0, 0, 0, 0, 0, 0, 0, 35, 0, 0, 0, 0, 0, 0, 0, 36, 0, 0, 0, 0, 0, 0, 0, 37, 0, 0, 0, 0, 0, 0, 0, 38, 0, 0, 0, 0, 0, 0, 0, 39, 0, 0, 0, 0, 0, 0, 0, 40, 0, 0, 0, 0, 0, 0, 0, 41, 0, 0, 0, 0, 0, 0, 0, 42, 0, 0, 0, 0, 0, 0, 0, 43, 0, 0, 0, 0, 0, 0, 0, 44, 0, 0, 0, 0, 0, 0, 0, 45, 0, 0, 0, 0, 0, 0, 0, 46, 0, 0, 0, 0, 0, 0, 0, 47, 0, 0, 0, 0, 0, 0, 0, 48, 0, 0, 0, 0, 0, 0, 0, 49, 0, 0, 0, 0, 0, 0, 0, 50, 0, 0, 0, 0, 0, 0, 0, 51, 0, 0, 0, 0, 0, 0, 0, 52, 0, 0, 0, 0, 0, 0, 0, 53, 0, 0, 0, 0, 0, 0, 0, 54, 0, 0, 0, 0, 0, 0, 0, 55, 0, 0, 0, 0, 0, 0, 0, 56, 0, 0, 0, 0, 0, 0, 0, 57, 0, 0, 0, 0, 0, 0, 0, 58, 0, 0, 0, 0, 0, 0, 0, 59, 0, 0, 0, 0, 0, 0, 0, 60, 0, 0, 0, 0, 0, 0, 0, 61, 0, 0, 0, 0, 0, 0, 0, 62, 0, 0, 0, 0, 0, 0, 0, 63, 0, 0, 0, 0, 0, 0, 0, 64, 0, 0, 0, 0, 0, 0, 0, 65, 0, 0, 0, 0, 0, 0, 0, 66, 0, 0, 0, 0, 0, 0, 0, 67, 0, 0, 0, 0, 0, 0, 0, 68, 0, 0, 0, 0, 0, 0, 0, 69, 0, 0, 0, 0, 0, 0, 0, 70, 0, 0, 0, 0, 0, 0, 0, 71, 0, 0, 0, 0, 0, 0, 0, 72, 0, 0, 0, 0, 0, 0, 0, 73, 0, 0, 0, 0, 0, 0, 0, 74, 0, 0, 0, 0, 0, 0, 0, 75, 0, 0, 0, 0, 0, 0, 0, 76, 0, 0, 0, 0, 0, 0, 0, 77, 0, 0, 0, 0, 0, 0, 0, 78, 0, 0, 0, 0, 0, 0, 0, 79, 0, 0, 0, 0, 0, 0, 0, 80, 0, 0, 0, 0, 0, 0, 0, 81, 0, 0, 0, 0, 0, 0, 0, 82, 0, 0, 0, 0, 0, 0, 0, 83, 0, 0, 0, 0, 0, 0, 0, 84, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(0),Value::Uint64(1),Value::Uint64(2),Value::Uint64(3),Value::Uint64(4),Value::Uint64(5),Value::Uint64(6),Value::Uint64(7),Value::Uint64(8),Value::Uint64(9),Value::Uint64(10),Value::Uint64(11),Value::Uint64(12),Value::Uint64(13),Value::Uint64(14),Value::Uint64(15),Value::Uint64(16),Value::Uint64(17),Value::Uint64(18),Value::Uint64(19),Value::Uint64(20),Value::Uint64(21),Value::Uint64(22),Value::Uint64(23),Value::Uint64(24),Value::Uint64(25),Value::Uint64(26),Value::Uint64(27),Value::Uint64(28),Value::Uint64(29),Value::Uint64(30),Value::Uint64(31),Value::Uint64(32),Value::Uint64(33),Value::Uint64(34),Value::Uint64(35),Value::Uint64(36),Value::Uint64(37),Value::Uint64(38),Value::Uint64(39),Value::Uint64(40),Value::Uint64(41),Value::Uint64(42),Value::Uint64(43),Value::Uint64(44),Value::Uint64(45),Value::Uint64(46),Value::Uint64(47),Value::Uint64(48),Value::Uint64(49),Value::Uint64(50),Value::Uint64(51),Value::Uint64(52),Value::Uint64(53),Value::Uint64(54),Value::Uint64(55),Value::Uint64(56),Value::Uint64(57),Value::Uint64(58),Value::Uint64(59),Value::Uint64(60),Value::Uint64(61),Value::Uint64(62),Value::Uint64(63),Value::Uint64(64),Value::Uint64(65),Value::Uint64(66),Value::Uint64(67),Value::Uint64(68),Value::Uint64(69),Value::Uint64(70),Value::Uint64(71),Value::Uint64(72),Value::Uint64(73),Value::Uint64(74),Value::Uint64(75),Value::Uint64(76),Value::Uint64(77),Value::Uint64(78),Value::Uint64(79),Value::Uint64(80),Value::Uint64(81),Value::Uint64(82),Value::Uint64(83),Value::Uint64(84)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [68, 20, 159, 132, 185, 137, 145, 135, 210, 6, 55, 138, 181, 155, 136, 231, 229, 158, 189, 62, 216, 79, 217, 91, 75, 43, 165, 139, 8, 249, 128, 36]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [68, 20, 159, 132, 185, 137, 145, 135, 210, 6, 55, 138, 181, 155, 136, 231, 229, 158, 189, 62, 216, 79, 217, 91, 75, 43, 165, 139, 8, 249, 128, 36]);
}
#[test] fn vector_304() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(0),Value::Uint64(1),Value::Uint64(2),Value::Uint64(3),Value::Uint64(4)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [181, 45, 169, 134, 216, 196, 74, 197, 141, 67, 213, 77, 90, 111, 39, 54, 51, 99, 173, 9, 225, 36, 157, 33, 28, 56, 194, 28, 82, 33, 229, 244]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [181, 45, 169, 134, 216, 196, 74, 197, 141, 67, 213, 77, 90, 111, 39, 54, 51, 99, 173, 9, 225, 36, 157, 33, 28, 56, 194, 28, 82, 33, 229, 244]);
}
#[test] fn vector_305() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 11, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 13, 0, 0, 0, 0, 0, 0, 0, 14, 0, 0, 0, 0, 0, 0, 0, 15, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 17, 0, 0, 0, 0, 0, 0, 0, 18, 0, 0, 0, 0, 0, 0, 0, 19, 0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(0),Value::Uint64(1),Value::Uint64(2),Value::Uint64(3),Value::Uint64(4),Value::Uint64(5),Value::Uint64(6),Value::Uint64(7),Value::Uint64(8),Value::Uint64(9),Value::Uint64(10),Value::Uint64(11),Value::Uint64(12),Value::Uint64(13),Value::Uint64(14),Value::Uint64(15),Value::Uint64(16),Value::Uint64(17),Value::Uint64(18),Value::Uint64(19),Value::Uint64(20)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [134, 168, 206, 151, 73, 2, 19, 121, 186, 122, 243, 26, 197, 214, 243, 179, 62, 14, 7, 145, 165, 201, 187, 46, 0, 88, 15, 232, 214, 174, 177, 23]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [134, 168, 206, 151, 73, 2, 19, 121, 186, 122, 243, 26, 197, 214, 243, 179, 62, 14, 7, 145, 165, 201, 187, 46, 0, 88, 15, 232, 214, 174, 177, 23]);
}
#[test] fn vector_306() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(1)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [144, 94, 251, 81, 194, 118, 76, 44, 122, 78, 251, 5, 72, 227, 114, 86, 157, 240, 109, 184, 33, 21, 195, 177, 137, 108, 24, 102, 50, 243, 254, 91]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [144, 94, 251, 81, 194, 118, 76, 44, 122, 78, 251, 5, 72, 227, 114, 86, 157, 240, 109, 184, 33, 21, 195, 177, 137, 108, 24, 102, 50, 243, 254, 91]);
}
#[test] fn vector_307() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint16), usize::MAX)), vec![])), usize::MAX)), vec![]);
    let input: &[u8] = &[12, 0, 0, 0, 16, 0, 0, 0, 16, 0, 0, 0, 1, 0, 2, 0, 3, 0, 4, 0, 5, 0];
    let expected = Value::Sequence(vec![Value::Sequence(vec![Value::Uint16(1),Value::Uint16(2)]),Value::Sequence(vec![]),Value::Sequence(vec![Value::Uint16(3),Value::Uint16(4),Value::Uint16(5)])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [208, 223, 111, 234, 131, 32, 243, 148, 176, 214, 103, 56, 97, 18, 80, 105, 48, 42, 179, 57, 187, 216, 9, 121, 220, 65, 217, 152, 88, 29, 58, 131]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [208, 223, 111, 234, 131, 32, 243, 148, 176, 214, 103, 56, 97, 18, 80, 105, 48, 42, 179, 57, 187, 216, 9, 121, 220, 65, 217, 152, 88, 29, 58, 131]);
}
#[test] fn vector_308() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::ByteVector(32)), usize::MAX)), vec![]);
    let input: &[u8] = &[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5];
    let expected = Value::Sequence(vec![Value::Bytes(vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]),Value::Bytes(vec![2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2]),Value::Bytes(vec![3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3]),Value::Bytes(vec![4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4]),Value::Bytes(vec![5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [24, 56, 134, 232, 27, 46, 136, 125, 89, 96, 178, 250, 73, 179, 70, 78, 171, 238, 98, 236, 85, 255, 94, 110, 230, 247, 224, 73, 93, 138, 1, 209]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [24, 56, 134, 232, 27, 46, 136, 125, 89, 96, 178, 250, 73, 179, 70, 78, 171, 238, 98, 236, 85, 255, 94, 110, 230, 247, 224, 73, 93, 138, 1, 209]);
}
#[test] fn vector_309() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::ByteVector(32)), usize::MAX)), vec![]);
    let input: &[u8] = &[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21];
    let expected = Value::Sequence(vec![Value::Bytes(vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]),Value::Bytes(vec![2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2]),Value::Bytes(vec![3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3]),Value::Bytes(vec![4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4]),Value::Bytes(vec![5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5]),Value::Bytes(vec![6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6]),Value::Bytes(vec![7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7]),Value::Bytes(vec![8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8]),Value::Bytes(vec![9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9]),Value::Bytes(vec![10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10]),Value::Bytes(vec![11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11]),Value::Bytes(vec![12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12]),Value::Bytes(vec![13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13]),Value::Bytes(vec![14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14]),Value::Bytes(vec![15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15]),Value::Bytes(vec![16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16]),Value::Bytes(vec![17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17]),Value::Bytes(vec![18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18]),Value::Bytes(vec![19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19]),Value::Bytes(vec![20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20]),Value::Bytes(vec![21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [147, 88, 150, 51, 241, 10, 30, 143, 229, 27, 239, 4, 129, 115, 28, 124, 25, 215, 168, 114, 105, 18, 123, 108, 106, 25, 114, 6, 104, 238, 71, 218]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [147, 88, 150, 51, 241, 10, 30, 143, 229, 27, 239, 4, 129, 115, 28, 124, 25, 215, 168, 114, 105, 18, 123, 108, 106, 25, 114, 6, 104, 238, 71, 218]);
}
#[test] fn vector_310() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::ByteVector(32)), usize::MAX)), vec![]);
    let input: &[u8] = &[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22];
    let expected = Value::Sequence(vec![Value::Bytes(vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]),Value::Bytes(vec![2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2]),Value::Bytes(vec![3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3]),Value::Bytes(vec![4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4]),Value::Bytes(vec![5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5]),Value::Bytes(vec![6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6]),Value::Bytes(vec![7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7]),Value::Bytes(vec![8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8]),Value::Bytes(vec![9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9]),Value::Bytes(vec![10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10]),Value::Bytes(vec![11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11]),Value::Bytes(vec![12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12, 12]),Value::Bytes(vec![13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13]),Value::Bytes(vec![14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14]),Value::Bytes(vec![15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15]),Value::Bytes(vec![16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16, 16]),Value::Bytes(vec![17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17]),Value::Bytes(vec![18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18]),Value::Bytes(vec![19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19, 19]),Value::Bytes(vec![20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20, 20]),Value::Bytes(vec![21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21]),Value::Bytes(vec![22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [231, 155, 220, 218, 78, 88, 221, 9, 196, 184, 85, 150, 78, 31, 28, 1, 201, 158, 33, 91, 110, 1, 96, 47, 83, 2, 118, 62, 255, 175, 134, 55]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [231, 155, 220, 218, 78, 88, 221, 9, 196, 184, 85, 150, 78, 31, 28, 1, 201, 158, 33, 91, 110, 1, 96, 47, 83, 2, 118, 62, 255, 175, 134, 55]);
}
#[test] fn vector_311() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 11, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 13, 0, 0, 0, 0, 0, 0, 0, 14, 0, 0, 0, 0, 0, 0, 0, 15, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 17, 0, 0, 0, 0, 0, 0, 0, 18, 0, 0, 0, 0, 0, 0, 0, 19, 0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0, 0, 0, 0, 0, 21, 0, 0, 0, 0, 0, 0, 0, 22, 0, 0, 0, 0, 0, 0, 0, 23, 0, 0, 0, 0, 0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 25, 0, 0, 0, 0, 0, 0, 0, 26, 0, 0, 0, 0, 0, 0, 0, 27, 0, 0, 0, 0, 0, 0, 0, 28, 0, 0, 0, 0, 0, 0, 0, 29, 0, 0, 0, 0, 0, 0, 0, 30, 0, 0, 0, 0, 0, 0, 0, 31, 0, 0, 0, 0, 0, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 33, 0, 0, 0, 0, 0, 0, 0, 34, 0, 0, 0, 0, 0, 0, 0, 35, 0, 0, 0, 0, 0, 0, 0, 36, 0, 0, 0, 0, 0, 0, 0, 37, 0, 0, 0, 0, 0, 0, 0, 38, 0, 0, 0, 0, 0, 0, 0, 39, 0, 0, 0, 0, 0, 0, 0, 40, 0, 0, 0, 0, 0, 0, 0, 41, 0, 0, 0, 0, 0, 0, 0, 42, 0, 0, 0, 0, 0, 0, 0, 43, 0, 0, 0, 0, 0, 0, 0, 44, 0, 0, 0, 0, 0, 0, 0, 45, 0, 0, 0, 0, 0, 0, 0, 46, 0, 0, 0, 0, 0, 0, 0, 47, 0, 0, 0, 0, 0, 0, 0, 48, 0, 0, 0, 0, 0, 0, 0, 49, 0, 0, 0, 0, 0, 0, 0, 50, 0, 0, 0, 0, 0, 0, 0, 51, 0, 0, 0, 0, 0, 0, 0, 52, 0, 0, 0, 0, 0, 0, 0, 53, 0, 0, 0, 0, 0, 0, 0, 54, 0, 0, 0, 0, 0, 0, 0, 55, 0, 0, 0, 0, 0, 0, 0, 56, 0, 0, 0, 0, 0, 0, 0, 57, 0, 0, 0, 0, 0, 0, 0, 58, 0, 0, 0, 0, 0, 0, 0, 59, 0, 0, 0, 0, 0, 0, 0, 60, 0, 0, 0, 0, 0, 0, 0, 61, 0, 0, 0, 0, 0, 0, 0, 62, 0, 0, 0, 0, 0, 0, 0, 63, 0, 0, 0, 0, 0, 0, 0, 64, 0, 0, 0, 0, 0, 0, 0, 65, 0, 0, 0, 0, 0, 0, 0, 66, 0, 0, 0, 0, 0, 0, 0, 67, 0, 0, 0, 0, 0, 0, 0, 68, 0, 0, 0, 0, 0, 0, 0, 69, 0, 0, 0, 0, 0, 0, 0, 70, 0, 0, 0, 0, 0, 0, 0, 71, 0, 0, 0, 0, 0, 0, 0, 72, 0, 0, 0, 0, 0, 0, 0, 73, 0, 0, 0, 0, 0, 0, 0, 74, 0, 0, 0, 0, 0, 0, 0, 75, 0, 0, 0, 0, 0, 0, 0, 76, 0, 0, 0, 0, 0, 0, 0, 77, 0, 0, 0, 0, 0, 0, 0, 78, 0, 0, 0, 0, 0, 0, 0, 79, 0, 0, 0, 0, 0, 0, 0, 80, 0, 0, 0, 0, 0, 0, 0, 81, 0, 0, 0, 0, 0, 0, 0, 82, 0, 0, 0, 0, 0, 0, 0, 83, 0, 0, 0, 0, 0, 0, 0, 84, 0, 0, 0, 0, 0, 0, 0, 85, 0, 0, 0, 0, 0, 0, 0, 86, 0, 0, 0, 0, 0, 0, 0, 87, 0, 0, 0, 0, 0, 0, 0, 88, 0, 0, 0, 0, 0, 0, 0, 89, 0, 0, 0, 0, 0, 0, 0, 90, 0, 0, 0, 0, 0, 0, 0, 91, 0, 0, 0, 0, 0, 0, 0, 92, 0, 0, 0, 0, 0, 0, 0, 93, 0, 0, 0, 0, 0, 0, 0, 94, 0, 0, 0, 0, 0, 0, 0, 95, 0, 0, 0, 0, 0, 0, 0, 96, 0, 0, 0, 0, 0, 0, 0, 97, 0, 0, 0, 0, 0, 0, 0, 98, 0, 0, 0, 0, 0, 0, 0, 99, 0, 0, 0, 0, 0, 0, 0, 100, 0, 0, 0, 0, 0, 0, 0, 101, 0, 0, 0, 0, 0, 0, 0, 102, 0, 0, 0, 0, 0, 0, 0, 103, 0, 0, 0, 0, 0, 0, 0, 104, 0, 0, 0, 0, 0, 0, 0, 105, 0, 0, 0, 0, 0, 0, 0, 106, 0, 0, 0, 0, 0, 0, 0, 107, 0, 0, 0, 0, 0, 0, 0, 108, 0, 0, 0, 0, 0, 0, 0, 109, 0, 0, 0, 0, 0, 0, 0, 110, 0, 0, 0, 0, 0, 0, 0, 111, 0, 0, 0, 0, 0, 0, 0, 112, 0, 0, 0, 0, 0, 0, 0, 113, 0, 0, 0, 0, 0, 0, 0, 114, 0, 0, 0, 0, 0, 0, 0, 115, 0, 0, 0, 0, 0, 0, 0, 116, 0, 0, 0, 0, 0, 0, 0, 117, 0, 0, 0, 0, 0, 0, 0, 118, 0, 0, 0, 0, 0, 0, 0, 119, 0, 0, 0, 0, 0, 0, 0, 120, 0, 0, 0, 0, 0, 0, 0, 121, 0, 0, 0, 0, 0, 0, 0, 122, 0, 0, 0, 0, 0, 0, 0, 123, 0, 0, 0, 0, 0, 0, 0, 124, 0, 0, 0, 0, 0, 0, 0, 125, 0, 0, 0, 0, 0, 0, 0, 126, 0, 0, 0, 0, 0, 0, 0, 127, 0, 0, 0, 0, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 129, 0, 0, 0, 0, 0, 0, 0, 130, 0, 0, 0, 0, 0, 0, 0, 131, 0, 0, 0, 0, 0, 0, 0, 132, 0, 0, 0, 0, 0, 0, 0, 133, 0, 0, 0, 0, 0, 0, 0, 134, 0, 0, 0, 0, 0, 0, 0, 135, 0, 0, 0, 0, 0, 0, 0, 136, 0, 0, 0, 0, 0, 0, 0, 137, 0, 0, 0, 0, 0, 0, 0, 138, 0, 0, 0, 0, 0, 0, 0, 139, 0, 0, 0, 0, 0, 0, 0, 140, 0, 0, 0, 0, 0, 0, 0, 141, 0, 0, 0, 0, 0, 0, 0, 142, 0, 0, 0, 0, 0, 0, 0, 143, 0, 0, 0, 0, 0, 0, 0, 144, 0, 0, 0, 0, 0, 0, 0, 145, 0, 0, 0, 0, 0, 0, 0, 146, 0, 0, 0, 0, 0, 0, 0, 147, 0, 0, 0, 0, 0, 0, 0, 148, 0, 0, 0, 0, 0, 0, 0, 149, 0, 0, 0, 0, 0, 0, 0, 150, 0, 0, 0, 0, 0, 0, 0, 151, 0, 0, 0, 0, 0, 0, 0, 152, 0, 0, 0, 0, 0, 0, 0, 153, 0, 0, 0, 0, 0, 0, 0, 154, 0, 0, 0, 0, 0, 0, 0, 155, 0, 0, 0, 0, 0, 0, 0, 156, 0, 0, 0, 0, 0, 0, 0, 157, 0, 0, 0, 0, 0, 0, 0, 158, 0, 0, 0, 0, 0, 0, 0, 159, 0, 0, 0, 0, 0, 0, 0, 160, 0, 0, 0, 0, 0, 0, 0, 161, 0, 0, 0, 0, 0, 0, 0, 162, 0, 0, 0, 0, 0, 0, 0, 163, 0, 0, 0, 0, 0, 0, 0, 164, 0, 0, 0, 0, 0, 0, 0, 165, 0, 0, 0, 0, 0, 0, 0, 166, 0, 0, 0, 0, 0, 0, 0, 167, 0, 0, 0, 0, 0, 0, 0, 168, 0, 0, 0, 0, 0, 0, 0, 169, 0, 0, 0, 0, 0, 0, 0, 170, 0, 0, 0, 0, 0, 0, 0, 171, 0, 0, 0, 0, 0, 0, 0, 172, 0, 0, 0, 0, 0, 0, 0, 173, 0, 0, 0, 0, 0, 0, 0, 174, 0, 0, 0, 0, 0, 0, 0, 175, 0, 0, 0, 0, 0, 0, 0, 176, 0, 0, 0, 0, 0, 0, 0, 177, 0, 0, 0, 0, 0, 0, 0, 178, 0, 0, 0, 0, 0, 0, 0, 179, 0, 0, 0, 0, 0, 0, 0, 180, 0, 0, 0, 0, 0, 0, 0, 181, 0, 0, 0, 0, 0, 0, 0, 182, 0, 0, 0, 0, 0, 0, 0, 183, 0, 0, 0, 0, 0, 0, 0, 184, 0, 0, 0, 0, 0, 0, 0, 185, 0, 0, 0, 0, 0, 0, 0, 186, 0, 0, 0, 0, 0, 0, 0, 187, 0, 0, 0, 0, 0, 0, 0, 188, 0, 0, 0, 0, 0, 0, 0, 189, 0, 0, 0, 0, 0, 0, 0, 190, 0, 0, 0, 0, 0, 0, 0, 191, 0, 0, 0, 0, 0, 0, 0, 192, 0, 0, 0, 0, 0, 0, 0, 193, 0, 0, 0, 0, 0, 0, 0, 194, 0, 0, 0, 0, 0, 0, 0, 195, 0, 0, 0, 0, 0, 0, 0, 196, 0, 0, 0, 0, 0, 0, 0, 197, 0, 0, 0, 0, 0, 0, 0, 198, 0, 0, 0, 0, 0, 0, 0, 199, 0, 0, 0, 0, 0, 0, 0, 200, 0, 0, 0, 0, 0, 0, 0, 201, 0, 0, 0, 0, 0, 0, 0, 202, 0, 0, 0, 0, 0, 0, 0, 203, 0, 0, 0, 0, 0, 0, 0, 204, 0, 0, 0, 0, 0, 0, 0, 205, 0, 0, 0, 0, 0, 0, 0, 206, 0, 0, 0, 0, 0, 0, 0, 207, 0, 0, 0, 0, 0, 0, 0, 208, 0, 0, 0, 0, 0, 0, 0, 209, 0, 0, 0, 0, 0, 0, 0, 210, 0, 0, 0, 0, 0, 0, 0, 211, 0, 0, 0, 0, 0, 0, 0, 212, 0, 0, 0, 0, 0, 0, 0, 213, 0, 0, 0, 0, 0, 0, 0, 214, 0, 0, 0, 0, 0, 0, 0, 215, 0, 0, 0, 0, 0, 0, 0, 216, 0, 0, 0, 0, 0, 0, 0, 217, 0, 0, 0, 0, 0, 0, 0, 218, 0, 0, 0, 0, 0, 0, 0, 219, 0, 0, 0, 0, 0, 0, 0, 220, 0, 0, 0, 0, 0, 0, 0, 221, 0, 0, 0, 0, 0, 0, 0, 222, 0, 0, 0, 0, 0, 0, 0, 223, 0, 0, 0, 0, 0, 0, 0, 224, 0, 0, 0, 0, 0, 0, 0, 225, 0, 0, 0, 0, 0, 0, 0, 226, 0, 0, 0, 0, 0, 0, 0, 227, 0, 0, 0, 0, 0, 0, 0, 228, 0, 0, 0, 0, 0, 0, 0, 229, 0, 0, 0, 0, 0, 0, 0, 230, 0, 0, 0, 0, 0, 0, 0, 231, 0, 0, 0, 0, 0, 0, 0, 232, 0, 0, 0, 0, 0, 0, 0, 233, 0, 0, 0, 0, 0, 0, 0, 234, 0, 0, 0, 0, 0, 0, 0, 235, 0, 0, 0, 0, 0, 0, 0, 236, 0, 0, 0, 0, 0, 0, 0, 237, 0, 0, 0, 0, 0, 0, 0, 238, 0, 0, 0, 0, 0, 0, 0, 239, 0, 0, 0, 0, 0, 0, 0, 240, 0, 0, 0, 0, 0, 0, 0, 241, 0, 0, 0, 0, 0, 0, 0, 242, 0, 0, 0, 0, 0, 0, 0, 243, 0, 0, 0, 0, 0, 0, 0, 244, 0, 0, 0, 0, 0, 0, 0, 245, 0, 0, 0, 0, 0, 0, 0, 246, 0, 0, 0, 0, 0, 0, 0, 247, 0, 0, 0, 0, 0, 0, 0, 248, 0, 0, 0, 0, 0, 0, 0, 249, 0, 0, 0, 0, 0, 0, 0, 250, 0, 0, 0, 0, 0, 0, 0, 251, 0, 0, 0, 0, 0, 0, 0, 252, 0, 0, 0, 0, 0, 0, 0, 253, 0, 0, 0, 0, 0, 0, 0, 254, 0, 0, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 2, 1, 0, 0, 0, 0, 0, 0, 3, 1, 0, 0, 0, 0, 0, 0, 4, 1, 0, 0, 0, 0, 0, 0, 5, 1, 0, 0, 0, 0, 0, 0, 6, 1, 0, 0, 0, 0, 0, 0, 7, 1, 0, 0, 0, 0, 0, 0, 8, 1, 0, 0, 0, 0, 0, 0, 9, 1, 0, 0, 0, 0, 0, 0, 10, 1, 0, 0, 0, 0, 0, 0, 11, 1, 0, 0, 0, 0, 0, 0, 12, 1, 0, 0, 0, 0, 0, 0, 13, 1, 0, 0, 0, 0, 0, 0, 14, 1, 0, 0, 0, 0, 0, 0, 15, 1, 0, 0, 0, 0, 0, 0, 16, 1, 0, 0, 0, 0, 0, 0, 17, 1, 0, 0, 0, 0, 0, 0, 18, 1, 0, 0, 0, 0, 0, 0, 19, 1, 0, 0, 0, 0, 0, 0, 20, 1, 0, 0, 0, 0, 0, 0, 21, 1, 0, 0, 0, 0, 0, 0, 22, 1, 0, 0, 0, 0, 0, 0, 23, 1, 0, 0, 0, 0, 0, 0, 24, 1, 0, 0, 0, 0, 0, 0, 25, 1, 0, 0, 0, 0, 0, 0, 26, 1, 0, 0, 0, 0, 0, 0, 27, 1, 0, 0, 0, 0, 0, 0, 28, 1, 0, 0, 0, 0, 0, 0, 29, 1, 0, 0, 0, 0, 0, 0, 30, 1, 0, 0, 0, 0, 0, 0, 31, 1, 0, 0, 0, 0, 0, 0, 32, 1, 0, 0, 0, 0, 0, 0, 33, 1, 0, 0, 0, 0, 0, 0, 34, 1, 0, 0, 0, 0, 0, 0, 35, 1, 0, 0, 0, 0, 0, 0, 36, 1, 0, 0, 0, 0, 0, 0, 37, 1, 0, 0, 0, 0, 0, 0, 38, 1, 0, 0, 0, 0, 0, 0, 39, 1, 0, 0, 0, 0, 0, 0, 40, 1, 0, 0, 0, 0, 0, 0, 41, 1, 0, 0, 0, 0, 0, 0, 42, 1, 0, 0, 0, 0, 0, 0, 43, 1, 0, 0, 0, 0, 0, 0, 44, 1, 0, 0, 0, 0, 0, 0, 45, 1, 0, 0, 0, 0, 0, 0, 46, 1, 0, 0, 0, 0, 0, 0, 47, 1, 0, 0, 0, 0, 0, 0, 48, 1, 0, 0, 0, 0, 0, 0, 49, 1, 0, 0, 0, 0, 0, 0, 50, 1, 0, 0, 0, 0, 0, 0, 51, 1, 0, 0, 0, 0, 0, 0, 52, 1, 0, 0, 0, 0, 0, 0, 53, 1, 0, 0, 0, 0, 0, 0, 54, 1, 0, 0, 0, 0, 0, 0, 55, 1, 0, 0, 0, 0, 0, 0, 56, 1, 0, 0, 0, 0, 0, 0, 57, 1, 0, 0, 0, 0, 0, 0, 58, 1, 0, 0, 0, 0, 0, 0, 59, 1, 0, 0, 0, 0, 0, 0, 60, 1, 0, 0, 0, 0, 0, 0, 61, 1, 0, 0, 0, 0, 0, 0, 62, 1, 0, 0, 0, 0, 0, 0, 63, 1, 0, 0, 0, 0, 0, 0, 64, 1, 0, 0, 0, 0, 0, 0, 65, 1, 0, 0, 0, 0, 0, 0, 66, 1, 0, 0, 0, 0, 0, 0, 67, 1, 0, 0, 0, 0, 0, 0, 68, 1, 0, 0, 0, 0, 0, 0, 69, 1, 0, 0, 0, 0, 0, 0, 70, 1, 0, 0, 0, 0, 0, 0, 71, 1, 0, 0, 0, 0, 0, 0, 72, 1, 0, 0, 0, 0, 0, 0, 73, 1, 0, 0, 0, 0, 0, 0, 74, 1, 0, 0, 0, 0, 0, 0, 75, 1, 0, 0, 0, 0, 0, 0, 76, 1, 0, 0, 0, 0, 0, 0, 77, 1, 0, 0, 0, 0, 0, 0, 78, 1, 0, 0, 0, 0, 0, 0, 79, 1, 0, 0, 0, 0, 0, 0, 80, 1, 0, 0, 0, 0, 0, 0, 81, 1, 0, 0, 0, 0, 0, 0, 82, 1, 0, 0, 0, 0, 0, 0, 83, 1, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(0),Value::Uint64(1),Value::Uint64(2),Value::Uint64(3),Value::Uint64(4),Value::Uint64(5),Value::Uint64(6),Value::Uint64(7),Value::Uint64(8),Value::Uint64(9),Value::Uint64(10),Value::Uint64(11),Value::Uint64(12),Value::Uint64(13),Value::Uint64(14),Value::Uint64(15),Value::Uint64(16),Value::Uint64(17),Value::Uint64(18),Value::Uint64(19),Value::Uint64(20),Value::Uint64(21),Value::Uint64(22),Value::Uint64(23),Value::Uint64(24),Value::Uint64(25),Value::Uint64(26),Value::Uint64(27),Value::Uint64(28),Value::Uint64(29),Value::Uint64(30),Value::Uint64(31),Value::Uint64(32),Value::Uint64(33),Value::Uint64(34),Value::Uint64(35),Value::Uint64(36),Value::Uint64(37),Value::Uint64(38),Value::Uint64(39),Value::Uint64(40),Value::Uint64(41),Value::Uint64(42),Value::Uint64(43),Value::Uint64(44),Value::Uint64(45),Value::Uint64(46),Value::Uint64(47),Value::Uint64(48),Value::Uint64(49),Value::Uint64(50),Value::Uint64(51),Value::Uint64(52),Value::Uint64(53),Value::Uint64(54),Value::Uint64(55),Value::Uint64(56),Value::Uint64(57),Value::Uint64(58),Value::Uint64(59),Value::Uint64(60),Value::Uint64(61),Value::Uint64(62),Value::Uint64(63),Value::Uint64(64),Value::Uint64(65),Value::Uint64(66),Value::Uint64(67),Value::Uint64(68),Value::Uint64(69),Value::Uint64(70),Value::Uint64(71),Value::Uint64(72),Value::Uint64(73),Value::Uint64(74),Value::Uint64(75),Value::Uint64(76),Value::Uint64(77),Value::Uint64(78),Value::Uint64(79),Value::Uint64(80),Value::Uint64(81),Value::Uint64(82),Value::Uint64(83),Value::Uint64(84),Value::Uint64(85),Value::Uint64(86),Value::Uint64(87),Value::Uint64(88),Value::Uint64(89),Value::Uint64(90),Value::Uint64(91),Value::Uint64(92),Value::Uint64(93),Value::Uint64(94),Value::Uint64(95),Value::Uint64(96),Value::Uint64(97),Value::Uint64(98),Value::Uint64(99),Value::Uint64(100),Value::Uint64(101),Value::Uint64(102),Value::Uint64(103),Value::Uint64(104),Value::Uint64(105),Value::Uint64(106),Value::Uint64(107),Value::Uint64(108),Value::Uint64(109),Value::Uint64(110),Value::Uint64(111),Value::Uint64(112),Value::Uint64(113),Value::Uint64(114),Value::Uint64(115),Value::Uint64(116),Value::Uint64(117),Value::Uint64(118),Value::Uint64(119),Value::Uint64(120),Value::Uint64(121),Value::Uint64(122),Value::Uint64(123),Value::Uint64(124),Value::Uint64(125),Value::Uint64(126),Value::Uint64(127),Value::Uint64(128),Value::Uint64(129),Value::Uint64(130),Value::Uint64(131),Value::Uint64(132),Value::Uint64(133),Value::Uint64(134),Value::Uint64(135),Value::Uint64(136),Value::Uint64(137),Value::Uint64(138),Value::Uint64(139),Value::Uint64(140),Value::Uint64(141),Value::Uint64(142),Value::Uint64(143),Value::Uint64(144),Value::Uint64(145),Value::Uint64(146),Value::Uint64(147),Value::Uint64(148),Value::Uint64(149),Value::Uint64(150),Value::Uint64(151),Value::Uint64(152),Value::Uint64(153),Value::Uint64(154),Value::Uint64(155),Value::Uint64(156),Value::Uint64(157),Value::Uint64(158),Value::Uint64(159),Value::Uint64(160),Value::Uint64(161),Value::Uint64(162),Value::Uint64(163),Value::Uint64(164),Value::Uint64(165),Value::Uint64(166),Value::Uint64(167),Value::Uint64(168),Value::Uint64(169),Value::Uint64(170),Value::Uint64(171),Value::Uint64(172),Value::Uint64(173),Value::Uint64(174),Value::Uint64(175),Value::Uint64(176),Value::Uint64(177),Value::Uint64(178),Value::Uint64(179),Value::Uint64(180),Value::Uint64(181),Value::Uint64(182),Value::Uint64(183),Value::Uint64(184),Value::Uint64(185),Value::Uint64(186),Value::Uint64(187),Value::Uint64(188),Value::Uint64(189),Value::Uint64(190),Value::Uint64(191),Value::Uint64(192),Value::Uint64(193),Value::Uint64(194),Value::Uint64(195),Value::Uint64(196),Value::Uint64(197),Value::Uint64(198),Value::Uint64(199),Value::Uint64(200),Value::Uint64(201),Value::Uint64(202),Value::Uint64(203),Value::Uint64(204),Value::Uint64(205),Value::Uint64(206),Value::Uint64(207),Value::Uint64(208),Value::Uint64(209),Value::Uint64(210),Value::Uint64(211),Value::Uint64(212),Value::Uint64(213),Value::Uint64(214),Value::Uint64(215),Value::Uint64(216),Value::Uint64(217),Value::Uint64(218),Value::Uint64(219),Value::Uint64(220),Value::Uint64(221),Value::Uint64(222),Value::Uint64(223),Value::Uint64(224),Value::Uint64(225),Value::Uint64(226),Value::Uint64(227),Value::Uint64(228),Value::Uint64(229),Value::Uint64(230),Value::Uint64(231),Value::Uint64(232),Value::Uint64(233),Value::Uint64(234),Value::Uint64(235),Value::Uint64(236),Value::Uint64(237),Value::Uint64(238),Value::Uint64(239),Value::Uint64(240),Value::Uint64(241),Value::Uint64(242),Value::Uint64(243),Value::Uint64(244),Value::Uint64(245),Value::Uint64(246),Value::Uint64(247),Value::Uint64(248),Value::Uint64(249),Value::Uint64(250),Value::Uint64(251),Value::Uint64(252),Value::Uint64(253),Value::Uint64(254),Value::Uint64(255),Value::Uint64(256),Value::Uint64(257),Value::Uint64(258),Value::Uint64(259),Value::Uint64(260),Value::Uint64(261),Value::Uint64(262),Value::Uint64(263),Value::Uint64(264),Value::Uint64(265),Value::Uint64(266),Value::Uint64(267),Value::Uint64(268),Value::Uint64(269),Value::Uint64(270),Value::Uint64(271),Value::Uint64(272),Value::Uint64(273),Value::Uint64(274),Value::Uint64(275),Value::Uint64(276),Value::Uint64(277),Value::Uint64(278),Value::Uint64(279),Value::Uint64(280),Value::Uint64(281),Value::Uint64(282),Value::Uint64(283),Value::Uint64(284),Value::Uint64(285),Value::Uint64(286),Value::Uint64(287),Value::Uint64(288),Value::Uint64(289),Value::Uint64(290),Value::Uint64(291),Value::Uint64(292),Value::Uint64(293),Value::Uint64(294),Value::Uint64(295),Value::Uint64(296),Value::Uint64(297),Value::Uint64(298),Value::Uint64(299),Value::Uint64(300),Value::Uint64(301),Value::Uint64(302),Value::Uint64(303),Value::Uint64(304),Value::Uint64(305),Value::Uint64(306),Value::Uint64(307),Value::Uint64(308),Value::Uint64(309),Value::Uint64(310),Value::Uint64(311),Value::Uint64(312),Value::Uint64(313),Value::Uint64(314),Value::Uint64(315),Value::Uint64(316),Value::Uint64(317),Value::Uint64(318),Value::Uint64(319),Value::Uint64(320),Value::Uint64(321),Value::Uint64(322),Value::Uint64(323),Value::Uint64(324),Value::Uint64(325),Value::Uint64(326),Value::Uint64(327),Value::Uint64(328),Value::Uint64(329),Value::Uint64(330),Value::Uint64(331),Value::Uint64(332),Value::Uint64(333),Value::Uint64(334),Value::Uint64(335),Value::Uint64(336),Value::Uint64(337),Value::Uint64(338),Value::Uint64(339)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [227, 148, 164, 241, 27, 74, 134, 183, 190, 28, 101, 73, 159, 111, 185, 115, 14, 236, 200, 237, 254, 191, 177, 233, 18, 176, 8, 243, 78, 203, 128, 61]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [227, 148, 164, 241, 27, 74, 134, 183, 190, 28, 101, 73, 159, 111, 185, 115, 14, 236, 200, 237, 254, 191, 177, 233, 18, 176, 8, 243, 78, 203, 128, 61]);
}
#[test] fn vector_312() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 11, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 13, 0, 0, 0, 0, 0, 0, 0, 14, 0, 0, 0, 0, 0, 0, 0, 15, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 17, 0, 0, 0, 0, 0, 0, 0, 18, 0, 0, 0, 0, 0, 0, 0, 19, 0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0, 0, 0, 0, 0, 21, 0, 0, 0, 0, 0, 0, 0, 22, 0, 0, 0, 0, 0, 0, 0, 23, 0, 0, 0, 0, 0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 25, 0, 0, 0, 0, 0, 0, 0, 26, 0, 0, 0, 0, 0, 0, 0, 27, 0, 0, 0, 0, 0, 0, 0, 28, 0, 0, 0, 0, 0, 0, 0, 29, 0, 0, 0, 0, 0, 0, 0, 30, 0, 0, 0, 0, 0, 0, 0, 31, 0, 0, 0, 0, 0, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0, 33, 0, 0, 0, 0, 0, 0, 0, 34, 0, 0, 0, 0, 0, 0, 0, 35, 0, 0, 0, 0, 0, 0, 0, 36, 0, 0, 0, 0, 0, 0, 0, 37, 0, 0, 0, 0, 0, 0, 0, 38, 0, 0, 0, 0, 0, 0, 0, 39, 0, 0, 0, 0, 0, 0, 0, 40, 0, 0, 0, 0, 0, 0, 0, 41, 0, 0, 0, 0, 0, 0, 0, 42, 0, 0, 0, 0, 0, 0, 0, 43, 0, 0, 0, 0, 0, 0, 0, 44, 0, 0, 0, 0, 0, 0, 0, 45, 0, 0, 0, 0, 0, 0, 0, 46, 0, 0, 0, 0, 0, 0, 0, 47, 0, 0, 0, 0, 0, 0, 0, 48, 0, 0, 0, 0, 0, 0, 0, 49, 0, 0, 0, 0, 0, 0, 0, 50, 0, 0, 0, 0, 0, 0, 0, 51, 0, 0, 0, 0, 0, 0, 0, 52, 0, 0, 0, 0, 0, 0, 0, 53, 0, 0, 0, 0, 0, 0, 0, 54, 0, 0, 0, 0, 0, 0, 0, 55, 0, 0, 0, 0, 0, 0, 0, 56, 0, 0, 0, 0, 0, 0, 0, 57, 0, 0, 0, 0, 0, 0, 0, 58, 0, 0, 0, 0, 0, 0, 0, 59, 0, 0, 0, 0, 0, 0, 0, 60, 0, 0, 0, 0, 0, 0, 0, 61, 0, 0, 0, 0, 0, 0, 0, 62, 0, 0, 0, 0, 0, 0, 0, 63, 0, 0, 0, 0, 0, 0, 0, 64, 0, 0, 0, 0, 0, 0, 0, 65, 0, 0, 0, 0, 0, 0, 0, 66, 0, 0, 0, 0, 0, 0, 0, 67, 0, 0, 0, 0, 0, 0, 0, 68, 0, 0, 0, 0, 0, 0, 0, 69, 0, 0, 0, 0, 0, 0, 0, 70, 0, 0, 0, 0, 0, 0, 0, 71, 0, 0, 0, 0, 0, 0, 0, 72, 0, 0, 0, 0, 0, 0, 0, 73, 0, 0, 0, 0, 0, 0, 0, 74, 0, 0, 0, 0, 0, 0, 0, 75, 0, 0, 0, 0, 0, 0, 0, 76, 0, 0, 0, 0, 0, 0, 0, 77, 0, 0, 0, 0, 0, 0, 0, 78, 0, 0, 0, 0, 0, 0, 0, 79, 0, 0, 0, 0, 0, 0, 0, 80, 0, 0, 0, 0, 0, 0, 0, 81, 0, 0, 0, 0, 0, 0, 0, 82, 0, 0, 0, 0, 0, 0, 0, 83, 0, 0, 0, 0, 0, 0, 0, 84, 0, 0, 0, 0, 0, 0, 0, 85, 0, 0, 0, 0, 0, 0, 0, 86, 0, 0, 0, 0, 0, 0, 0, 87, 0, 0, 0, 0, 0, 0, 0, 88, 0, 0, 0, 0, 0, 0, 0, 89, 0, 0, 0, 0, 0, 0, 0, 90, 0, 0, 0, 0, 0, 0, 0, 91, 0, 0, 0, 0, 0, 0, 0, 92, 0, 0, 0, 0, 0, 0, 0, 93, 0, 0, 0, 0, 0, 0, 0, 94, 0, 0, 0, 0, 0, 0, 0, 95, 0, 0, 0, 0, 0, 0, 0, 96, 0, 0, 0, 0, 0, 0, 0, 97, 0, 0, 0, 0, 0, 0, 0, 98, 0, 0, 0, 0, 0, 0, 0, 99, 0, 0, 0, 0, 0, 0, 0, 100, 0, 0, 0, 0, 0, 0, 0, 101, 0, 0, 0, 0, 0, 0, 0, 102, 0, 0, 0, 0, 0, 0, 0, 103, 0, 0, 0, 0, 0, 0, 0, 104, 0, 0, 0, 0, 0, 0, 0, 105, 0, 0, 0, 0, 0, 0, 0, 106, 0, 0, 0, 0, 0, 0, 0, 107, 0, 0, 0, 0, 0, 0, 0, 108, 0, 0, 0, 0, 0, 0, 0, 109, 0, 0, 0, 0, 0, 0, 0, 110, 0, 0, 0, 0, 0, 0, 0, 111, 0, 0, 0, 0, 0, 0, 0, 112, 0, 0, 0, 0, 0, 0, 0, 113, 0, 0, 0, 0, 0, 0, 0, 114, 0, 0, 0, 0, 0, 0, 0, 115, 0, 0, 0, 0, 0, 0, 0, 116, 0, 0, 0, 0, 0, 0, 0, 117, 0, 0, 0, 0, 0, 0, 0, 118, 0, 0, 0, 0, 0, 0, 0, 119, 0, 0, 0, 0, 0, 0, 0, 120, 0, 0, 0, 0, 0, 0, 0, 121, 0, 0, 0, 0, 0, 0, 0, 122, 0, 0, 0, 0, 0, 0, 0, 123, 0, 0, 0, 0, 0, 0, 0, 124, 0, 0, 0, 0, 0, 0, 0, 125, 0, 0, 0, 0, 0, 0, 0, 126, 0, 0, 0, 0, 0, 0, 0, 127, 0, 0, 0, 0, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 129, 0, 0, 0, 0, 0, 0, 0, 130, 0, 0, 0, 0, 0, 0, 0, 131, 0, 0, 0, 0, 0, 0, 0, 132, 0, 0, 0, 0, 0, 0, 0, 133, 0, 0, 0, 0, 0, 0, 0, 134, 0, 0, 0, 0, 0, 0, 0, 135, 0, 0, 0, 0, 0, 0, 0, 136, 0, 0, 0, 0, 0, 0, 0, 137, 0, 0, 0, 0, 0, 0, 0, 138, 0, 0, 0, 0, 0, 0, 0, 139, 0, 0, 0, 0, 0, 0, 0, 140, 0, 0, 0, 0, 0, 0, 0, 141, 0, 0, 0, 0, 0, 0, 0, 142, 0, 0, 0, 0, 0, 0, 0, 143, 0, 0, 0, 0, 0, 0, 0, 144, 0, 0, 0, 0, 0, 0, 0, 145, 0, 0, 0, 0, 0, 0, 0, 146, 0, 0, 0, 0, 0, 0, 0, 147, 0, 0, 0, 0, 0, 0, 0, 148, 0, 0, 0, 0, 0, 0, 0, 149, 0, 0, 0, 0, 0, 0, 0, 150, 0, 0, 0, 0, 0, 0, 0, 151, 0, 0, 0, 0, 0, 0, 0, 152, 0, 0, 0, 0, 0, 0, 0, 153, 0, 0, 0, 0, 0, 0, 0, 154, 0, 0, 0, 0, 0, 0, 0, 155, 0, 0, 0, 0, 0, 0, 0, 156, 0, 0, 0, 0, 0, 0, 0, 157, 0, 0, 0, 0, 0, 0, 0, 158, 0, 0, 0, 0, 0, 0, 0, 159, 0, 0, 0, 0, 0, 0, 0, 160, 0, 0, 0, 0, 0, 0, 0, 161, 0, 0, 0, 0, 0, 0, 0, 162, 0, 0, 0, 0, 0, 0, 0, 163, 0, 0, 0, 0, 0, 0, 0, 164, 0, 0, 0, 0, 0, 0, 0, 165, 0, 0, 0, 0, 0, 0, 0, 166, 0, 0, 0, 0, 0, 0, 0, 167, 0, 0, 0, 0, 0, 0, 0, 168, 0, 0, 0, 0, 0, 0, 0, 169, 0, 0, 0, 0, 0, 0, 0, 170, 0, 0, 0, 0, 0, 0, 0, 171, 0, 0, 0, 0, 0, 0, 0, 172, 0, 0, 0, 0, 0, 0, 0, 173, 0, 0, 0, 0, 0, 0, 0, 174, 0, 0, 0, 0, 0, 0, 0, 175, 0, 0, 0, 0, 0, 0, 0, 176, 0, 0, 0, 0, 0, 0, 0, 177, 0, 0, 0, 0, 0, 0, 0, 178, 0, 0, 0, 0, 0, 0, 0, 179, 0, 0, 0, 0, 0, 0, 0, 180, 0, 0, 0, 0, 0, 0, 0, 181, 0, 0, 0, 0, 0, 0, 0, 182, 0, 0, 0, 0, 0, 0, 0, 183, 0, 0, 0, 0, 0, 0, 0, 184, 0, 0, 0, 0, 0, 0, 0, 185, 0, 0, 0, 0, 0, 0, 0, 186, 0, 0, 0, 0, 0, 0, 0, 187, 0, 0, 0, 0, 0, 0, 0, 188, 0, 0, 0, 0, 0, 0, 0, 189, 0, 0, 0, 0, 0, 0, 0, 190, 0, 0, 0, 0, 0, 0, 0, 191, 0, 0, 0, 0, 0, 0, 0, 192, 0, 0, 0, 0, 0, 0, 0, 193, 0, 0, 0, 0, 0, 0, 0, 194, 0, 0, 0, 0, 0, 0, 0, 195, 0, 0, 0, 0, 0, 0, 0, 196, 0, 0, 0, 0, 0, 0, 0, 197, 0, 0, 0, 0, 0, 0, 0, 198, 0, 0, 0, 0, 0, 0, 0, 199, 0, 0, 0, 0, 0, 0, 0, 200, 0, 0, 0, 0, 0, 0, 0, 201, 0, 0, 0, 0, 0, 0, 0, 202, 0, 0, 0, 0, 0, 0, 0, 203, 0, 0, 0, 0, 0, 0, 0, 204, 0, 0, 0, 0, 0, 0, 0, 205, 0, 0, 0, 0, 0, 0, 0, 206, 0, 0, 0, 0, 0, 0, 0, 207, 0, 0, 0, 0, 0, 0, 0, 208, 0, 0, 0, 0, 0, 0, 0, 209, 0, 0, 0, 0, 0, 0, 0, 210, 0, 0, 0, 0, 0, 0, 0, 211, 0, 0, 0, 0, 0, 0, 0, 212, 0, 0, 0, 0, 0, 0, 0, 213, 0, 0, 0, 0, 0, 0, 0, 214, 0, 0, 0, 0, 0, 0, 0, 215, 0, 0, 0, 0, 0, 0, 0, 216, 0, 0, 0, 0, 0, 0, 0, 217, 0, 0, 0, 0, 0, 0, 0, 218, 0, 0, 0, 0, 0, 0, 0, 219, 0, 0, 0, 0, 0, 0, 0, 220, 0, 0, 0, 0, 0, 0, 0, 221, 0, 0, 0, 0, 0, 0, 0, 222, 0, 0, 0, 0, 0, 0, 0, 223, 0, 0, 0, 0, 0, 0, 0, 224, 0, 0, 0, 0, 0, 0, 0, 225, 0, 0, 0, 0, 0, 0, 0, 226, 0, 0, 0, 0, 0, 0, 0, 227, 0, 0, 0, 0, 0, 0, 0, 228, 0, 0, 0, 0, 0, 0, 0, 229, 0, 0, 0, 0, 0, 0, 0, 230, 0, 0, 0, 0, 0, 0, 0, 231, 0, 0, 0, 0, 0, 0, 0, 232, 0, 0, 0, 0, 0, 0, 0, 233, 0, 0, 0, 0, 0, 0, 0, 234, 0, 0, 0, 0, 0, 0, 0, 235, 0, 0, 0, 0, 0, 0, 0, 236, 0, 0, 0, 0, 0, 0, 0, 237, 0, 0, 0, 0, 0, 0, 0, 238, 0, 0, 0, 0, 0, 0, 0, 239, 0, 0, 0, 0, 0, 0, 0, 240, 0, 0, 0, 0, 0, 0, 0, 241, 0, 0, 0, 0, 0, 0, 0, 242, 0, 0, 0, 0, 0, 0, 0, 243, 0, 0, 0, 0, 0, 0, 0, 244, 0, 0, 0, 0, 0, 0, 0, 245, 0, 0, 0, 0, 0, 0, 0, 246, 0, 0, 0, 0, 0, 0, 0, 247, 0, 0, 0, 0, 0, 0, 0, 248, 0, 0, 0, 0, 0, 0, 0, 249, 0, 0, 0, 0, 0, 0, 0, 250, 0, 0, 0, 0, 0, 0, 0, 251, 0, 0, 0, 0, 0, 0, 0, 252, 0, 0, 0, 0, 0, 0, 0, 253, 0, 0, 0, 0, 0, 0, 0, 254, 0, 0, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 2, 1, 0, 0, 0, 0, 0, 0, 3, 1, 0, 0, 0, 0, 0, 0, 4, 1, 0, 0, 0, 0, 0, 0, 5, 1, 0, 0, 0, 0, 0, 0, 6, 1, 0, 0, 0, 0, 0, 0, 7, 1, 0, 0, 0, 0, 0, 0, 8, 1, 0, 0, 0, 0, 0, 0, 9, 1, 0, 0, 0, 0, 0, 0, 10, 1, 0, 0, 0, 0, 0, 0, 11, 1, 0, 0, 0, 0, 0, 0, 12, 1, 0, 0, 0, 0, 0, 0, 13, 1, 0, 0, 0, 0, 0, 0, 14, 1, 0, 0, 0, 0, 0, 0, 15, 1, 0, 0, 0, 0, 0, 0, 16, 1, 0, 0, 0, 0, 0, 0, 17, 1, 0, 0, 0, 0, 0, 0, 18, 1, 0, 0, 0, 0, 0, 0, 19, 1, 0, 0, 0, 0, 0, 0, 20, 1, 0, 0, 0, 0, 0, 0, 21, 1, 0, 0, 0, 0, 0, 0, 22, 1, 0, 0, 0, 0, 0, 0, 23, 1, 0, 0, 0, 0, 0, 0, 24, 1, 0, 0, 0, 0, 0, 0, 25, 1, 0, 0, 0, 0, 0, 0, 26, 1, 0, 0, 0, 0, 0, 0, 27, 1, 0, 0, 0, 0, 0, 0, 28, 1, 0, 0, 0, 0, 0, 0, 29, 1, 0, 0, 0, 0, 0, 0, 30, 1, 0, 0, 0, 0, 0, 0, 31, 1, 0, 0, 0, 0, 0, 0, 32, 1, 0, 0, 0, 0, 0, 0, 33, 1, 0, 0, 0, 0, 0, 0, 34, 1, 0, 0, 0, 0, 0, 0, 35, 1, 0, 0, 0, 0, 0, 0, 36, 1, 0, 0, 0, 0, 0, 0, 37, 1, 0, 0, 0, 0, 0, 0, 38, 1, 0, 0, 0, 0, 0, 0, 39, 1, 0, 0, 0, 0, 0, 0, 40, 1, 0, 0, 0, 0, 0, 0, 41, 1, 0, 0, 0, 0, 0, 0, 42, 1, 0, 0, 0, 0, 0, 0, 43, 1, 0, 0, 0, 0, 0, 0, 44, 1, 0, 0, 0, 0, 0, 0, 45, 1, 0, 0, 0, 0, 0, 0, 46, 1, 0, 0, 0, 0, 0, 0, 47, 1, 0, 0, 0, 0, 0, 0, 48, 1, 0, 0, 0, 0, 0, 0, 49, 1, 0, 0, 0, 0, 0, 0, 50, 1, 0, 0, 0, 0, 0, 0, 51, 1, 0, 0, 0, 0, 0, 0, 52, 1, 0, 0, 0, 0, 0, 0, 53, 1, 0, 0, 0, 0, 0, 0, 54, 1, 0, 0, 0, 0, 0, 0, 55, 1, 0, 0, 0, 0, 0, 0, 56, 1, 0, 0, 0, 0, 0, 0, 57, 1, 0, 0, 0, 0, 0, 0, 58, 1, 0, 0, 0, 0, 0, 0, 59, 1, 0, 0, 0, 0, 0, 0, 60, 1, 0, 0, 0, 0, 0, 0, 61, 1, 0, 0, 0, 0, 0, 0, 62, 1, 0, 0, 0, 0, 0, 0, 63, 1, 0, 0, 0, 0, 0, 0, 64, 1, 0, 0, 0, 0, 0, 0, 65, 1, 0, 0, 0, 0, 0, 0, 66, 1, 0, 0, 0, 0, 0, 0, 67, 1, 0, 0, 0, 0, 0, 0, 68, 1, 0, 0, 0, 0, 0, 0, 69, 1, 0, 0, 0, 0, 0, 0, 70, 1, 0, 0, 0, 0, 0, 0, 71, 1, 0, 0, 0, 0, 0, 0, 72, 1, 0, 0, 0, 0, 0, 0, 73, 1, 0, 0, 0, 0, 0, 0, 74, 1, 0, 0, 0, 0, 0, 0, 75, 1, 0, 0, 0, 0, 0, 0, 76, 1, 0, 0, 0, 0, 0, 0, 77, 1, 0, 0, 0, 0, 0, 0, 78, 1, 0, 0, 0, 0, 0, 0, 79, 1, 0, 0, 0, 0, 0, 0, 80, 1, 0, 0, 0, 0, 0, 0, 81, 1, 0, 0, 0, 0, 0, 0, 82, 1, 0, 0, 0, 0, 0, 0, 83, 1, 0, 0, 0, 0, 0, 0, 84, 1, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(0),Value::Uint64(1),Value::Uint64(2),Value::Uint64(3),Value::Uint64(4),Value::Uint64(5),Value::Uint64(6),Value::Uint64(7),Value::Uint64(8),Value::Uint64(9),Value::Uint64(10),Value::Uint64(11),Value::Uint64(12),Value::Uint64(13),Value::Uint64(14),Value::Uint64(15),Value::Uint64(16),Value::Uint64(17),Value::Uint64(18),Value::Uint64(19),Value::Uint64(20),Value::Uint64(21),Value::Uint64(22),Value::Uint64(23),Value::Uint64(24),Value::Uint64(25),Value::Uint64(26),Value::Uint64(27),Value::Uint64(28),Value::Uint64(29),Value::Uint64(30),Value::Uint64(31),Value::Uint64(32),Value::Uint64(33),Value::Uint64(34),Value::Uint64(35),Value::Uint64(36),Value::Uint64(37),Value::Uint64(38),Value::Uint64(39),Value::Uint64(40),Value::Uint64(41),Value::Uint64(42),Value::Uint64(43),Value::Uint64(44),Value::Uint64(45),Value::Uint64(46),Value::Uint64(47),Value::Uint64(48),Value::Uint64(49),Value::Uint64(50),Value::Uint64(51),Value::Uint64(52),Value::Uint64(53),Value::Uint64(54),Value::Uint64(55),Value::Uint64(56),Value::Uint64(57),Value::Uint64(58),Value::Uint64(59),Value::Uint64(60),Value::Uint64(61),Value::Uint64(62),Value::Uint64(63),Value::Uint64(64),Value::Uint64(65),Value::Uint64(66),Value::Uint64(67),Value::Uint64(68),Value::Uint64(69),Value::Uint64(70),Value::Uint64(71),Value::Uint64(72),Value::Uint64(73),Value::Uint64(74),Value::Uint64(75),Value::Uint64(76),Value::Uint64(77),Value::Uint64(78),Value::Uint64(79),Value::Uint64(80),Value::Uint64(81),Value::Uint64(82),Value::Uint64(83),Value::Uint64(84),Value::Uint64(85),Value::Uint64(86),Value::Uint64(87),Value::Uint64(88),Value::Uint64(89),Value::Uint64(90),Value::Uint64(91),Value::Uint64(92),Value::Uint64(93),Value::Uint64(94),Value::Uint64(95),Value::Uint64(96),Value::Uint64(97),Value::Uint64(98),Value::Uint64(99),Value::Uint64(100),Value::Uint64(101),Value::Uint64(102),Value::Uint64(103),Value::Uint64(104),Value::Uint64(105),Value::Uint64(106),Value::Uint64(107),Value::Uint64(108),Value::Uint64(109),Value::Uint64(110),Value::Uint64(111),Value::Uint64(112),Value::Uint64(113),Value::Uint64(114),Value::Uint64(115),Value::Uint64(116),Value::Uint64(117),Value::Uint64(118),Value::Uint64(119),Value::Uint64(120),Value::Uint64(121),Value::Uint64(122),Value::Uint64(123),Value::Uint64(124),Value::Uint64(125),Value::Uint64(126),Value::Uint64(127),Value::Uint64(128),Value::Uint64(129),Value::Uint64(130),Value::Uint64(131),Value::Uint64(132),Value::Uint64(133),Value::Uint64(134),Value::Uint64(135),Value::Uint64(136),Value::Uint64(137),Value::Uint64(138),Value::Uint64(139),Value::Uint64(140),Value::Uint64(141),Value::Uint64(142),Value::Uint64(143),Value::Uint64(144),Value::Uint64(145),Value::Uint64(146),Value::Uint64(147),Value::Uint64(148),Value::Uint64(149),Value::Uint64(150),Value::Uint64(151),Value::Uint64(152),Value::Uint64(153),Value::Uint64(154),Value::Uint64(155),Value::Uint64(156),Value::Uint64(157),Value::Uint64(158),Value::Uint64(159),Value::Uint64(160),Value::Uint64(161),Value::Uint64(162),Value::Uint64(163),Value::Uint64(164),Value::Uint64(165),Value::Uint64(166),Value::Uint64(167),Value::Uint64(168),Value::Uint64(169),Value::Uint64(170),Value::Uint64(171),Value::Uint64(172),Value::Uint64(173),Value::Uint64(174),Value::Uint64(175),Value::Uint64(176),Value::Uint64(177),Value::Uint64(178),Value::Uint64(179),Value::Uint64(180),Value::Uint64(181),Value::Uint64(182),Value::Uint64(183),Value::Uint64(184),Value::Uint64(185),Value::Uint64(186),Value::Uint64(187),Value::Uint64(188),Value::Uint64(189),Value::Uint64(190),Value::Uint64(191),Value::Uint64(192),Value::Uint64(193),Value::Uint64(194),Value::Uint64(195),Value::Uint64(196),Value::Uint64(197),Value::Uint64(198),Value::Uint64(199),Value::Uint64(200),Value::Uint64(201),Value::Uint64(202),Value::Uint64(203),Value::Uint64(204),Value::Uint64(205),Value::Uint64(206),Value::Uint64(207),Value::Uint64(208),Value::Uint64(209),Value::Uint64(210),Value::Uint64(211),Value::Uint64(212),Value::Uint64(213),Value::Uint64(214),Value::Uint64(215),Value::Uint64(216),Value::Uint64(217),Value::Uint64(218),Value::Uint64(219),Value::Uint64(220),Value::Uint64(221),Value::Uint64(222),Value::Uint64(223),Value::Uint64(224),Value::Uint64(225),Value::Uint64(226),Value::Uint64(227),Value::Uint64(228),Value::Uint64(229),Value::Uint64(230),Value::Uint64(231),Value::Uint64(232),Value::Uint64(233),Value::Uint64(234),Value::Uint64(235),Value::Uint64(236),Value::Uint64(237),Value::Uint64(238),Value::Uint64(239),Value::Uint64(240),Value::Uint64(241),Value::Uint64(242),Value::Uint64(243),Value::Uint64(244),Value::Uint64(245),Value::Uint64(246),Value::Uint64(247),Value::Uint64(248),Value::Uint64(249),Value::Uint64(250),Value::Uint64(251),Value::Uint64(252),Value::Uint64(253),Value::Uint64(254),Value::Uint64(255),Value::Uint64(256),Value::Uint64(257),Value::Uint64(258),Value::Uint64(259),Value::Uint64(260),Value::Uint64(261),Value::Uint64(262),Value::Uint64(263),Value::Uint64(264),Value::Uint64(265),Value::Uint64(266),Value::Uint64(267),Value::Uint64(268),Value::Uint64(269),Value::Uint64(270),Value::Uint64(271),Value::Uint64(272),Value::Uint64(273),Value::Uint64(274),Value::Uint64(275),Value::Uint64(276),Value::Uint64(277),Value::Uint64(278),Value::Uint64(279),Value::Uint64(280),Value::Uint64(281),Value::Uint64(282),Value::Uint64(283),Value::Uint64(284),Value::Uint64(285),Value::Uint64(286),Value::Uint64(287),Value::Uint64(288),Value::Uint64(289),Value::Uint64(290),Value::Uint64(291),Value::Uint64(292),Value::Uint64(293),Value::Uint64(294),Value::Uint64(295),Value::Uint64(296),Value::Uint64(297),Value::Uint64(298),Value::Uint64(299),Value::Uint64(300),Value::Uint64(301),Value::Uint64(302),Value::Uint64(303),Value::Uint64(304),Value::Uint64(305),Value::Uint64(306),Value::Uint64(307),Value::Uint64(308),Value::Uint64(309),Value::Uint64(310),Value::Uint64(311),Value::Uint64(312),Value::Uint64(313),Value::Uint64(314),Value::Uint64(315),Value::Uint64(316),Value::Uint64(317),Value::Uint64(318),Value::Uint64(319),Value::Uint64(320),Value::Uint64(321),Value::Uint64(322),Value::Uint64(323),Value::Uint64(324),Value::Uint64(325),Value::Uint64(326),Value::Uint64(327),Value::Uint64(328),Value::Uint64(329),Value::Uint64(330),Value::Uint64(331),Value::Uint64(332),Value::Uint64(333),Value::Uint64(334),Value::Uint64(335),Value::Uint64(336),Value::Uint64(337),Value::Uint64(338),Value::Uint64(339),Value::Uint64(340)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [85, 147, 145, 83, 211, 80, 159, 38, 193, 45, 247, 50, 86, 122, 187, 207, 254, 194, 42, 175, 16, 25, 108, 49, 62, 52, 48, 52, 86, 172, 23, 253]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [85, 147, 145, 83, 211, 80, 159, 38, 193, 45, 247, 50, 86, 122, 187, 207, 254, 194, 42, 175, 16, 25, 108, 49, 62, 52, 48, 52, 86, 172, 23, 253]);
}
#[test] fn vector_313() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let input: &[u8] = &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255];
    let expected = Value::Sequence(vec![Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615),Value::Uint64(18446744073709551615)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [18, 254, 123, 71, 52, 176, 252, 93, 175, 108, 138, 33, 74, 118, 253, 167, 162, 92, 6, 29, 236, 12, 175, 58, 184, 115, 154, 185, 228, 157, 130, 154]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [18, 254, 123, 71, 52, 176, 252, 93, 175, 108, 138, 33, 74, 118, 253, 167, 162, 92, 6, 29, 236, 12, 175, 58, 184, 115, 154, 185, 228, 157, 130, 154]);
}
#[test] fn vector_314() {
    let s = Schema::Uint128;
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128];
    let expected = Value::Uint128(170141183460469231731687303715884105728);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_315() {
    let s = Schema::Uint128;
    let input: &[u8] = &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255];
    let expected = Value::Uint128(340282366920938463463374607431768211455);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_316() {
    let s = Schema::Uint128;
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Uint128(1);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_317() {
    let s = Schema::Uint128;
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Uint128(0);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_318() {
    let s = Schema::Uint16;
    let input: &[u8] = &[1, 2, 3];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_319() {
    let s = Schema::Uint16;
    let input: &[u8] = &[1];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_320() {
    let s = Schema::Uint16;
    let input: &[u8] = &[0, 128];
    let expected = Value::Uint16(32768);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_321() {
    let s = Schema::Uint16;
    let input: &[u8] = &[255, 255];
    let expected = Value::Uint16(65535);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_322() {
    let s = Schema::Uint16;
    let input: &[u8] = &[1, 0];
    let expected = Value::Uint16(1);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_323() {
    let s = Schema::Uint16;
    let input: &[u8] = &[0, 0];
    let expected = Value::Uint16(0);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_324() {
    let s = Schema::Uint256;
    let input: &[u8] = &[];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_325() {
    let s = Schema::Uint256;
    let input: &[u8] = &[17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_326() {
    let s = Schema::Uint256;
    let input: &[u8] = &[17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_327() {
    let s = Schema::Uint256;
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128];
    let expected = Value::Uint256([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128]);
}
#[test] fn vector_328() {
    let s = Schema::Uint256;
    let input: &[u8] = &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255];
    let expected = Value::Uint256([255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]);
}
#[test] fn vector_329() {
    let s = Schema::Uint256;
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Uint256([1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_330() {
    let s = Schema::Uint256;
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Uint256([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_331() {
    let s = Schema::Uint32;
    let input: &[u8] = &[0, 0, 0, 128];
    let expected = Value::Uint32(2147483648);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_332() {
    let s = Schema::Uint32;
    let input: &[u8] = &[255, 255, 255, 255];
    let expected = Value::Uint32(4294967295);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_333() {
    let s = Schema::Uint32;
    let input: &[u8] = &[1, 0, 0, 0];
    let expected = Value::Uint32(1);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_334() {
    let s = Schema::Uint32;
    let input: &[u8] = &[0, 0, 0, 0];
    let expected = Value::Uint32(0);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_335() {
    let s = Schema::Uint64;
    let input: &[u8] = &[];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_336() {
    let s = Schema::Uint64;
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_337() {
    let s = Schema::Uint64;
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_338() {
    let s = Schema::Uint64;
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Uint64(0);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_339() {
    let s = Schema::Uint64;
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 128];
    let expected = Value::Uint64(9223372036854775808);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_340() {
    let s = Schema::Uint64;
    let input: &[u8] = &[255, 255, 255, 255, 255, 255, 255, 255];
    let expected = Value::Uint64(18446744073709551615);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_341() {
    let s = Schema::Uint64;
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Uint64(1);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_342() {
    let s = Schema::Uint64;
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Uint64(0);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_343() {
    let s = Schema::Uint8;
    let input: &[u8] = &[];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_344() {
    let s = Schema::Uint8;
    let input: &[u8] = &[1, 2];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_345() {
    let s = Schema::Uint8;
    let input: &[u8] = &[128];
    let expected = Value::Uint8(128);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_346() {
    let s = Schema::Uint8;
    let input: &[u8] = &[255];
    let expected = Value::Uint8(255);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_347() {
    let s = Schema::Uint8;
    let input: &[u8] = &[1];
    let expected = Value::Uint8(1);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_348() {
    let s = Schema::Uint8;
    let input: &[u8] = &[0];
    let expected = Value::Uint8(0);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_349() {
    let s = Schema::Vector(Box::new(Schema::Bool), 3);
    let input: &[u8] = &[0, 2, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_350() {
    let s = Schema::Vector(Box::new(Schema::Uint64), 2);
    let input: &[u8] = &[];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_351() {
    let s = Schema::Vector(Box::new(Schema::List(Box::new(Schema::Uint16), 4)), 3);
    let input: &[u8] = &[12, 0, 0, 0, 12, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_352() {
    let s = Schema::Vector(Box::new(Schema::List(Box::new(Schema::Uint16), 4)), 3);
    let input: &[u8] = &[16, 0, 0, 0, 16, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_353() {
    let s = Schema::Vector(Box::new(Schema::List(Box::new(Schema::Uint16), 4)), 3);
    let input: &[u8] = &[8, 0, 0, 0, 12, 0, 0, 0, 12, 0, 0, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_354() {
    let s = Schema::Vector(Box::new(Schema::List(Box::new(Schema::Uint16), 4)), 3);
    let input: &[u8] = &[12, 0, 0, 0, 16, 0, 0, 0, 20, 0, 0, 0, 17, 17, 34, 34];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_355() {
    let s = Schema::Vector(Box::new(Schema::List(Box::new(Schema::Uint16), 4)), 3);
    let input: &[u8] = &[12, 0, 0, 0, 16, 0, 0, 0, 14, 0, 0, 0, 17, 17, 34, 34];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_356() {
    let s = Schema::Vector(Box::new(Schema::Uint16), 4);
    let input: &[u8] = &[1, 0, 2, 0, 3, 0, 4, 0, 5, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_357() {
    let s = Schema::Vector(Box::new(Schema::Uint16), 4);
    let input: &[u8] = &[1, 0, 2, 0, 3, 0];
    assert!(s.decode(input).is_err());
    assert!(s.unpack(input).is_err());
}
#[test] fn vector_358() {
    let s = Schema::Vector(Box::new(Schema::Bool), 40);
    let input: &[u8] = &[1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1];
    let expected = Value::Sequence(vec![Value::Bool(true),Value::Bool(false),Value::Bool(false),Value::Bool(true),Value::Bool(false),Value::Bool(false),Value::Bool(true),Value::Bool(false),Value::Bool(false),Value::Bool(true),Value::Bool(false),Value::Bool(false),Value::Bool(true),Value::Bool(false),Value::Bool(false),Value::Bool(true),Value::Bool(false),Value::Bool(false),Value::Bool(true),Value::Bool(false),Value::Bool(false),Value::Bool(true),Value::Bool(false),Value::Bool(false),Value::Bool(true),Value::Bool(false),Value::Bool(false),Value::Bool(true),Value::Bool(false),Value::Bool(false),Value::Bool(true),Value::Bool(false),Value::Bool(false),Value::Bool(true),Value::Bool(false),Value::Bool(false),Value::Bool(true),Value::Bool(false),Value::Bool(false),Value::Bool(true)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [14, 11, 102, 135, 57, 120, 11, 31, 242, 69, 86, 217, 49, 63, 67, 251, 164, 26, 10, 141, 209, 247, 167, 134, 86, 145, 246, 196, 163, 23, 126, 13]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [14, 11, 102, 135, 57, 120, 11, 31, 242, 69, 86, 217, 49, 63, 67, 251, 164, 26, 10, 141, 209, 247, 167, 134, 86, 145, 246, 196, 163, 23, 126, 13]);
}
#[test] fn vector_359() {
    let s = Schema::Vector(Box::new(Schema::Vector(Box::new(Schema::Uint64), 6)), 3);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 170, 2, 0, 0, 0, 0, 0, 0, 170, 3, 0, 0, 0, 0, 0, 0, 170, 4, 0, 0, 0, 0, 0, 0, 170, 5, 0, 0, 0, 0, 0, 0, 170, 6, 0, 0, 0, 0, 0, 0, 170, 7, 0, 0, 0, 0, 0, 0, 170, 8, 0, 0, 0, 0, 0, 0, 170, 9, 0, 0, 0, 0, 0, 0, 170, 10, 0, 0, 0, 0, 0, 0, 170, 11, 0, 0, 0, 0, 0, 0, 170, 12, 0, 0, 0, 0, 0, 0, 170, 13, 0, 0, 0, 0, 0, 0, 170, 14, 0, 0, 0, 0, 0, 0, 170, 15, 0, 0, 0, 0, 0, 0, 170, 16, 0, 0, 0, 0, 0, 0, 170, 17, 0, 0, 0, 0, 0, 0, 170, 18, 0, 0, 0, 0, 0, 0, 170];
    let expected = Value::Sequence(vec![Value::Sequence(vec![Value::Uint64(12249790986447749121),Value::Uint64(12249790986447749122),Value::Uint64(12249790986447749123),Value::Uint64(12249790986447749124),Value::Uint64(12249790986447749125),Value::Uint64(12249790986447749126)]),Value::Sequence(vec![Value::Uint64(12249790986447749127),Value::Uint64(12249790986447749128),Value::Uint64(12249790986447749129),Value::Uint64(12249790986447749130),Value::Uint64(12249790986447749131),Value::Uint64(12249790986447749132)]),Value::Sequence(vec![Value::Uint64(12249790986447749133),Value::Uint64(12249790986447749134),Value::Uint64(12249790986447749135),Value::Uint64(12249790986447749136),Value::Uint64(12249790986447749137),Value::Uint64(12249790986447749138)])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [91, 85, 202, 136, 102, 47, 1, 50, 87, 75, 27, 55, 195, 119, 211, 178, 76, 61, 16, 132, 114, 4, 114, 9, 215, 109, 61, 155, 213, 75, 96, 19]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [91, 85, 202, 136, 102, 47, 1, 50, 87, 75, 27, 55, 195, 119, 211, 178, 76, 61, 16, 132, 114, 4, 114, 9, 215, 109, 61, 155, 213, 75, 96, 19]);
}
#[test] fn vector_360() {
    let s = Schema::Vector(Box::new(Schema::Uint256), 5);
    let input: &[u8] = &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 254, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 253, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 252, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 251, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255];
    let expected = Value::Sequence(vec![Value::Uint256([255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]),Value::Uint256([254, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]),Value::Uint256([253, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]),Value::Uint256([252, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255]),Value::Uint256([251, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [58, 123, 34, 177, 177, 189, 105, 241, 153, 197, 12, 148, 125, 224, 226, 96, 124, 184, 156, 75, 7, 97, 45, 9, 23, 155, 103, 124, 228, 22, 215, 111]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [58, 123, 34, 177, 177, 189, 105, 241, 153, 197, 12, 148, 125, 224, 226, 96, 124, 184, 156, 75, 7, 97, 45, 9, 23, 155, 103, 124, 228, 22, 215, 111]);
}
#[test] fn vector_361() {
    let s = Schema::Vector(Box::new(Schema::Uint64), 12);
    let input: &[u8] = &[17, 17, 17, 17, 17, 17, 17, 17, 34, 34, 34, 34, 34, 34, 34, 34, 51, 51, 51, 51, 51, 51, 51, 51, 68, 68, 68, 68, 68, 68, 68, 68, 85, 85, 85, 85, 85, 85, 85, 85, 102, 102, 102, 102, 102, 102, 102, 102, 119, 119, 119, 119, 119, 119, 119, 119, 136, 136, 136, 136, 136, 136, 136, 136, 153, 153, 153, 153, 153, 153, 153, 153, 170, 170, 170, 170, 170, 170, 170, 170, 187, 187, 187, 187, 187, 187, 187, 187, 204, 204, 204, 204, 204, 204, 204, 204];
    let expected = Value::Sequence(vec![Value::Uint64(1229782938247303441),Value::Uint64(2459565876494606882),Value::Uint64(3689348814741910323),Value::Uint64(4919131752989213764),Value::Uint64(6148914691236517205),Value::Uint64(7378697629483820646),Value::Uint64(8608480567731124087),Value::Uint64(9838263505978427528),Value::Uint64(11068046444225730969),Value::Uint64(12297829382473034410),Value::Uint64(13527612320720337851),Value::Uint64(14757395258967641292)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [77, 124, 53, 185, 83, 207, 188, 107, 201, 189, 144, 52, 83, 224, 28, 239, 23, 14, 114, 79, 103, 86, 90, 90, 98, 202, 162, 10, 225, 18, 149, 123]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [77, 124, 53, 185, 83, 207, 188, 107, 201, 189, 144, 52, 83, 224, 28, 239, 23, 14, 114, 79, 103, 86, 90, 90, 98, 202, 162, 10, 225, 18, 149, 123]);
}
#[test] fn vector_362() {
    let s = Schema::Vector(Box::new(Schema::Uint8), 31);
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31];
    let expected = Value::Sequence(vec![Value::Uint8(1),Value::Uint8(2),Value::Uint8(3),Value::Uint8(4),Value::Uint8(5),Value::Uint8(6),Value::Uint8(7),Value::Uint8(8),Value::Uint8(9),Value::Uint8(10),Value::Uint8(11),Value::Uint8(12),Value::Uint8(13),Value::Uint8(14),Value::Uint8(15),Value::Uint8(16),Value::Uint8(17),Value::Uint8(18),Value::Uint8(19),Value::Uint8(20),Value::Uint8(21),Value::Uint8(22),Value::Uint8(23),Value::Uint8(24),Value::Uint8(25),Value::Uint8(26),Value::Uint8(27),Value::Uint8(28),Value::Uint8(29),Value::Uint8(30),Value::Uint8(31)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 0]);
}
#[test] fn vector_363() {
    let s = Schema::Vector(Box::new(Schema::Uint8), 32);
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32];
    let expected = Value::Sequence(vec![Value::Uint8(1),Value::Uint8(2),Value::Uint8(3),Value::Uint8(4),Value::Uint8(5),Value::Uint8(6),Value::Uint8(7),Value::Uint8(8),Value::Uint8(9),Value::Uint8(10),Value::Uint8(11),Value::Uint8(12),Value::Uint8(13),Value::Uint8(14),Value::Uint8(15),Value::Uint8(16),Value::Uint8(17),Value::Uint8(18),Value::Uint8(19),Value::Uint8(20),Value::Uint8(21),Value::Uint8(22),Value::Uint8(23),Value::Uint8(24),Value::Uint8(25),Value::Uint8(26),Value::Uint8(27),Value::Uint8(28),Value::Uint8(29),Value::Uint8(30),Value::Uint8(31),Value::Uint8(32)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
}
#[test] fn vector_364() {
    let s = Schema::Vector(Box::new(Schema::Uint8), 33);
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33];
    let expected = Value::Sequence(vec![Value::Uint8(1),Value::Uint8(2),Value::Uint8(3),Value::Uint8(4),Value::Uint8(5),Value::Uint8(6),Value::Uint8(7),Value::Uint8(8),Value::Uint8(9),Value::Uint8(10),Value::Uint8(11),Value::Uint8(12),Value::Uint8(13),Value::Uint8(14),Value::Uint8(15),Value::Uint8(16),Value::Uint8(17),Value::Uint8(18),Value::Uint8(19),Value::Uint8(20),Value::Uint8(21),Value::Uint8(22),Value::Uint8(23),Value::Uint8(24),Value::Uint8(25),Value::Uint8(26),Value::Uint8(27),Value::Uint8(28),Value::Uint8(29),Value::Uint8(30),Value::Uint8(31),Value::Uint8(32),Value::Uint8(33)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [170, 90, 0, 249, 34, 60, 140, 68, 77, 51, 218, 139, 54, 119, 179, 238, 80, 72, 13, 20, 212, 218, 124, 215, 68, 122, 214, 157, 178, 85, 225, 213]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [170, 90, 0, 249, 34, 60, 140, 68, 77, 51, 218, 139, 54, 119, 179, 238, 80, 72, 13, 20, 212, 218, 124, 215, 68, 122, 214, 157, 178, 85, 225, 213]);
}
#[test] fn vector_365() {
    let s = Schema::Vector(Box::new(Schema::ByteVector(32)), 2);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Bytes(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),Value::Bytes(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75]);
}
#[test] fn vector_366() {
    let s = Schema::Vector(Box::new(Schema::Uint128), 2);
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32];
    let expected = Value::Sequence(vec![Value::Uint128(21345817372864405881847059188222722561),Value::Uint128(42696867846335054569745073772176806417)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
}
#[test] fn vector_367() {
    let s = Schema::Vector(Box::new(Schema::Uint128), 3);
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48];
    let expected = Value::Sequence(vec![Value::Uint128(21345817372864405881847059188222722561),Value::Uint128(42696867846335054569745073772176806417),Value::Uint128(64047918319805703257643088356130890273)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [194, 238, 235, 227, 105, 143, 151, 137, 17, 216, 231, 254, 227, 209, 202, 218, 52, 116, 117, 147, 10, 225, 181, 156, 226, 178, 73, 10, 149, 125, 206, 121]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [194, 238, 235, 227, 105, 143, 151, 137, 17, 216, 231, 254, 227, 209, 202, 218, 52, 116, 117, 147, 10, 225, 181, 156, 226, 178, 73, 10, 149, 125, 206, 121]);
}
#[test] fn vector_368() {
    let s = Schema::Vector(Box::new(Schema::Uint16), 16);
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32];
    let expected = Value::Sequence(vec![Value::Uint16(513),Value::Uint16(1027),Value::Uint16(1541),Value::Uint16(2055),Value::Uint16(2569),Value::Uint16(3083),Value::Uint16(3597),Value::Uint16(4111),Value::Uint16(4625),Value::Uint16(5139),Value::Uint16(5653),Value::Uint16(6167),Value::Uint16(6681),Value::Uint16(7195),Value::Uint16(7709),Value::Uint16(8223)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
}
#[test] fn vector_369() {
    let s = Schema::Vector(Box::new(Schema::Uint32), 8);
    let input: &[u8] = &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32];
    let expected = Value::Sequence(vec![Value::Uint32(67305985),Value::Uint32(134678021),Value::Uint32(202050057),Value::Uint32(269422093),Value::Uint32(336794129),Value::Uint32(404166165),Value::Uint32(471538201),Value::Uint32(538910237)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32]);
}
#[test] fn vector_370() {
    let s = Schema::Vector(Box::new(Schema::Bool), 8);
    let input: &[u8] = &[1, 0, 1, 1, 0, 0, 0, 1];
    let expected = Value::Sequence(vec![Value::Bool(true),Value::Bool(false),Value::Bool(true),Value::Bool(true),Value::Bool(false),Value::Bool(false),Value::Bool(false),Value::Bool(true)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 0, 1, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [1, 0, 1, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_371() {
    let s = Schema::Vector(Box::new(Schema::Uint8), 4);
    let input: &[u8] = &[0, 127, 128, 255];
    let expected = Value::Sequence(vec![Value::Uint8(0),Value::Uint8(127),Value::Uint8(128),Value::Uint8(255)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 127, 128, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 127, 128, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_372() {
    let s = Schema::Vector(Box::new(Schema::ByteVector(32)), 3);
    let input: &[u8] = &[17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51];
    let expected = Value::Sequence(vec![Value::Bytes(vec![17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17]),Value::Bytes(vec![34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34]),Value::Bytes(vec![51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [140, 115, 123, 133, 82, 42, 60, 244, 115, 230, 129, 239, 218, 255, 154, 191, 159, 4, 207, 248, 84, 70, 145, 201, 119, 12, 110, 20, 156, 170, 6, 252]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [140, 115, 123, 133, 82, 42, 60, 244, 115, 230, 129, 239, 218, 255, 154, 191, 159, 4, 207, 248, 84, 70, 145, 201, 119, 12, 110, 20, 156, 170, 6, 252]);
}
#[test] fn vector_373() {
    let s = Schema::Vector(Box::new(Schema::ByteVector(32)), 6);
    let input: &[u8] = &[17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102];
    let expected = Value::Sequence(vec![Value::Bytes(vec![17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17]),Value::Bytes(vec![34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34, 34]),Value::Bytes(vec![51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51, 51]),Value::Bytes(vec![68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68, 68]),Value::Bytes(vec![85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85]),Value::Bytes(vec![102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [73, 147, 242, 185, 101, 55, 60, 11, 52, 207, 225, 58, 123, 218, 125, 75, 248, 43, 95, 42, 0, 245, 241, 142, 61, 81, 46, 35, 146, 21, 207, 186]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [73, 147, 242, 185, 101, 55, 60, 11, 52, 207, 225, 58, 123, 218, 125, 75, 248, 43, 95, 42, 0, 245, 241, 142, 61, 81, 46, 35, 146, 21, 207, 186]);
}
#[test] fn vector_374() {
    let s = Schema::Vector(Box::new(Schema::ByteVector(32)), 8);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
    let expected = Value::Sequence(vec![Value::Bytes(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),Value::Bytes(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),Value::Bytes(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),Value::Bytes(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),Value::Bytes(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),Value::Bytes(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),Value::Bytes(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),Value::Bytes(vec![1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [145, 83, 39, 110, 154, 253, 234, 56, 89, 197, 9, 130, 11, 224, 162, 125, 218, 112, 1, 254, 98, 95, 126, 157, 31, 38, 208, 118, 205, 238, 244, 133]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [145, 83, 39, 110, 154, 253, 234, 56, 89, 197, 9, 130, 11, 224, 162, 125, 218, 112, 1, 254, 98, 95, 126, 157, 31, 38, 208, 118, 205, 238, 244, 133]);
}
#[test] fn vector_375() {
    let s = Schema::Vector(Box::new(Schema::ByteVector(32)), 8);
    let input: &[u8] = &[119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119];
    let expected = Value::Sequence(vec![Value::Bytes(vec![119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119]),Value::Bytes(vec![119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119]),Value::Bytes(vec![119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119]),Value::Bytes(vec![119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119]),Value::Bytes(vec![119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119]),Value::Bytes(vec![119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119]),Value::Bytes(vec![119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119]),Value::Bytes(vec![119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [247, 25, 130, 102, 144, 2, 95, 244, 174, 40, 31, 100, 205, 20, 173, 176, 123, 42, 12, 180, 72, 103, 162, 139, 141, 52, 140, 36, 34, 65, 230, 66]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [247, 25, 130, 102, 144, 2, 95, 244, 174, 40, 31, 100, 205, 20, 173, 176, 123, 42, 12, 180, 72, 103, 162, 139, 141, 52, 140, 36, 34, 65, 230, 66]);
}
#[test] fn vector_376() {
    let s = Schema::Vector(Box::new(Schema::Uint16), 3);
    let input: &[u8] = &[100, 0, 200, 0, 255, 255];
    let expected = Value::Sequence(vec![Value::Uint16(100),Value::Uint16(200),Value::Uint16(65535)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [100, 0, 200, 0, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [100, 0, 200, 0, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_377() {
    let s = Schema::Vector(Box::new(Schema::Uint16), 3);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint16(0),Value::Uint16(0),Value::Uint16(0)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_378() {
    let s = Schema::Vector(Box::new(Schema::Uint64), 4);
    let input: &[u8] = &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 255, 255, 255, 255, 255, 255, 255, 255];
    let expected = Value::Sequence(vec![Value::Uint64(1),Value::Uint64(4294967296),Value::Uint64(9223372036854775808),Value::Uint64(18446744073709551615)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 255, 255, 255, 255, 255, 255, 255, 255]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 255, 255, 255, 255, 255, 255, 255, 255]);
}
#[test] fn vector_379() {
    let s = Schema::Vector(Box::new(Schema::Uint64), 4);
    let input: &[u8] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let expected = Value::Sequence(vec![Value::Uint64(0),Value::Uint64(0),Value::Uint64(0),Value::Uint64(0)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
}
#[test] fn vector_380() {
    let s = Schema::Vector(Box::new(Schema::Uint8), 128);
    let input: &[u8] = &[170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187];
    let expected = Value::Sequence(vec![Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [251, 161, 22, 172, 149, 158, 98, 99, 220, 103, 59, 80, 194, 62, 16, 14, 45, 185, 192, 98, 32, 108, 166, 245, 52, 120, 208, 114, 30, 32, 28, 195]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [251, 161, 22, 172, 149, 158, 98, 99, 220, 103, 59, 80, 194, 62, 16, 14, 45, 185, 192, 98, 32, 108, 166, 245, 52, 120, 208, 114, 30, 32, 28, 195]);
}
#[test] fn vector_381() {
    let s = Schema::Vector(Box::new(Schema::Uint8), 128);
    let input: &[u8] = &[170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 187, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170, 170];
    let expected = Value::Sequence(vec![Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(187),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170),Value::Uint8(170)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [145, 238, 226, 97, 64, 129, 171, 2, 4, 29, 95, 125, 96, 220, 253, 72, 160, 46, 77, 3, 172, 177, 229, 252, 253, 182, 24, 201, 176, 2, 192, 16]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [145, 238, 226, 97, 64, 129, 171, 2, 4, 29, 95, 125, 96, 220, 253, 72, 160, 46, 77, 3, 172, 177, 229, 252, 253, 182, 24, 201, 176, 2, 192, 16]);
}
#[test] fn vector_382() {
    let s = Schema::Vector(Box::new(Schema::Uint8), 96);
    let input: &[u8] = &[255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255];
    let expected = Value::Sequence(vec![Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255),Value::Uint8(255)]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [74, 107, 166, 96, 209, 107, 77, 222, 21, 45, 0, 186, 130, 205, 222, 52, 130, 116, 17, 243, 65, 197, 107, 16, 46, 121, 98, 65, 9, 36, 173, 54]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [74, 107, 166, 96, 209, 107, 77, 222, 21, 45, 0, 186, 130, 205, 222, 52, 130, 116, 17, 243, 65, 197, 107, 16, 46, 121, 98, 65, 9, 36, 173, 54]);
}
#[test] fn vector_383() {
    let s = Schema::Vector(Box::new(Schema::ByteList(8)), 3);
    let input: &[u8] = &[12, 0, 0, 0, 13, 0, 0, 0, 17, 0, 0, 0, 170, 187, 204, 221, 238, 17, 34];
    let expected = Value::Sequence(vec![Value::Bytes(vec![170]),Value::Bytes(vec![187, 204, 221, 238]),Value::Bytes(vec![17, 34])]);
    assert_eq!(s.decode(input).unwrap(), expected);
    assert_eq!(s.encode(&expected).unwrap().as_slice(), input);
    assert_eq!(s.hash_tree_root(&expected).unwrap(), [137, 128, 15, 127, 83, 154, 156, 180, 212, 125, 218, 154, 61, 31, 221, 239, 54, 74, 9, 75, 54, 209, 42, 97, 123, 172, 163, 118, 42, 116, 47, 183]);
    let record = s.unpack(input).unwrap();
    assert_eq!(record.encode().as_slice(), input);
    assert_eq!(record.hash_tree_root(), [137, 128, 15, 127, 83, 154, 156, 180, 212, 125, 218, 154, 61, 31, 221, 239, 54, 74, 9, 75, 54, 209, 42, 97, 123, 172, 163, 118, 42, 116, 47, 183]);
}
#[test] fn proof_0() {
    let s = Schema::BitList(1024);
    let tree = s.tree(&s.decode(&[73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 1]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], &[&[73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146, 36, 73, 146],&[245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75],&[144, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(9, [129, 78, 225, 238, 170, 255, 110, 85, 124, 112, 255, 29, 235, 34, 26, 91, 134, 127, 143, 74, 178, 23, 135, 78, 253, 252, 20, 43, 252, 157, 134, 30])), true);
    let actual = tree.prove(9).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_1() {
    let s = Schema::ByteList(131072);
    let tree = s.tree(&s.decode(&[1, 8, 15, 22, 29, 36, 43, 50, 57, 64, 71, 78, 85, 92, 99, 106, 113, 120, 127, 134, 141, 148, 155, 162, 169, 176, 183, 190, 197, 204, 211, 218, 225, 232, 239, 246, 253, 4, 11, 18, 25, 32, 39, 46, 53, 60, 67, 74, 81, 88, 95, 102, 109, 116, 123, 130, 137, 144, 151, 158, 165, 172, 179, 186, 193, 200, 207, 214, 221, 228, 235, 242, 249, 0, 7, 14, 21, 28, 35, 42, 49, 56, 63, 70, 77, 84, 91, 98, 105, 112, 119, 126, 133, 140, 147, 154, 161, 168, 175, 182, 189, 196, 203, 210, 217, 224, 231, 238, 245, 252, 3, 10, 17, 24, 31, 38, 45, 52, 59, 66, 73, 80, 87, 94, 101, 108, 115, 122]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], &[&[60, 90, 47, 243, 23, 202, 255, 71, 232, 7, 4, 42, 42, 106, 56, 253, 153, 175, 211, 93, 179, 26, 40, 207, 40, 183, 175, 128, 135, 230, 160, 99]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(3, [100, 251, 198, 53, 194, 102, 177, 159, 120, 214, 3, 64, 253, 172, 151, 198, 112, 125, 124, 1, 110, 31, 32, 179, 118, 244, 228, 187, 14, 186, 197, 240])), true);
    let actual = tree.prove(3).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_2() {
    let s = Schema::ByteList(131072);
    let tree = s.tree(&s.decode(&[1, 8, 15, 22, 29, 36, 43, 50, 57, 64, 71, 78, 85, 92, 99, 106, 113, 120, 127, 134, 141, 148, 155, 162, 169, 176, 183, 190, 197, 204, 211, 218, 225, 232, 239, 246, 253, 4, 11, 18, 25, 32, 39, 46, 53, 60, 67, 74, 81, 88, 95, 102, 109, 116, 123, 130, 137, 144, 151, 158, 165, 172, 179, 186, 193, 200, 207, 214, 221, 228, 235, 242, 249, 0, 7, 14, 21, 28, 35, 42, 49, 56, 63, 70, 77, 84, 91, 98, 105, 112, 119, 126, 133, 140, 147, 154, 161, 168, 175, 182, 189, 196, 203, 210, 217, 224, 231, 238, 245, 252, 3, 10, 17, 24, 31, 38, 45, 52, 59, 66, 73, 80, 87, 94, 101, 108, 115, 122]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[161, 168, 175, 182, 189, 196, 203, 210, 217, 224, 231, 238, 245, 252, 3, 10, 17, 24, 31, 38, 45, 52, 59, 66, 73, 80, 87, 94, 101, 108, 115, 122], &[&[193, 200, 207, 214, 221, 228, 235, 242, 249, 0, 7, 14, 21, 28, 35, 42, 49, 56, 63, 70, 77, 84, 91, 98, 105, 112, 119, 126, 133, 140, 147, 154],&[102, 189, 70, 51, 237, 111, 113, 196, 236, 250, 71, 99, 191, 123, 161, 200, 236, 118, 18, 222, 154, 166, 192, 87, 138, 123, 103, 82, 7, 199, 30, 11],&[219, 86, 17, 78, 0, 253, 212, 193, 248, 92, 137, 43, 243, 90, 201, 168, 146, 137, 170, 236, 177, 235, 208, 169, 108, 222, 96, 106, 116, 139, 93, 113],&[199, 128, 9, 253, 240, 127, 197, 106, 17, 241, 34, 55, 6, 88, 163, 83, 170, 165, 66, 237, 99, 228, 76, 75, 193, 95, 244, 205, 16, 90, 179, 60],&[83, 109, 152, 131, 127, 45, 209, 101, 165, 93, 94, 234, 233, 20, 133, 149, 68, 114, 213, 111, 36, 109, 242, 86, 191, 60, 174, 25, 53, 42, 18, 60],&[158, 253, 224, 82, 170, 21, 66, 159, 174, 5, 186, 212, 208, 177, 215, 198, 77, 166, 77, 3, 215, 161, 133, 74, 88, 140, 44, 184, 67, 12, 13, 48],&[216, 141, 223, 238, 212, 0, 168, 117, 85, 150, 178, 25, 66, 193, 73, 126, 17, 76, 48, 46, 97, 24, 41, 15, 145, 230, 119, 41, 118, 4, 31, 161],&[135, 235, 13, 219, 165, 126, 53, 246, 210, 134, 103, 56, 2, 164, 175, 89, 117, 226, 37, 6, 199, 207, 76, 100, 187, 107, 229, 238, 17, 82, 127, 44],&[38, 132, 100, 118, 253, 95, 197, 74, 93, 67, 56, 81, 103, 201, 81, 68, 242, 100, 63, 83, 60, 200, 91, 185, 209, 107, 120, 47, 141, 125, 177, 147],&[80, 109, 134, 88, 45, 37, 36, 5, 184, 64, 1, 135, 146, 202, 210, 191, 18, 89, 241, 239, 90, 165, 248, 135, 225, 60, 178, 240, 9, 79, 81, 225],&[255, 255, 10, 215, 230, 89, 119, 47, 149, 52, 193, 149, 200, 21, 239, 196, 1, 78, 241, 225, 218, 237, 68, 4, 192, 99, 133, 209, 17, 146, 233, 43],&[108, 240, 65, 39, 219, 5, 68, 28, 216, 51, 16, 122, 82, 190, 133, 40, 104, 137, 14, 67, 23, 230, 160, 42, 180, 118, 131, 170, 117, 150, 66, 32],&[128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(8195, [100, 251, 198, 53, 194, 102, 177, 159, 120, 214, 3, 64, 253, 172, 151, 198, 112, 125, 124, 1, 110, 31, 32, 179, 118, 244, 228, 187, 14, 186, 197, 240])), true);
    let actual = tree.prove(8195).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_3() {
    let s = Schema::ByteVector(96);
    let tree = s.tree(&s.decode(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63], &[&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31],&[75, 159, 57, 228, 147, 79, 186, 39, 98, 243, 11, 156, 78, 231, 222, 245, 114, 80, 191, 187, 162, 236, 170, 88, 200, 216, 84, 220, 192, 105, 241, 129]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(5, [23, 200, 213, 202, 163, 215, 22, 46, 141, 173, 169, 13, 230, 231, 65, 120, 63, 61, 115, 115, 100, 152, 193, 30, 186, 52, 151, 79, 191, 84, 100, 243])), true);
    let actual = tree.prove(5).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_4() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Container(vec![Schema::Uint16,Schema::Uint16]),Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true]))]);
    let tree = s.tree(&s.decode(&[2, 52, 18, 66]).unwrap()).unwrap();
    assert!(tree.prove(16).is_none());
}
#[test] fn proof_5() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Container(vec![Schema::Uint16,Schema::Uint16]),Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true]))]);
    let tree = s.tree(&s.decode(&[1, 52, 18, 120, 86, 66]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[52, 18, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], &[&[120, 86, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[213, 205, 247, 68, 198, 93, 138, 60, 219, 200, 26, 20, 250, 67, 246, 8, 195, 183, 132, 155, 24, 251, 126, 192, 111, 208, 77, 197, 25, 229, 120, 146],&[5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(16, [36, 211, 149, 59, 3, 225, 228, 216, 120, 172, 2, 140, 208, 188, 53, 226, 131, 112, 146, 46, 219, 82, 160, 160, 80, 159, 39, 196, 37, 242, 28, 219])), true);
    let actual = tree.prove(16).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_6() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true]))]);
    let tree = s.tree(&s.decode(&[2, 52, 18, 66]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], &[&[234, 108, 131, 81, 169, 109, 0, 103, 103, 25, 252, 221, 218, 224, 237, 220, 193, 17, 103, 115, 65, 48, 84, 214, 74, 25, 224, 88, 192, 44, 139, 242]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(3, [8, 58, 239, 211, 32, 79, 109, 31, 8, 139, 60, 14, 170, 13, 201, 103, 180, 20, 171, 23, 126, 208, 221, 90, 126, 170, 6, 198, 114, 157, 26, 216])), true);
    let actual = tree.prove(3).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_7() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true]))]);
    let tree = s.tree(&s.decode(&[2, 52, 18, 66]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[66, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], &[&[52, 18, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75],&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(73, [8, 58, 239, 211, 32, 79, 109, 31, 8, 139, 60, 14, 170, 13, 201, 103, 180, 20, 171, 23, 126, 208, 221, 90, 126, 170, 6, 198, 114, 157, 26, 216])), true);
    let actual = tree.prove(73).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_8() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true]))]);
    let tree = s.tree(&s.decode(&[2, 52, 18, 66]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], &[&[2, 90, 117, 11, 111, 8, 150, 159, 92, 79, 100, 142, 61, 123, 212, 232, 45, 27, 226, 253, 177, 20, 111, 76, 44, 183, 175, 255, 42, 179, 77, 219],&[6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(8, [8, 58, 239, 211, 32, 79, 109, 31, 8, 139, 60, 14, 170, 13, 201, 103, 180, 20, 171, 23, 126, 208, 221, 90, 126, 170, 6, 198, 114, 157, 26, 216])), true);
    let actual = tree.prove(8).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_9() {
    let s = Schema::CompatibleUnion(vec![(1, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![true,false,true])),(2, Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint8])), vec![false,true,true]))]);
    let tree = s.tree(&s.decode(&[1, 52, 18, 66]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[66, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], &[&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75],&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[52, 18, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(73, [24, 239, 66, 156, 149, 224, 120, 70, 189, 196, 237, 111, 171, 238, 114, 137, 127, 146, 115, 80, 207, 97, 250, 161, 86, 130, 231, 118, 228, 70, 84, 120])), true);
    let actual = tree.prove(73).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_10() {
    let p = Proof::from_bytes(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31], &[&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[65, 40, 80, 143, 1, 26, 58, 92, 5, 135, 193, 38, 74, 103, 182, 127, 10, 159, 247, 207, 28, 242, 244, 7, 94, 43, 207, 181, 150, 184, 55, 191],&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(6, [105, 130, 231, 34, 113, 51, 221, 116, 174, 116, 145, 251, 45, 216, 41, 38, 126, 211, 242, 9, 23, 105, 235, 55, 73, 44, 179, 82, 95, 248, 113, 86])), false);
}
#[test] fn proof_11() {
    let p = Proof::from_bytes(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31], &[&[65, 40, 80, 143, 1, 26, 58, 92, 5, 135, 193, 38, 74, 103, 182, 127, 10, 159, 247, 207, 28, 242, 244, 7, 94, 43, 207, 181, 150, 184, 55, 191],&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(6, [105, 130, 231, 34, 113, 51, 221, 116, 174, 116, 145, 251, 45, 216, 41, 38, 126, 211, 242, 9, 23, 105, 235, 55, 73, 44, 179, 82, 95, 248, 113, 86])), false);
}
#[test] fn proof_12() {
    let p = Proof::from_bytes(&[105, 130, 231, 34, 113, 51, 221, 116, 174, 116, 145, 251, 45, 216, 41, 38, 126, 211, 242, 9, 23, 105, 235, 55, 73, 44, 179, 82, 95, 248, 113, 86], &[]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(1, [105, 130, 231, 34, 113, 51, 221, 116, 174, 116, 145, 251, 45, 216, 41, 38, 126, 211, 242, 9, 23, 105, 235, 55, 73, 44, 179, 82, 95, 248, 113, 86])), false);
}
#[test] fn proof_13() {
    let p = Proof::from_bytes(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31], &[&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(6, [105, 130, 231, 34, 113, 51, 221, 116, 174, 116, 145, 251, 45, 216, 41, 38, 126, 211, 242, 9, 23, 105, 235, 55, 73, 44, 179, 82, 95, 248, 113, 86])), false);
}
#[test] fn proof_14() {
    let p = Proof::from_bytes(&[1, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31], &[&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[65, 40, 80, 143, 1, 26, 58, 92, 5, 135, 193, 38, 74, 103, 182, 127, 10, 159, 247, 207, 28, 242, 244, 7, 94, 43, 207, 181, 150, 184, 55, 191]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(6, [105, 130, 231, 34, 113, 51, 221, 116, 174, 116, 145, 251, 45, 216, 41, 38, 126, 211, 242, 9, 23, 105, 235, 55, 73, 44, 179, 82, 95, 248, 113, 86])), false);
}
#[test] fn proof_15() {
    let p = Proof::from_bytes(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31], &[&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[65, 40, 80, 143, 1, 26, 58, 92, 5, 135, 193, 38, 74, 103, 182, 127, 10, 159, 247, 207, 28, 242, 244, 7, 94, 43, 207, 181, 150, 184, 55, 191]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(6, [105, 130, 231, 34, 113, 51, 221, 116, 174, 116, 145, 251, 45, 216, 41, 38, 126, 211, 242, 9, 23, 105, 235, 55, 73, 44, 179, 82, 95, 248, 113, 86])), false);
}
#[test] fn proof_16() {
    let s = Schema::Container(vec![Schema::Uint64,Schema::Uint64,Schema::ByteVector(32),Schema::Bool]);
    let tree = s.tree(&s.decode(&[216, 239, 47, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 1]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31], &[&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[65, 40, 80, 143, 1, 26, 58, 92, 5, 135, 193, 38, 74, 103, 182, 127, 10, 159, 247, 207, 28, 242, 244, 7, 94, 43, 207, 181, 150, 184, 55, 191]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(6, [105, 130, 231, 34, 113, 51, 221, 116, 174, 116, 145, 251, 45, 216, 41, 38, 126, 211, 242, 9, 23, 105, 235, 55, 73, 44, 179, 82, 95, 248, 113, 86])), true);
    let actual = tree.prove(6).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_17() {
    let s = Schema::Container(vec![Schema::Uint64,Schema::ByteVector(32),Schema::Container(vec![Schema::Uint64,Schema::ByteVector(32)]),Schema::Uint64]);
    let tree = s.tree(&s.decode(&[237, 95, 132, 0, 0, 0, 0, 0, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 1, 0, 0, 0, 1, 0, 0, 0, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 255, 0, 0, 0, 0, 0, 0, 0]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192], &[&[1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[240, 174, 231, 52, 182, 101, 126, 9, 154, 240, 115, 90, 213, 221, 111, 189, 54, 188, 188, 165, 75, 175, 1, 175, 131, 192, 236, 91, 174, 129, 102, 59]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(13, [3, 178, 69, 9, 190, 32, 62, 38, 230, 116, 107, 67, 79, 202, 143, 205, 63, 97, 98, 155, 162, 102, 142, 151, 227, 129, 32, 247, 117, 216, 213, 68])), true);
    let actual = tree.prove(13).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_18() {
    let s = Schema::List(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint16])), 8);
    let tree = s.tree(&s.decode(&[1, 0, 2, 0, 3, 0, 4, 0]).unwrap()).unwrap();
    assert!(tree.prove(42).is_none());
}
#[test] fn proof_19() {
    let s = Schema::List(Box::new(Schema::Container(vec![Schema::Uint16,Schema::Uint16])), 8);
    let tree = s.tree(&s.decode(&[1, 0, 2, 0, 3, 0, 4, 0]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], &[&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75],&[146, 245, 219, 242, 220, 199, 4, 149, 115, 6, 109, 238, 5, 185, 188, 72, 137, 104, 102, 183, 83, 109, 134, 16, 109, 222, 118, 36, 212, 101, 91, 214],&[2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(21, [183, 227, 182, 90, 217, 234, 166, 24, 169, 210, 74, 85, 17, 143, 92, 130, 228, 240, 124, 175, 118, 222, 238, 227, 64, 27, 176, 170, 17, 232, 141, 74])), true);
    let actual = tree.prove(21).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_20() {
    let s = Schema::List(Box::new(Schema::Container(vec![Schema::Uint64,Schema::ByteVector(32)])), 4);
    let tree = s.tree(&s.decode(&[1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 0, 0, 0, 0, 0, 0, 0, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[177, 111, 200, 114, 191, 245, 141, 174, 214, 239, 174, 237, 178, 19, 170, 193, 25, 108, 108, 109, 235, 164, 154, 117, 185, 155, 38, 229, 166, 96, 110, 190], &[&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[238, 112, 234, 36, 213, 70, 77, 163, 180, 76, 213, 63, 111, 207, 238, 184, 183, 150, 240, 69, 29, 63, 83, 107, 122, 172, 125, 177, 137, 43, 39, 215],&[3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(10, [242, 246, 146, 47, 227, 91, 199, 34, 176, 221, 109, 16, 91, 23, 32, 174, 60, 115, 156, 82, 143, 115, 204, 4, 208, 16, 143, 50, 138, 81, 252, 46])), true);
    let actual = tree.prove(10).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_21() {
    let s = Schema::List(Box::new(Schema::Uint64), 8);
    let tree = s.tree(&s.decode(&[11, 0, 0, 0, 0, 0, 0, 0, 22, 0, 0, 0, 0, 0, 0, 0, 33, 0, 0, 0, 0, 0, 0, 0, 44, 0, 0, 0, 0, 0, 0, 0, 55, 0, 0, 0, 0, 0, 0, 0]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], &[&[34, 96, 243, 32, 230, 202, 56, 89, 252, 2, 247, 77, 80, 162, 242, 71, 61, 44, 236, 135, 154, 237, 227, 231, 45, 111, 1, 147, 217, 73, 20, 98]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(3, [55, 76, 253, 149, 179, 241, 166, 89, 130, 158, 1, 234, 190, 212, 239, 0, 245, 23, 191, 45, 36, 225, 102, 69, 243, 37, 158, 87, 80, 18, 118, 138])), true);
    let actual = tree.prove(3).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_22() {
    let s = Schema::List(Box::new(Schema::Uint64), 8);
    let tree = s.tree(&s.decode(&[11, 0, 0, 0, 0, 0, 0, 0, 22, 0, 0, 0, 0, 0, 0, 0, 33, 0, 0, 0, 0, 0, 0, 0, 44, 0, 0, 0, 0, 0, 0, 0, 55, 0, 0, 0, 0, 0, 0, 0]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[11, 0, 0, 0, 0, 0, 0, 0, 22, 0, 0, 0, 0, 0, 0, 0, 33, 0, 0, 0, 0, 0, 0, 0, 44, 0, 0, 0, 0, 0, 0, 0], &[&[55, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(4, [55, 76, 253, 149, 179, 241, 166, 89, 130, 158, 1, 234, 190, 212, 239, 0, 245, 23, 191, 45, 36, 225, 102, 69, 243, 37, 158, 87, 80, 18, 118, 138])), true);
    let actual = tree.prove(4).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_23() {
    let s = Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![]);
    let tree = s.tree(&s.decode(&[17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[44, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], &[&[9, 129, 185, 120, 9, 90, 175, 25, 26, 249, 197, 249, 229, 13, 11, 68, 253, 52, 79, 150, 230, 66, 90, 31, 98, 36, 89, 62, 183, 161, 156, 173]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(3, [25, 252, 95, 207, 95, 46, 30, 204, 142, 107, 5, 96, 173, 177, 156, 44, 70, 231, 141, 123, 65, 104, 110, 143, 203, 213, 243, 189, 230, 238, 23, 183])), true);
    let actual = tree.prove(3).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_24() {
    let s = Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![]);
    let tree = s.tree(&s.decode(&[17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17], &[&[23, 218, 26, 17, 156, 120, 250, 100, 250, 45, 75, 240, 116, 33, 161, 233, 34, 153, 105, 13, 251, 235, 252, 249, 57, 39, 250, 37, 88, 4, 150, 141],&[44, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(4, [25, 252, 95, 207, 95, 46, 30, 204, 142, 107, 5, 96, 173, 177, 156, 44, 70, 231, 141, 123, 65, 104, 110, 143, 203, 213, 243, 189, 230, 238, 23, 183])), true);
    let actual = tree.prove(4).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_25() {
    let s = Schema::Progressive(Box::new(Schema::BitList(usize::MAX)), vec![]);
    let tree = s.tree(&s.decode(&[17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[17, 17, 17, 17, 17, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], &[&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75],&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17, 17],&[44, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(40, [25, 252, 95, 207, 95, 46, 30, 204, 142, 107, 5, 96, 173, 177, 156, 44, 70, 231, 141, 123, 65, 104, 110, 143, 203, 213, 243, 189, 230, 238, 23, 183])), true);
    let actual = tree.prove(40).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_26() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Container(vec![Schema::Uint64,Schema::ByteVector(32)])])), vec![true,false,true]);
    let tree = s.tree(&s.decode(&[237, 254, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], &[&[188, 142, 248, 75, 186, 69, 62, 241, 110, 100, 142, 232, 220, 253, 176, 133, 170, 35, 106, 19, 153, 66, 18, 67, 29, 95, 234, 20, 29, 240, 228, 129]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(3, [91, 135, 114, 231, 150, 87, 95, 230, 181, 49, 172, 151, 67, 0, 177, 138, 155, 39, 114, 91, 44, 113, 20, 27, 95, 63, 219, 248, 27, 38, 137, 52])), true);
    let actual = tree.prove(3).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_27() {
    let s = Schema::Progressive(Box::new(Schema::Container(vec![Schema::Uint64,Schema::Container(vec![Schema::Uint64,Schema::ByteVector(32)])])), vec![true,false,true]);
    let tree = s.tree(&s.decode(&[237, 254, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183], &[&[1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75],&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[237, 254, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(83, [91, 135, 114, 231, 150, 87, 95, 230, 181, 49, 172, 151, 67, 0, 177, 138, 155, 39, 114, 91, 44, 113, 20, 27, 95, 63, 219, 248, 27, 38, 137, 52])), true);
    let actual = tree.prove(83).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_28() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let tree = s.tree(&s.decode(&[0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0]).unwrap()).unwrap();
    assert!(tree.prove(352).is_none());
}
#[test] fn proof_29() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let tree = s.tree(&s.decode(&[0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]).unwrap()).unwrap();
    assert!(tree.prove(40).is_none());
}
#[test] fn proof_30() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let tree = s.tree(&s.decode(&[0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 11, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 13, 0, 0, 0, 0, 0, 0, 0, 14, 0, 0, 0, 0, 0, 0, 0, 15, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 17, 0, 0, 0, 0, 0, 0, 0, 18, 0, 0, 0, 0, 0, 0, 0, 19, 0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0, 0, 0, 0, 0]).unwrap()).unwrap();
    assert!(tree.prove(2944).is_none());
}
#[test] fn proof_31() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Container(vec![Schema::Uint64,Schema::ByteVector(32)])), usize::MAX)), vec![]);
    let tree = s.tree(&s.decode(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 0, 0, 0, 0, 0, 0, 0, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 4, 0, 0, 0, 0, 0, 0, 0, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 5, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1], &[&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[108, 35, 238, 26, 64, 103, 144, 124, 30, 33, 86, 197, 223, 68, 123, 249, 198, 177, 184, 130, 104, 175, 25, 198, 80, 204, 38, 39, 41, 215, 217, 29],&[203, 62, 162, 55, 212, 152, 243, 67, 212, 247, 14, 226, 65, 28, 78, 191, 148, 42, 163, 60, 153, 151, 155, 199, 145, 195, 9, 204, 26, 188, 128, 19],&[8, 192, 4, 70, 98, 167, 40, 104, 149, 213, 143, 244, 105, 29, 153, 77, 34, 243, 219, 33, 38, 74, 75, 53, 79, 245, 128, 177, 105, 35, 92, 147],&[245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75],&[6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(81, [120, 22, 42, 222, 43, 42, 47, 134, 51, 245, 146, 184, 169, 32, 149, 242, 32, 239, 226, 5, 13, 53, 175, 63, 119, 174, 133, 68, 225, 106, 180, 70])), true);
    let actual = tree.prove(81).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_32() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Container(vec![Schema::Uint64,Schema::ByteVector(32)])), usize::MAX)), vec![]);
    let tree = s.tree(&s.decode(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 0, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 3, 0, 0, 0, 0, 0, 0, 0, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 4, 0, 0, 0, 0, 0, 0, 0, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 5, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5], &[&[5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75],&[219, 86, 17, 78, 0, 253, 212, 193, 248, 92, 137, 43, 243, 90, 201, 168, 146, 137, 170, 236, 177, 235, 208, 169, 108, 222, 96, 106, 116, 139, 93, 113],&[199, 128, 9, 253, 240, 127, 197, 106, 17, 241, 34, 55, 6, 88, 163, 83, 170, 165, 66, 237, 99, 228, 76, 75, 193, 95, 244, 205, 16, 90, 179, 60],&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[144, 224, 110, 234, 113, 212, 250, 97, 96, 76, 11, 126, 121, 62, 79, 152, 29, 186, 63, 0, 19, 132, 91, 226, 136, 17, 37, 28, 157, 225, 254, 129],&[245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75],&[6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(705, [120, 22, 42, 222, 43, 42, 47, 134, 51, 245, 146, 184, 169, 32, 149, 242, 32, 239, 226, 5, 13, 53, 175, 63, 119, 174, 133, 68, 225, 106, 180, 70])), true);
    let actual = tree.prove(705).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_33() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::Uint64), usize::MAX)), vec![]);
    let tree = s.tree(&s.decode(&[0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 10, 0, 0, 0, 0, 0, 0, 0, 11, 0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 13, 0, 0, 0, 0, 0, 0, 0, 14, 0, 0, 0, 0, 0, 0, 0, 15, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 17, 0, 0, 0, 0, 0, 0, 0, 18, 0, 0, 0, 0, 0, 0, 0, 19, 0, 0, 0, 0, 0, 0, 0, 20, 0, 0, 0, 0, 0, 0, 0, 21, 0, 0, 0, 0, 0, 0, 0, 22, 0, 0, 0, 0, 0, 0, 0, 23, 0, 0, 0, 0, 0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 25, 0, 0, 0, 0, 0, 0, 0, 26, 0, 0, 0, 0, 0, 0, 0, 27, 0, 0, 0, 0, 0, 0, 0, 28, 0, 0, 0, 0, 0, 0, 0, 29, 0, 0, 0, 0, 0, 0, 0]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[24, 0, 0, 0, 0, 0, 0, 0, 25, 0, 0, 0, 0, 0, 0, 0, 26, 0, 0, 0, 0, 0, 0, 0, 27, 0, 0, 0, 0, 0, 0, 0], &[&[20, 0, 0, 0, 0, 0, 0, 0, 21, 0, 0, 0, 0, 0, 0, 0, 22, 0, 0, 0, 0, 0, 0, 0, 23, 0, 0, 0, 0, 0, 0, 0],&[60, 58, 115, 105, 6, 180, 99, 230, 114, 199, 3, 226, 65, 72, 130, 88, 205, 99, 183, 47, 56, 12, 32, 43, 246, 171, 149, 16, 16, 226, 121, 97],&[219, 86, 17, 78, 0, 253, 212, 193, 248, 92, 137, 43, 243, 90, 201, 168, 146, 137, 170, 236, 177, 235, 208, 169, 108, 222, 96, 106, 116, 139, 93, 113],&[199, 128, 9, 253, 240, 127, 197, 106, 17, 241, 34, 55, 6, 88, 163, 83, 170, 165, 66, 237, 99, 228, 76, 75, 193, 95, 244, 205, 16, 90, 179, 60],&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[98, 221, 177, 197, 106, 26, 72, 207, 2, 194, 115, 154, 178, 143, 199, 165, 146, 206, 195, 169, 106, 199, 178, 193, 58, 208, 176, 63, 198, 145, 189, 3],&[0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0],&[30, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(353, [191, 206, 140, 131, 38, 171, 118, 145, 237, 6, 26, 7, 95, 59, 159, 162, 4, 146, 138, 102, 42, 66, 136, 95, 237, 85, 141, 51, 79, 98, 60, 38])), true);
    let actual = tree.prove(353).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_34() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::ByteVector(32)), usize::MAX)), vec![]);
    let tree = s.tree(&s.decode(&[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 211, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 218, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 225, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 232, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 239, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 246, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 253, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 18, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 32, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 39, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 46, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 53, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 60, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 67, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 74, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 81, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 95, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 102, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 109, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 116, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 123, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 130, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 137, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 144, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 151, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 158, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 172, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 179, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 186, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 193, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 200, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 207, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 214, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 221, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 228, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 235, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 242, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 249, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 21, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 35, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 42, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 49, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 56, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 70, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 77, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 84, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 91, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 98, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 105, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 112, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 119, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 126, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 133, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 140, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 147, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 154, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 161, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 168, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 175, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182, 182]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36], &[&[43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43],&[72, 78, 233, 34, 37, 139, 137, 102, 70, 156, 126, 178, 235, 66, 157, 158, 208, 210, 24, 138, 243, 48, 240, 92, 169, 87, 169, 37, 68, 113, 37, 6],&[182, 136, 198, 19, 251, 19, 30, 115, 126, 49, 252, 69, 253, 19, 211, 169, 254, 15, 34, 127, 99, 55, 85, 172, 102, 29, 208, 201, 163, 223, 105, 35],&[78, 210, 151, 43, 9, 1, 189, 21, 248, 155, 128, 170, 26, 179, 10, 249, 173, 60, 218, 154, 156, 44, 209, 186, 216, 126, 36, 184, 158, 229, 178, 44],&[212, 16, 206, 14, 240, 73, 92, 246, 133, 213, 97, 209, 56, 95, 44, 7, 136, 102, 212, 16, 72, 136, 171, 164, 7, 241, 209, 90, 152, 219, 174, 80],&[251, 82, 188, 10, 126, 7, 123, 24, 141, 99, 91, 242, 146, 129, 146, 67, 7, 167, 167, 192, 146, 195, 207, 8, 73, 64, 226, 12, 159, 236, 217, 55],&[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],&[100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(352, [13, 105, 208, 188, 155, 66, 97, 174, 179, 26, 183, 124, 217, 187, 134, 223, 23, 58, 252, 4, 139, 0, 80, 82, 152, 86, 209, 165, 50, 134, 55, 253])), true);
    let actual = tree.prove(352).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_35() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::ByteVector(32)), usize::MAX)), vec![]);
    let tree = s.tree(&s.decode(&[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36], &[&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[245, 165, 253, 66, 209, 106, 32, 48, 39, 152, 239, 110, 211, 9, 151, 155, 67, 0, 61, 35, 32, 217, 240, 232, 234, 152, 49, 169, 39, 89, 251, 75],&[219, 86, 17, 78, 0, 253, 212, 193, 248, 92, 137, 43, 243, 90, 201, 168, 146, 137, 170, 236, 177, 235, 208, 169, 108, 222, 96, 106, 116, 139, 93, 113],&[199, 128, 9, 253, 240, 127, 197, 106, 17, 241, 34, 55, 6, 88, 163, 83, 170, 165, 66, 237, 99, 228, 76, 75, 193, 95, 244, 205, 16, 90, 179, 60],&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],&[251, 82, 188, 10, 126, 7, 123, 24, 141, 99, 91, 242, 146, 129, 146, 67, 7, 167, 167, 192, 146, 195, 207, 8, 73, 64, 226, 12, 159, 236, 217, 55],&[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],&[6, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(352, [91, 124, 64, 151, 101, 210, 172, 89, 172, 136, 198, 10, 111, 248, 3, 247, 95, 200, 18, 240, 3, 117, 12, 60, 226, 11, 97, 178, 90, 161, 131, 157])), true);
    let actual = tree.prove(352).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn proof_36() {
    let s = Schema::Progressive(Box::new(Schema::List(Box::new(Schema::ByteVector(32)), usize::MAX)), vec![]);
    let tree = s.tree(&s.decode(&[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 15, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 22, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 57, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 64, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 71, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 78, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 92, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 106, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 113, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 120, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 134, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 141, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 148, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 155, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 162, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 169, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 176, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 183, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 190, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 197, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204, 204]).unwrap()).unwrap();
    let p = Proof::from_bytes(&[36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36], &[&[43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43, 43],&[72, 78, 233, 34, 37, 139, 137, 102, 70, 156, 126, 178, 235, 66, 157, 158, 208, 210, 24, 138, 243, 48, 240, 92, 169, 87, 169, 37, 68, 113, 37, 6],&[182, 136, 198, 19, 251, 19, 30, 115, 126, 49, 252, 69, 253, 19, 211, 169, 254, 15, 34, 127, 99, 55, 85, 172, 102, 29, 208, 201, 163, 223, 105, 35],&[78, 210, 151, 43, 9, 1, 189, 21, 248, 155, 128, 170, 26, 179, 10, 249, 173, 60, 218, 154, 156, 44, 209, 186, 216, 126, 36, 184, 158, 229, 178, 44],&[251, 157, 232, 151, 224, 189, 9, 47, 47, 157, 255, 14, 229, 162, 139, 181, 34, 159, 154, 24, 172, 120, 154, 100, 131, 17, 64, 82, 99, 12, 222, 42],&[251, 82, 188, 10, 126, 7, 123, 24, 141, 99, 91, 242, 146, 129, 146, 67, 7, 167, 167, 192, 146, 195, 207, 8, 73, 64, 226, 12, 159, 236, 217, 55],&[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],&[30, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]]);
    assert_eq!(p.as_ref().is_some_and(|p| p.verify(352, [140, 2, 108, 217, 115, 207, 54, 2, 53, 80, 243, 85, 32, 114, 185, 44, 100, 1, 211, 51, 184, 54, 86, 15, 111, 232, 99, 24, 136, 1, 217, 96])), true);
    let actual = tree.prove(352).unwrap();
    let expected = p.unwrap();
    assert_eq!(actual.leaf, expected.leaf);
    assert_eq!(actual.siblings, expected.siblings);
}
#[test] fn multiproof_0() {
    let p = MultiProof { leaves: vec![], helpers: vec![] };
    assert_eq!(p.verify(&[], [191, 227, 198, 101, 210, 229, 97, 241, 59, 48, 96, 108, 88, 12, 183, 3, 178, 4, 18, 135, 226, 18, 173, 225, 16, 240, 191, 216, 86, 62, 33, 187]), false);
}
#[test] fn multiproof_1() {
    let p = MultiProof { leaves: vec![[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]], helpers: vec![[4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]] };
    assert_eq!(p.verify(&[4, 6], [191, 227, 198, 101, 210, 229, 97, 241, 59, 48, 96, 108, 88, 12, 183, 3, 178, 4, 18, 135, 226, 18, 173, 225, 16, 240, 191, 216, 86, 62, 33, 187]), false);
}
#[test] fn multiproof_2() {
    let p = MultiProof { leaves: vec![[186, 110, 13, 196, 114, 49, 185, 229, 227, 21, 64, 14, 132, 72, 1, 216, 251, 181, 67, 149, 185, 249, 11, 208, 246, 180, 243, 15, 169, 8, 84, 244], [192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192, 192]], helpers: vec![] };
    assert_eq!(p.verify(&[6, 13], [3, 178, 69, 9, 190, 32, 62, 38, 230, 116, 107, 67, 79, 202, 143, 205, 63, 97, 98, 155, 162, 102, 142, 151, 227, 129, 32, 247, 117, 216, 213, 68]), false);
}
#[test] fn multiproof_3() {
    let p = MultiProof { leaves: vec![[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]], helpers: vec![[4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]] };
    assert_eq!(p.verify(&[4, 6], [191, 227, 198, 101, 210, 229, 97, 241, 59, 48, 96, 108, 88, 12, 183, 3, 178, 4, 18, 135, 226, 18, 173, 225, 16, 240, 191, 216, 86, 62, 33, 187]), false);
}
#[test] fn multiproof_4() {
    let p = MultiProof { leaves: vec![[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]], helpers: vec![] };
    assert_eq!(p.verify(&[4, 4], [191, 227, 198, 101, 210, 229, 97, 241, 59, 48, 96, 108, 88, 12, 183, 3, 178, 4, 18, 135, 226, 18, 173, 225, 16, 240, 191, 216, 86, 62, 33, 187]), false);
}
#[test] fn multiproof_5() {
    let p = MultiProof { leaves: vec![[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]], helpers: vec![[4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]] };
    assert_eq!(p.verify(&[4, 6], [191, 227, 198, 101, 210, 229, 97, 241, 59, 48, 96, 108, 88, 12, 183, 3, 178, 4, 18, 135, 226, 18, 173, 225, 16, 240, 191, 216, 86, 62, 33, 187]), false);
}
#[test] fn multiproof_6() {
    let s = Schema::Container(vec![Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64]);
    let tree = s.tree(&s.decode(&[1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0]).unwrap()).unwrap();
    let p = MultiProof { leaves: vec![[3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]], helpers: vec![[4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [255, 85, 201, 121, 118, 168, 64, 180, 206, 217, 100, 237, 73, 227, 121, 69, 148, 186, 63, 103, 82, 56, 181, 253, 37, 210, 130, 182, 15, 112, 161, 148]] };
    assert_eq!(p.verify(&[6], [191, 227, 198, 101, 210, 229, 97, 241, 59, 48, 96, 108, 88, 12, 183, 3, 178, 4, 18, 135, 226, 18, 173, 225, 16, 240, 191, 216, 86, 62, 33, 187]), true);
    let actual = tree.prove_many(&[6]).unwrap();
    assert_eq!(actual.leaves, p.leaves);
    assert_eq!(actual.helpers, p.helpers);
}
#[test] fn multiproof_7() {
    let s = Schema::Container(vec![Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64]);
    let tree = s.tree(&s.decode(&[100, 0, 0, 0, 0, 0, 0, 0, 101, 0, 0, 0, 0, 0, 0, 0, 102, 0, 0, 0, 0, 0, 0, 0, 103, 0, 0, 0, 0, 0, 0, 0, 104, 0, 0, 0, 0, 0, 0, 0, 105, 0, 0, 0, 0, 0, 0, 0, 106, 0, 0, 0, 0, 0, 0, 0, 107, 0, 0, 0, 0, 0, 0, 0]).unwrap()).unwrap();
    let p = MultiProof { leaves: vec![[100, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [101, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [106, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]], helpers: vec![[107, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [58, 134, 22, 130, 38, 213, 81, 138, 184, 249, 244, 0, 38, 9, 23, 201, 27, 198, 217, 86, 247, 149, 174, 218, 138, 240, 61, 40, 130, 251, 159, 64], [149, 118, 203, 55, 126, 65, 56, 177, 184, 183, 123, 24, 238, 69, 30, 241, 207, 14, 211, 94, 204, 172, 36, 237, 194, 199, 178, 196, 209, 20, 140, 201]] };
    assert_eq!(p.verify(&[8, 9, 14], [172, 174, 216, 161, 185, 177, 70, 220, 82, 109, 242, 39, 31, 134, 251, 143, 24, 53, 135, 207, 85, 0, 138, 86, 178, 190, 132, 7, 168, 126, 219, 200]), true);
    let actual = tree.prove_many(&[8, 9, 14]).unwrap();
    assert_eq!(actual.leaves, p.leaves);
    assert_eq!(actual.helpers, p.helpers);
}
#[test] fn multiproof_8() {
    let s = Schema::Container(vec![Schema::Uint64,Schema::Uint64,Schema::Uint64,Schema::Uint64]);
    let tree = s.tree(&s.decode(&[1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0]).unwrap()).unwrap();
    let p = MultiProof { leaves: vec![[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]], helpers: vec![[4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]] };
    assert_eq!(p.verify(&[4, 6], [191, 227, 198, 101, 210, 229, 97, 241, 59, 48, 96, 108, 88, 12, 183, 3, 178, 4, 18, 135, 226, 18, 173, 225, 16, 240, 191, 216, 86, 62, 33, 187]), true);
    let actual = tree.prove_many(&[4, 6]).unwrap();
    assert_eq!(actual.leaves, p.leaves);
    assert_eq!(actual.helpers, p.helpers);
}
#[test] fn multiproof_9() {
    let s = Schema::List(Box::new(Schema::Uint64), 8);
    let tree = s.tree(&s.decode(&[11, 0, 0, 0, 0, 0, 0, 0, 22, 0, 0, 0, 0, 0, 0, 0, 33, 0, 0, 0, 0, 0, 0, 0, 44, 0, 0, 0, 0, 0, 0, 0, 55, 0, 0, 0, 0, 0, 0, 0]).unwrap()).unwrap();
    let p = MultiProof { leaves: vec![[11, 0, 0, 0, 0, 0, 0, 0, 22, 0, 0, 0, 0, 0, 0, 0, 33, 0, 0, 0, 0, 0, 0, 0, 44, 0, 0, 0, 0, 0, 0, 0], [5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]], helpers: vec![[55, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]] };
    assert_eq!(p.verify(&[4, 3], [55, 76, 253, 149, 179, 241, 166, 89, 130, 158, 1, 234, 190, 212, 239, 0, 245, 23, 191, 45, 36, 225, 102, 69, 243, 37, 158, 87, 80, 18, 118, 138]), true);
    let actual = tree.prove_many(&[4, 3]).unwrap();
    assert_eq!(actual.leaves, p.leaves);
    assert_eq!(actual.helpers, p.helpers);
}
