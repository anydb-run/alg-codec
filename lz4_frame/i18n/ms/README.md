# lz4_frame

Pengekod dan penyahkod bingkai mampatan LZ4 adaptif, disertakan dengan pengesahan integriti IEEE CRC-32.

Beban pendek dan data yang tidak boleh dimampatkan dikeluarkan dalam bentuk bait asal; kepala bingkai dan muatan termampat hanya ditulis jika saiz keseluruhan selepas mampatan LZ4 lebih kecil. Bagi muatan asal yang bermula dengan nombor ajaib bingkai, pengekod dan penyahkod akan menambah kepala bingkai tidak termampat secara automatik untuk menghapuskan kekaburan. Semasa penyahbungkusan, nombor ajaib, versi, bit simpanan, panjang asal, nisbah pengembangan mampatan dan jumlah semak CRC-32 disahkan; data yang tidak dibungkus pula dipulangkan terus menggunakan pinjaman sifar salinan.

## Contoh penggunaan

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Muatan panjang yang boleh dimampatkan akan dibungkus sebagai bingkai LZ4 dengan CRC32.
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

  // Muatan pendek dipulangkan terus sebagai bait asal tanpa kepala bingkai tambahan.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Muatan asal yang bermula dengan FRAME_MAGIC sentiasa dibungkus sebagai bingkai untuk mengelakkan kekaburan semasa penyahbungkusan.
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

  // Dalam laluan kritikal, penimbal output dan penimbal sementara mampatan diguna semula.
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

## Penerangan antara muka

- `Frame::pack_adaptive`: Pembungkusan adaptif; data pendek dan data yang tidak boleh dimampatkan dipulangkan seperti asal, manakala data yang mempunyai awalan nombor ajaib bingkai dipaksa ditambah kepala bingkai.
- `Frame::pack_adaptive_into`: Menulis ke dalam penimbal output yang disediakan oleh pemanggil dan menggunakan semula penimbal sementara `scratch` untuk mengelakkan peruntukan berulang serta pengosongan bahagian hujung.
- `Frame::unpack`: Mengesahkan dan menyahbungkus bingkai termampat; bingkai tanpa kepala atau tidak termampat menggunakan hirisan input secara pinjaman, manakala bingkai LZ4 yang telah dinyahmampat memulangkan vektor bait yang memiliki data.
- `Frame::unpack_with_max`: Melaksanakan pengesahan penyahbungkusan dengan had nyahmampatan tersuai.
- `Frame::is_frame`: Menentukan sama ada hirisan bait bermula dengan `FRAME_MAGIC`.
- `FrameBody`: Enum hasil penyahbungkusan, merangkumi `Borrowed` (hirisan pinjaman) dan `Owned` (pemilikan penuh).
- `FrameCodec`: Enum format pengekodan kepala bingkai (`None` dan `Lz4`), menyediakan kaedah penukaran `tag` dan `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Pemalar untuk nombor ajaib format bingkai, nombor versi, panjang kepala tetap, panjang nyahmampatan maksimum lalai dan ambang mampatan.
- `Error` dan `Result`: Merangkumi ralat seperti kepala bingkai terpotong, pengekodan tidak diketahui, versi tidak sepadan, bit simpanan bukan sifar, panjang melebihi had dan kegagalan pengesahan CRC-32.

## Kebergantungan

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
