# tier_codec

Pustaka codec kompresi berlapis untuk mesin penyimpanan single-core lock-free, dengan fitur bawaan bypass magic number media, penyaringan cepat entropi FearlessSIMD, perlindungan decompression bomb, dan pelepasan time-slice secara kooperatif.

## Fitur Inti

- Utilisasi ulang status dalam kernel: LocalTierCodec secara eksplisit ditandai tidak dapat dikirim lintas thread, serta secara permanen menggunakan ulang tabel hash kompresi lz4_flex dan codec mzstd murni Rust.
- Magic number dan penyaringan cepat entropi tinggi: secara otomatis mengenali magic number format terkompresi seperti JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD lalu langsung bypass; untuk input berukuran besar, dilakukan pengambilan sampel distribusi statistik menggunakan FearlessSIMD, serta mendukung penularan inherited_high_entropy untuk menghindari pendeteksian berulang.
- Batas manfaat dan pengaman: jika rasio kompresi kurang dari sekitar 3,125% atau input terlalu kecil, secara otomatis kembali ke mode Raw; batas dekompresi dan jendela dekode diverifikasi secara ketat untuk mencegah decompression bomb.
- Penjadwalan batch kooperatif: menyediakan antarmuka batch asinkron Sans-I/O yang secara otomatis memicu pelepasan coroutine sesuai alokasi waktu.
- Daftar mekanisme lama yang akan dihentikan: lz4_frame yang lama masih digunakan secara terpisah oleh worker/deploy, kv/format, sql/exec, dan sql/trigger; setelah masing-masing dijadwalkan bermigrasi ke tier_codec, mekanisme tersebut akan dihentikan secara seragam.

## Contoh Penggunaan

```rust
use tier_codec::{LocalTierCodec, TierProfile};

fn main() {
  let mut codec = LocalTierCodec::new().unwrap();
  let input = b"example-structured-object-payload-for-tier-codec-".repeat(16);
  let enc = codec.encode(&input, TierProfile::Hot, false).unwrap();
  let dec = codec.decode(enc.codec, &enc.payload, enc.raw_len).unwrap();
  assert_eq!(dec, input);
}
```
