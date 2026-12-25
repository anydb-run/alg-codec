# chunk_aead

Zero-allocation chunked AEAD container, exact-capacity stream coalescer, packed multipart trailing index, and envelope DEK wrapper.

## Capabilities

- Hardware-accelerated `AES-256-GCM` and SIMD `ChaCha20-Poly1305` via `ring::aead` with in-place tag sealing/opening into caller-owned buffers.
- Fixed 24-byte `CHKAEAD1` chunk container header (`ChunkHeader`) with checked range-to-sealed offset mapping (`range_span`) and direct full-chunk slice decryption (`open_chunked_slice`).
- Bounded-memory `ChunkCoalescer` emitting non-final output blocks whose `len()` and `capacity()` both equal `out_coalesce_len` (default 256 KiB), absorbing upstream `pending_input` without redundant state machines.
- Packed multipart container header (`CHKMP001`) and CRC32C-protected trailing index (`CHKIDX01`) with parameterized `max_parts`.
- Redacted, auto-zeroized `Dek`, `EnvelopeHeader`, `KeyWrapper` trait, and `LocalKeyWrapper` supporting master-key rotation.
