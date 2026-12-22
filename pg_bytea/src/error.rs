use core::{error, fmt};

/// The input does not represent a whole sequence of bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
  OddLength,
  Digit,
  Escape,
}

impl fmt::Display for Error {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(match self {
      Self::OddLength => "odd hexadecimal length",
      Self::Digit => "invalid hexadecimal digit",
      Self::Escape => "invalid bytea escape",
    })
  }
}

impl error::Error for Error {}
