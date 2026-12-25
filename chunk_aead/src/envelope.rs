//! Envelope data encryption key (DEK) primitives and key-wrapping abstractions.

use core::ops::Deref;

use zeroize::Zeroizing;

use crate::{
  aead::{AeadAlg, AeadKey, CHUNK_OVERHEAD, fill_random},
  error::Error,
};

/// Magic prefix for serialized [`EnvelopeHeader`] payloads.
const ENV_MAGIC: &[u8; 4] = b"CENV";

/// Minimum serialized length of [`EnvelopeHeader`] (`magic(4) || alg(1) || ver(4) || len(2)`).
const ENV_HDR_PREFIX_LEN: usize = 11;

/// Stack threshold for zero-allocation wrap AAD construction.
const STACK_WRAP_AAD_LIMIT: usize = 251;

/// Redacted, auto-zeroized 256-bit data encryption key (DEK).
#[derive(Clone, PartialEq, Eq)]
pub struct Dek(Zeroizing<[u8; 32]>);

impl core::fmt::Debug for Dek {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.write_str("Dek([REDACTED])")
  }
}

impl Deref for Dek {
  type Target = [u8; 32];

  #[inline]
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

impl AsRef<[u8; 32]> for Dek {
  #[inline]
  fn as_ref(&self) -> &[u8; 32] {
    &self.0
  }
}

impl AsRef<[u8]> for Dek {
  #[inline]
  fn as_ref(&self) -> &[u8] {
    &self.0[..]
  }
}

impl Dek {
  /// Generates a fresh random 256-bit DEK from the OS CSPRNG.
  pub fn generate() -> Result<Self, Error> {
    let mut raw = Zeroizing::new([0u8; 32]);
    fill_random(&mut *raw)?;
    Ok(Self(raw))
  }

  /// Wraps existing raw key bytes in a zeroized [`Dek`].
  #[must_use]
  pub fn from_bytes(bytes: [u8; 32]) -> Self {
    Self(Zeroizing::new(bytes))
  }

  /// Borrows the raw 256-bit key bytes.
  #[must_use]
  pub fn as_bytes(&self) -> &[u8; 32] {
    &self.0
  }
}

/// Persisted envelope metadata binding a wrapped DEK to its wrapping algorithm and key version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnvelopeHeader {
  /// Wrapping cipher or KMS scheme identifier tag.
  pub alg_tag: u8,
  /// Wrapping master key or KMS key version.
  pub key_ver: u32,
  /// Ciphertext of the wrapped 32-byte DEK.
  pub wrapped_dek: Vec<u8>,
}

impl EnvelopeHeader {
  /// Serializes this envelope header (`magic(4) || alg_tag(1) || key_ver(4) || len(2) || wrapped`).
  pub fn encode(&self) -> Result<Vec<u8>, Error> {
    let wlen = u16::try_from(self.wrapped_dek.len()).map_err(|_| Error::InvalidEnvelope)?;
    let mut out = Vec::with_capacity(ENV_HDR_PREFIX_LEN + usize::from(wlen));
    out.extend_from_slice(ENV_MAGIC);
    out.push(self.alg_tag);
    out.extend_from_slice(&self.key_ver.to_be_bytes());
    out.extend_from_slice(&wlen.to_be_bytes());
    out.extend_from_slice(&self.wrapped_dek);
    Ok(out)
  }

  /// Decodes and validates a serialized [`EnvelopeHeader`], rejecting trailing garbage.
  pub fn decode(raw: &[u8]) -> Result<Self, Error> {
    if raw.len() < ENV_HDR_PREFIX_LEN || raw.get(..4) != Some(ENV_MAGIC.as_slice()) {
      return Err(Error::InvalidEnvelope);
    }
    let alg_tag = raw[4];
    let key_ver = u32::from_be_bytes([raw[5], raw[6], raw[7], raw[8]]);
    let wlen = usize::from(u16::from_be_bytes([raw[9], raw[10]]));
    let expect_len = ENV_HDR_PREFIX_LEN
      .checked_add(wlen)
      .ok_or(Error::InvalidEnvelope)?;
    if raw.len() != expect_len {
      return Err(Error::InvalidEnvelope);
    }
    Ok(Self {
      alg_tag,
      key_ver,
      wrapped_dek: raw[ENV_HDR_PREFIX_LEN..].to_vec(),
    })
  }
}

/// Abstract key-wrapping contract for local master keys (SSE-S3) or external KMS providers.
pub trait KeyWrapper {
  /// Provider-specific error type.
  type Error;

