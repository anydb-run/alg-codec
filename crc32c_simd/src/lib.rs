//! Hardware-accelerated Castagnoli CRC32C (`0x82F63B78`) with `#![no_std]` slicing-by-8 fallback.
//!
//! Automatically dispatches to `aarch64` CRC instructions or `x86_64` SSE4.2
//! with 3-way parallel stream folding, falling back cleanly to compile-time
//! slicing-by-8 lookup tables on unsupported targets.

#![no_std]
#![deny(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(unused_unsafe)]

#[cfg(feature = "std")]
extern crate std;

#[cfg(target_arch = "aarch64")]
mod aarch64;
mod scalar;
#[cfg(target_arch = "x86_64")]
mod x86_64;

pub use scalar::{crc32c_scalar, crc32c_slicing8};

/// Computes the Castagnoli CRC32C checksum of `data`.
#[inline]
pub fn crc32c(data: &[u8]) -> u32 {
  crc32c_append(0, data)
}

/// Extends an existing CRC32C digest `crc` with additional `data` bytes.
#[inline]
pub fn crc32c_append(crc: u32, data: &[u8]) -> u32 {
  let state = !crc;
  let next = update_state(state, data);
  !next
}

/// Zero-allocation incremental Castagnoli CRC32C hasher.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crc32cHasher {
  state: u32,
}

impl Default for Crc32cHasher {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}

impl Crc32cHasher {
  /// Creates a new hasher initialized to the standard CRC32C seed.
  #[inline]
  pub const fn new() -> Self {
    Self { state: u32::MAX }
  }

  /// Creates a hasher resuming from a previously finalized digest.
  #[inline]
  pub const fn from_crc(crc: u32) -> Self {
    Self { state: !crc }
  }

  /// Feeds `data` into the running CRC32C state.
  #[inline]
  pub fn update(&mut self, data: &[u8]) {
    self.state = update_state(self.state, data);
  }

  /// Returns the finalized 32-bit CRC32C digest without consuming the hasher.
  #[inline]
  pub const fn finalize(&self) -> u32 {
    !self.state
  }

  /// Resets the hasher back to its initial state.
  #[inline]
  pub const fn reset(&mut self) {
    self.state = u32::MAX;
  }
}

#[inline]
fn update_state(state: u32, data: &[u8]) -> u32 {
  if data.is_empty() {
    return state;
  }

  #[cfg(target_arch = "aarch64")]
  {
    if aarch64::has_hw_crc() {
      // SAFETY: `has_hw_crc()` confirmed the CPU supports the ARMv8 CRC extension.
      return unsafe { aarch64::crc32c_hw(state, data) };
    }
  }

  #[cfg(target_arch = "x86_64")]
  {
    if x86_64::has_hw_crc() {
      // SAFETY: `has_hw_crc()` confirmed the CPU supports SSE4.2.
      return unsafe { x86_64::crc32c_hw(state, data) };
    }
  }

  scalar::slicing8_update(state, data)
}
