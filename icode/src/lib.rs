#![cfg_attr(docsrs, feature(doc_cfg))]
#![doc = "Columnar binary serializer: endian-stable, extensible structs."]

mod buffer;
mod builtin;
mod coder;
mod error;
mod fast;
mod num;
mod pack;
mod simd;
pub mod varint;

pub use buffer::Buffer;
pub use coder::{Decode, DecodeOwned, Encode};
pub use error::{Error, Result};
#[cfg(feature = "derive")]
#[cfg_attr(docsrs, doc(cfg(feature = "derive")))]
pub use icode_derive::{Decode, Encode};

/// Encodes `v` into a new `Vec<u8>`.
pub fn encode<T: Encode + ?Sized>(v: &T) -> Vec<u8> {
  let mut enc = T::Enc::default();
  let mut out = coder::Out::default();
  buffer::run_encode(&mut enc, v, &mut out);
  out.buf
}

/// Default maximum flattened element count or string byte count per length column.
pub const DEFAULT_LIMIT: usize = 1 << 24;

/// Decodes a `T`, borrowing strings from `raw` when `T` holds `&str`.
pub fn decode<'a, T: Decode<'a>>(raw: &'a [u8]) -> Result<T> {
  decode_with_limit(raw, DEFAULT_LIMIT)
}

/// Overrides the per-column limit independently of the compression ratio.
/// This is not a budget for the total memory occupied by the returned value.
pub fn decode_with_limit<'a, T: Decode<'a>>(raw: &'a [u8], max_len: usize) -> Result<T> {
  buffer::run_decode(&mut T::Dec::default(), raw, max_len)
}

/// Items used by derive macro expansions. Not public API.
#[doc(hidden)]
pub mod __private {
  pub use crate::{
    Result,
    builtin::{VarDec, VarEnc, never},
    coder::{Decode, Decoder, Encode, Encoder, In, Out},
    fast::{ColView, FastVec},
    pack::float::FloatDec,
  };
}

/// Internal parity verification hook for Q01 tests. Not public API.
#[cfg(feature = "verify")]
#[doc(hidden)]
pub fn __verify_simd_parity(data: &[u8]) -> std::result::Result<(), &'static str> {
  simd::verify_kernel_parity(data)
}
