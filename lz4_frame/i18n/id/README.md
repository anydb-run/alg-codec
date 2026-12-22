# lz4_frame

Kodek kompresi-dekompresi frame LZ4 adaptif, dilengkapi verifikasi integritas IEEE CRC-32.

Muatan pendek dan data yang tidak dapat dikompresi tetap dikeluarkan dalam bentuk byte asli; header dan muatan frame terkompresi hanya ditulis apabila ukuran keseluruhan setelah kompresi LZ4 lebih kecil. Untuk muatan asli yang diawali dengan magic number frame, kodek secara otomatis menambahkan header frame tidak terkompresi untuk menghilangkan ambiguitas. Saat unpack, magic number, versi, bit cadangan, panjang asli, rasio kompresi, dan checksum CRC-32 diverifikasi; data yang tidak dibungkus langsung dikembalikan secara zero-copy.

## Contoh penggunaan

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Muatan panjang yang dapat dikompresi akan dibungkus menjadi frame LZ4 dengan CRC32.
  let raw = vec![7u8; 64 * 1024];
  let packed = Frame::pack_adaptive(&raw)?;
  println!(
    "compressible: raw={} B, packed={} B, framed={}",
    raw.len(),
    packed.len(),
    Frame::is_frame(&packed)
  );

  match Frame::unpack(&packed)? {
    FrameBody::Owned(decoded) => println!("unpacked owned len={}", decoded.len()),
    FrameBody::Borrowed(slice) => println!("unpacked borrowed len={}", slice.len()),
  }

  // Muatan pendek langsung dikembalikan sebagai byte asli tanpa penambahan header frame.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Muatan asli yang diawali dengan FRAME_MAGIC selalu dibungkus menjadi frame untuk mencegah ambiguitas unpack.
  let mut prefixed = FRAME_MAGIC.to_vec();
  prefixed.extend_from_slice(b"-raw-body");
  let prefixed_packed = Frame::pack_adaptive(&prefixed)?;
  let body = Frame::unpack(&prefixed_packed)?;
  println!(
    "magic-prefixed: raw={} B, packed={} B, match={}",
    prefixed.len(),
    prefixed_packed.len(),
    body.as_ref() == prefixed.as_slice()
  );

  // Pada jalur kritis, buffer output dan buffer sementara kompresi digunakan kembali.
  let mut out = Vec::new();
  let mut scratch = Vec::new();
  for byte in [1u8, 2, 3] {
    let batch = vec![byte; 4096];
    Frame::pack_adaptive_into(&batch, &mut out, &mut scratch)?;
    let unpacked = Frame::unpack(&out)?;
    println!(
      "reused batch={byte}: packed={} B, decoded={} B",
      out.len(),
      unpacked.as_ref().len()
    );
  }

  Ok(())
}
```

## Deskripsi antarmuka

- `Frame::pack_adaptive`: Pembungkusan adaptif; data pendek dan data yang tidak dapat dikompresi dikembalikan apa adanya, sedangkan data yang diawali magic number frame wajib dibungkus frame.
- `Frame::pack_adaptive_into`: Menulis ke buffer output yang disediakan pemanggil dan menggunakan kembali buffer sementara `scratch` untuk menghindari alokasi berulang serta pembersihan nol di bagian akhir.
- `Frame::unpack`: Memverifikasi dan melakukan unpack pada frame terkompresi; frame yang tidak dibungkus atau tidak terkompresi langsung mengembalikan slice input yang dipinjam, sedangkan frame LZ4 yang telah didekompresi mengembalikan vektor byte dengan kepemilikan penuh.
- `Frame::unpack_with_max`: Melakukan verifikasi unpack dengan batas dekompresi yang ditentukan pengguna.
- `Frame::is_frame`: Memeriksa apakah slice byte diawali dengan `FRAME_MAGIC`.
- `FrameBody`: Enum hasil unpack yang berisi `Borrowed` (slice yang dipinjam) dan `Owned` (memiliki kepemilikan).
- `FrameCodec`: Enum format pengodean header frame (`None` dan `Lz4`), menyediakan metode konversi `tag` dan `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Konstanta magic number format frame, nomor versi, panjang header tetap, panjang dekompresi maksimum bawaan, dan ambang batas kompresi.
- `Error` dan `Result`: Menangani kesalahan seperti header frame terpotong, pengodean tidak dikenal, versi tidak cocok, bit cadangan tidak nol, panjang melebihi batas, dan kegagalan verifikasi CRC-32.

## Dependensi

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
