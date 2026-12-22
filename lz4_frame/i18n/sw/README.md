# lz4_frame

Kifungwa cha kubanisha na kufungua vifurushi vya LZ4 kinachobinafsisha, pamoja na uthibitishaji wa ukamilifu wa IEEE CRC-32.

Mzigo mfupi na data isiyoweza kubanwa hutolewa katika umbo la baiti asili; kichwa cha kifurushi cha kubanwa na mzigo hakiandikwa isipokuwa ukubwa wa jumla baada ya kubanwa kwa LZ4 uwe mdogo zaidi. Kwa mzigo asili unaoanza kwa nambari ya kufungua vifurushi, kifungwa huingiza kichwa cha kifurushi kisichobanwa ili kuondoa utata. Wakati wa kufungua, huthibitisha nambari ya kufungua vifurushi, toleo, biti zilizohifadhiwa, urefu wa asili, uwiano wa upanuzi wa kubanwa na jumla ya uthibitishaji ya CRC-32; data isiyo na vifurushi hurejeshwa moja kwa moja kwa zero-copy.

## Mfano wa matumizi

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Mzigo mrefu unaoweza kubanwa hufungwa kuwa kifurushi cha LZ4 chenye CRC32.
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

  // Mzigo mfupi hurudishwa moja kwa moja kama baiti asili, bila kufungwa kichwa cha kifurushi.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Mzigo asili unaoanza kwa FRAME_MAGIC daima hufungwa kuwa kifurushi ili kuepuka utata wakati wa kufungua.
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

  // Katika njia za programu zinazotumika mara kwa mara, hurejeleza kiolezo cha pato na kiolezo cha muda cha kubanwa.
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

## Maelezo ya kiolesura

- `Frame::pack_adaptive`: Ufungaji unaobinafsisha; data mfupi na data isiyoweza kubanwa hurudishwa kama ilivyo, huku data iliyo na kiambishi cha nambari ya kufungua vifurushi ikilazimishwa kuongezewa kifurushi.
- `Frame::pack_adaptive_into`: Huandika kwenye kiolezo cha pato kilichotolewa na mshikiliaji na kutumia tena kiolezo cha muda cha `scratch`, hivyo kuepuka ugawaji upya na kufuta sehemu ya mwisho.
- `Frame::unpack`: Huthibitisha na kufungua vifurushi vilivyoibanwa; vifurushi visivyo na kifurushi au visivyobanwa huvikopa moja kwa moja kutoka kwenye kipande cha ingizo, huku vifurushi vya LZ4 vikirejeshwa kuwa vekta ya baiti yenye umiliki baada ya kufunguliwa.
- `Frame::unpack_with_max`: Hutekeleza uthibitishaji wa kufungua kwa kutumia kikomo cha kipekee cha kufungua.
- `Frame::is_frame`: Huhitimisha kama kipande cha baiti kinaanza kwa `FRAME_MAGIC`.
- `FrameBody`: Orodha ya matokeo ya kufungua, ikiwa na `Borrowed` inayokopa kipande na `Owned` yenye umiliki.
- `FrameCodec`: Orodha ya umbo la uandikaji wa vichwa vya vifurushi (`None` na `Lz4`), ikiwa na mbinu za `tag` na `from_tag` za kubadilisha.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Thabiti za nambari ya kufungua vifurushi, toleo, urefu wa kichwa cha kudumu, urefu wa juu wa kawaida wa kufungua na kizingiti cha kubanwa.
- `Error` na `Result`: Huhusisha makosa kama vile kukatwa kwa kichwa cha kifurushi, uandikaji usiojulikana, kutolingana kwa toleo, biti zilizohifadhiwa zisizo sifuri, urefu uliopita kikomo na kushindwa kwa uthibitishaji wa CRC-32.

## Utegemezi

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
