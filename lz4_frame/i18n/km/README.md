# lz4_frame

ឧបករណ៍កូដ/ដេកូដក្រប LZ4 បង្ហាប់ប្រកបដោយភាពសម្របខ្លួន ព្រមទាំងការផ្ទៀងផ្ទាត់ភាពពេញលេញ IEEE CRC-32។

បន្ទុកខ្លី និងទិន្នន័យដែលមិនអាចបង្ហាប់បាន ត្រូវបានបញ្ចេញជារូបរាងបៃតដើម; មានតែនៅពេលទំហំសរុបក្រោយបង្ហាប់ LZ4 តូចជាង ទើបផ្នែកក្បាល និងបន្ទុករបស់ក្របបង្ហាប់ត្រូវបានសរសេរ។ សម្រាប់បន្ទុកដើមដែលចាប់ផ្តើមដោយស្លាកក្រប ឧបករណ៍កូដ/ដ

## ឧទាហរណ៍ប្រើប្រាស់

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // បន្ទុកដែលអាចបង្ហាប់បានវែងនឹងត្រូវបានបង្កប់ជាក្រប LZ4 ដែលមាន CRC32។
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

  // បន្ទុកខ្លីត្រូវបានប្រគល់ត្រឡប់វិញដោយផ្ទាល់ជាអូក្តេតដើម ដោយមិនបន្ថែមស្លាកក្របឡើយ។
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // បន្ទុកដើមដែលចាប់ផ្តើមដោយ FRAME_MAGIC តែងតែត្រូវបានបង្កប់ជាក្រប ដើម្បីទប់ស្កាត់ភាពមិនច្បាស់លាស់ពេលដោះស្រាយក្រប។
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

  // ប្រើប្រាស់ជាថ្មីនូវប៊ុហ្វើរផ្ទុកទិន្នន័យចេញ និងប៊ុហ្វើរស្តុកបណ្តោះអាសន្នសម្រាប់បង្ហាប់នៅក្នុងផ្លូវដែលត្រូវបានចូលប្រើញឹកញាប់។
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

## ការពិពណ៌នាអំពីចំណុចប្រទាក់

- `Frame::pack_adaptive`៖ ការបង្កប់បែបសម្របខ្លួន ដោយប្រគល់ទិន្នន័យខ្លី និងទិន្នន័យដែលមិនអាចបង្ហាប់បានត្រឡប់វិញដោយផ្ទាល់ ហើយបង្ខំឱ្យបន្ថែមក្របចំពោះទិន្នន័យដែលមានបុរេផ្នែក FRAME_MAGIC។
- `Frame::pack_adaptive_into`៖ សរសេរទិន្នន័យទៅក្នុងប៊ុហ្វើរផ្ទុកទិន្នន័យចេញដែលភាគីហៅបានផ្តល់ឱ្យ ហើយប្រើប្រាស់ជាថ្មីនូវប៊ុហ្វើរស្តុកបណ្តោះអាសន្ន `scratch` ដើម្បីជៀសវាងការកំណត់ទំហំឡើងវិញ និងការលុបសូន្យនៅចុងបញ្ចប់។
- `Frame::unpack`៖ ផ្ទៀងផ្ទាត់ និងដោះស្រាយក្របដែលបានបង្ហាប់ ដោយប្រើផ្ទាល់នូវស្លាយស៍បញ្ចូលសម្រាប់ក្របដែលមិនបានបន្ថែម ឬមិនបានបង្ហាប់ ហើយប្រគល់វ៉ិចទ័រអូក្តេតដែលមានសិទ្ធិកម្មវិធីត្រឡប់វិញក្រោយដោះស្រាយ LZ4។
- `Frame::unpack_with_max`៖ ប្រើដែនកំណត់អតិបរមាសម្រាប់ដោះស្រាយដែលកំណត់ដោយអ្នកប្រើ ដើម្បីអនុវត្តការផ្ទៀងផ្ទាត់ដោះស្រាយក្រប។
- `Frame::is_frame`៖ កំណត់ថាតើស្លាយស៍អូក្តេតចាប់ផ្តើមដោយ `FRAME_MAGIC` ឬអត់។
- `FrameBody`៖ អង្គចម្រុះលទ្ធផលដ
- `FrameCodec`៖ អង្គរាប់ប្រភេទរូបភាពកូដកម្មក្បាលស៊ុម (`None` និង `Lz4`) ដែលមានវិធីសាស្ត្របម្លែត `tag` និង `from_tag`។
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`៖ ថេរសម្គាល់រូបភាពស៊ុម, លេខកំណែ, ប្រវែងក្បាលថេរ, ប្រវែងអតិបរមាដោះសម្រួលជាធម្មតា និងកម្រិតកំណត់បង្ហាប់។
- `Error` និង `Result`៖ គ្របដណ្តប់លើកំហុសដូចជា ក្បាលស៊ុមត្រូវបានកាត់ក្រាស់, ការកូដកម្មមិនស្គាល់, កំណែមិនត្រូវគ្នា, ប៊ីតរក្សាទុកមិនសូន្យ, ប្រវែងលើសកម្រិត

## ភាពអាស្រ័យ

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