  /// Wraps a 256-bit DEK under `aad` context binding and returns its envelope metadata.
  fn wrap_dek(&self, aad: &[u8], dek: &[u8; 32]) -> Result<EnvelopeHeader, Self::Error>;

  /// Unwraps a persisted [`EnvelopeHeader`] under the same `aad` context into a [`Dek`].
  fn unwrap_dek(&self, aad: &[u8], env: &EnvelopeHeader) -> Result<Dek, Self::Error>;
}

/// Versioned local master-key wrapper using standard AEAD (`AES-256-GCM` or `ChaCha20-Poly1305`).
#[derive(Debug, Clone)]
pub struct LocalKeyWrapper {
  alg: AeadAlg,
  active_ver: u32,
  keys: Vec<(u32, AeadKey)>,
}

impl LocalKeyWrapper {
  /// Creates a local master-key wrapper initialized with `active_ver` and its 256-bit key.
  pub fn new(alg: AeadAlg, active_ver: u32, active_key: [u8; 32]) -> Result<Self, Error> {
    let expanded = AeadKey::new(alg, &active_key)?;
    Ok(Self {
      alg,
      active_ver,
      keys: vec![(active_ver, expanded)],
    })
  }

  /// Registers an additional historical master-key version for unwrap-only rotation compatibility.
  pub fn add_legacy_key(&mut self, key_ver: u32, key: [u8; 32]) -> Result<(), Error> {
    if self.keys.iter().any(|(v, _)| *v == key_ver) {
      return Err(Error::DuplicateKeyVersion(key_ver));
    }
    self.keys.push((key_ver, AeadKey::new(self.alg, &key)?));
    Ok(())
  }

  /// Adds and promotes a new master-key version as the active wrapping key.
  pub fn set_active_key(&mut self, key_ver: u32, key: [u8; 32]) -> Result<(), Error> {
    self.add_legacy_key(key_ver, key)?;
    self.active_ver = key_ver;
    Ok(())
  }

  /// Returns the currently active wrapping key version.
  #[must_use]
  pub const fn active_ver(&self) -> u32 {
    self.active_ver
  }

  /// Returns the AEAD algorithm used for DEK wrapping.
  #[must_use]
  pub const fn alg(&self) -> AeadAlg {
    self.alg
  }

  fn key_for_version(&self, key_ver: u32) -> Result<&AeadKey, Error> {
    self
      .keys
      .iter()
      .find(|(v, _)| *v == key_ver)
      .map(|(_, k)| k)
      .ok_or(Error::UnknownKeyVersion(key_ver))
  }
}

impl KeyWrapper for LocalKeyWrapper {
  type Error = Error;

  fn wrap_dek(&self, aad: &[u8], dek: &[u8; 32]) -> Result<EnvelopeHeader, Error> {
    let key = self.key_for_version(self.active_ver)?;
    let alg_tag = self.alg.tag();
    let key_ver = self.active_ver;
    let mut wrapped_dek = Vec::with_capacity(32 + CHUNK_OVERHEAD);
    with_wrap_aad(aad, alg_tag, key_ver, |full_aad| {
      key.seal_raw_into(full_aad, dek, &mut wrapped_dek)
    })?;
    Ok(EnvelopeHeader {
      alg_tag,
      key_ver,
      wrapped_dek,
    })
  }

  fn unwrap_dek(&self, aad: &[u8], env: &EnvelopeHeader) -> Result<Dek, Error> {
    if env.alg_tag != self.alg.tag() {
      return Err(Error::InvalidEnvelope);
    }
    let key = self.key_for_version(env.key_ver)?;
    let mut plain = Zeroizing::new([0u8; 32]);
    with_wrap_aad(aad, env.alg_tag, env.key_ver, |full_aad| {
      key.open_raw_exact(full_aad, &env.wrapped_dek, &mut *plain)
    })?;
    Ok(Dek(plain))
  }
}

#[inline]
fn with_wrap_aad<R>(aad: &[u8], alg_tag: u8, key_ver: u32, f: impl FnOnce(&[u8]) -> R) -> R {
  let ver_bytes = key_ver.to_be_bytes();
  if aad.len() <= STACK_WRAP_AAD_LIMIT {
    let total = aad.len() + 5;
    let mut stack = [0u8; STACK_WRAP_AAD_LIMIT + 5];
    stack[..aad.len()].copy_from_slice(aad);
    stack[aad.len()] = alg_tag;
    stack[aad.len() + 1..total].copy_from_slice(&ver_bytes);
    return f(&stack[..total]);
  }
  let mut heap = Vec::with_capacity(aad.len() + 5);
  heap.extend_from_slice(aad);
  heap.push(alg_tag);
  heap.extend_from_slice(&ver_bytes);
  f(&heap)
}
