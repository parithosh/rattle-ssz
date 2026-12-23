//! What Rust expects of an error type, for `Error`. The packaged crate alone has this module.

use crate::Error;

impl Copy for Error {}

impl Clone for Error {
    fn clone(&self) -> Error { *self }
}

impl Eq for Error {}

impl std::error::Error for Error {}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Error::Schema => "the schema is not a valid SSZ type",
            Error::Type => "the value does not match its schema",
            Error::Length => "a length is wrong: too few or too many bytes, items or bits",
            Error::Offset => "an offset is out of order, out of bounds or skips bytes",
            Error::Boolean => "a boolean is neither 0 nor 1",
            Error::Overflow => "the value takes 4 GiB or more",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_are_errors() {
        let e: Box<dyn std::error::Error + Send + Sync> = Box::new(Error::Offset.clone());
        assert!(e.to_string().contains("offset"));
    }
}
