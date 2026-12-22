#![cfg_attr(docsrs, feature(doc_cfg))]

//! Adaptive LZ4 compression frame with CRC32 integrity.
//!
//! [`Frame`] packs payloads adaptively: short or incompressible bodies stay
//! raw, while larger bodies are LZ4-compressed when that shrinks them. The
//! header records the original length and IEEE CRC-32 so [`Frame::unpack`]
//! detects corruption and truncation. [`FrameBody`] borrows raw payloads and
//! owns decompressed ones.

mod error;
mod frame;

pub use error::{Error, Result};
pub use frame::{
  COMPRESS_MIN, FRAME_HEADER_LEN, FRAME_MAGIC, FRAME_RAW_MAX, FRAME_VERSION, Frame, FrameBody,
  FrameCodec,
};
