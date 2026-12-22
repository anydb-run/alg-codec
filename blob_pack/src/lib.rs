//! Sans-IO immutable small-file pack volume format using `ptr_mph` and `eliasfano`.
//!
//! Aggregates small and medium blobs into aligned append-only volumes with a
//! compact footer index and strict dual CRC32C verification so object storage
//! avoids per-file POSIX inode exhaustion while supporting single-IO range reads.

#![no_std]

extern crate alloc;

mod builder;
mod compact;
mod crc32c;
mod error;
mod format;
mod view;

pub use builder::PackBuilder;
pub use compact::{CompactionPicker, CompactionPolicy, PackStat};
#[doc(hidden)]
pub use crc32c::{crc32c_fast, crc32c_scalar};
pub use error::Error;
pub use format::{
  MAGIC, MAX_ALIGN_SHIFT, MIN_ALIGN_SHIFT, NEEDLE_HDR_LEN, NeedleSpan, PackTrailer, TRAILER_LEN,
  VERSION,
};
pub use view::{PackIndexRef, PackIter, PackView, decode_needle_record};
