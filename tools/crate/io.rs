//! `std::io` for the struct streams: any `Write` as a `Sink`, and any `Read` as a `Source`. The packaged crate alone has
//! this module, and nothing here is proved.

use crate::structs::flow::{Sink, Source};
use std::io::{self, Read, Write};

/// A `Write` as a sink: `value.ssz_write_to(minimal, &mut sink)?`, then `sink.finish()?` for the writer or its first error.
/// After an error it takes the remaining bytes and drops them.
pub struct ToWriter<W> {
    writer: W,
    error: Option<io::Error>,
}

impl<W: Write> ToWriter<W> {
    pub fn new(writer: W) -> Self { ToWriter { writer, error: None } }

    /// The writer, if it took every byte. This doesn't flush it.
    pub fn finish(self) -> io::Result<W> {
        match self.error { None => Ok(self.writer), Some(e) => Err(e) }
    }
}

impl<W: Write> Sink for ToWriter<W> {
    fn put(&mut self, bytes: &[u8]) {
        if self.error.is_none() { self.error = self.writer.write_all(bytes).err(); }
    }
}

/// A `Read` as a source. A read error looks like the end of the bytes, so `ssz_read_from` refuses, and `error` has it.
pub struct FromReader<R> {
    reader: R,
    error: Option<io::Error>,
}

impl<R: Read> FromReader<R> {
    pub fn new(reader: R) -> Self { FromReader { reader, error: None } }

    /// What stopped the reader, if a read error did.
    pub fn error(&self) -> Option<&io::Error> { self.error.as_ref() }

    /// The reader, right after the bytes that were taken.
    pub fn into_inner(self) -> R { self.reader }
}

impl<R: Read> Source for FromReader<R> {
    fn fetch(&mut self, n: usize, out: &mut Vec<u8>) -> bool {
        if self.error.is_some() { return false; }
        // Room grows as bytes come, so a length that lies costs no memory.
        match self.reader.by_ref().take(n as u64).read_to_end(out) {
            Ok(k) => k == n,
            Err(e) => { self.error = Some(e); false }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structs::deneb::SignedBeaconBlock;

    /// Three bytes at a time, then an error after `good` of them.
    struct Slow<'a>(&'a [u8], usize);

    impl Read for Slow<'_> {
        fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
            if self.1 == 0 { return Err(io::ErrorKind::ConnectionReset.into()); }
            let n = out.len().min(3).min(self.0.len()).min(self.1);
            out[..n].copy_from_slice(&self.0[..n]);
            self.0 = &self.0[n..];
            self.1 -= n;
            Ok(n)
        }
    }

    struct Full(usize);

    impl Write for Full {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if bytes.len() > self.0 { return Err(io::ErrorKind::StorageFull.into()); }
            self.0 -= bytes.len();
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> { Ok(()) }
    }

    #[test]
    fn blocks_go_through_readers_and_writers() {
        let schema = crate::deneb::block(false);
        let bytes = schema.encode(&schema.default_value().unwrap()).unwrap();
        let mut block = SignedBeaconBlock::ssz_decode(&bytes, false).unwrap();
        block.message.body.execution_payload.transactions = vec![crate::structs::Transaction(vec![5; 40000]); 4];
        let bytes = block.ssz_encode(false).unwrap();

        let mut sink = ToWriter::new(Vec::new());
        block.ssz_write_to(false, &mut sink).unwrap();
        assert_eq!(sink.finish().unwrap(), bytes);
        let mut full = ToWriter::new(Full(100000));
        block.ssz_write_to(false, &mut full).unwrap();
        assert_eq!(full.finish().err().unwrap().kind(), io::ErrorKind::StorageFull);

        let mut source = FromReader::new(Slow(&bytes, usize::MAX));
        assert_eq!(SignedBeaconBlock::ssz_read_from(&mut source, bytes.len(), false), Ok(block));
        assert!(source.error().is_none());
        let mut cut = FromReader::new(Slow(&bytes, 90000));
        assert!(SignedBeaconBlock::ssz_read_from(&mut cut, bytes.len(), false).is_err());
        assert_eq!(cut.error().unwrap().kind(), io::ErrorKind::ConnectionReset);
    }
}
