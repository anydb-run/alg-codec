# chunk_aead

Zero-allocation chunked AEAD container, exact-capacity stream coalescer, packed multipart trailing index, and HKDF DEK envelope wrapper.

## Capabilities

- Hardware-accelerated AES-256-GCM and SIMD ChaCha20-Poly1305 via ring::aead with in-place tag sealing/opening into caller-owned buffers.
- Fixed 36-byte CHKAEAD1 container header (ChunkHeader) carrying a per-container 96-bit random nonce_prefix XORed deterministically with big-endian chunk_idx (1 CSPRNG call per container, 16-byte tag overhead per chunk).
- Full 36-byte header, chunk_idx, and is_final boundary authenticated in every chunk AAD; zero-byte payloads emit and verify an authenticated final tag (52 bytes total).
- Bounded chunk and coalescing window sizes (MAX_CHUNK_PLAIN_LEN = 16 MiB, MAX_OUT_COALESCE_LEN = 16 MiB) with checked range mapping (range_span, slice_req) and rollback/zeroization on decryption error.
- Exact-capacity ChunkCoalescer enforcing declared expected_plain_len and emitting non-final blocks with len() == capacity() == out_coalesce_len.
- Packed multipart container header (CHKMP001) and CRC32C-protected trailing index (CHKIDX01) enforcing parameterized max_parts, strictly increasing part_num, and non-overlapping physical byte spans.
- Redacted, auto-zeroized Dek, validated EnvelopeHeader, KeyWrapper trait, and LocalKeyWrapper using HKDF-SHA256 one-time KEK derivation (80-byte salt || ct || tag) with key rotation, promotion, and retirement.
