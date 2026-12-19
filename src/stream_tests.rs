use super::*;

#[test]
fn stream_every_split() {
    let schema = Schema::Container(vec![Schema::Bool, Schema::ByteList(5), Schema::BitList(9)]);
    let value = Value::Sequence(vec![Value::Bool(true), Value::Bytes(vec![]), Value::Bits(vec![true; 9])]);
    let bytes = schema.encode(&value).unwrap();
    for i in 0..=bytes.len() {
        let mut writer = schema.encoder(&value).unwrap();
        let mut first = vec![99];
        assert_eq!(writer.write(&mut first, i), i);
        assert_eq!(writer.remaining(), bytes.len() - i);
        let mut second = Vec::new();
        assert_eq!(writer.write(&mut second, usize::MAX), bytes.len() - i);
        assert_eq!(writer.write(&mut second, 1), 0);
        assert_eq!(first[0], 99);
        assert_eq!(&first[1..], &bytes[..i]);
        assert_eq!(&second[..], &bytes[i..]);
        let mut reader = Decoder::new();
        reader.feed(&first[1..]).unwrap();
        reader.feed(&[]).unwrap();
        reader.feed(&second).unwrap();
        assert_eq!(reader.finish(&schema), schema.decode(&bytes));
    }
}

#[test]
fn stream_empty_and_rejected_frames() {
    let mut writer = Schema::ByteList(0).encoder(&Value::Bytes(vec![])).unwrap();
    assert_eq!(writer.write(&mut Vec::new(), 4), 0);
    assert_eq!(Decoder::new().finish(&Schema::ByteList(0)), Ok(Value::Bytes(vec![])));
    assert!(Schema::Bool.encoder(&Value::Uint8(1)).is_err());
    let mut reader = Decoder::new();
    reader.feed(&[2]).unwrap();
    assert_eq!(reader.finish(&Schema::Bool), Err(Error::Boolean));
    let schema = Schema::List(Box::new(Schema::ByteList(3)), 2);
    let mut reader = Decoder::new();
    reader.feed(&[4, 0]).unwrap();
    reader.feed(&[0]).unwrap();
    assert_eq!(reader.finish(&schema), schema.decode(&[4, 0, 0]));
}
