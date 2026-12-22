# lz4_frame

Deàlgaiche is còdaiche fhrèam teannachaidh LZ4 inbheach, le dearbhadh slànachd IEEE CRC-32.

Thèid luchdan goirid agus dàta nach gabh teannachadh a chur a-mach ann an cruth bhìocadan tùsail; cha sgrìobh e ceann-fhrèam no luchd teannachaidh ach ma tha meud iomlan an toraidh LZ4 nas lugha. Ma thòisicheas an luchd tùsail le magic number fhrèam, cuiridh an deàlgaiche is còdaiche ceann-fhrèam gun teannachadh ris gu fèin-obrachail gus dà-chiallachd a chur às. Aig àm deasgaidh, dearbhaichidh e an magic number, an tionndadh, na bitan glèidhte, an fhad tùsail, an co-mheas leudachaidh is teannachaidh, agus suim-sgrùdaidh CRC-32; thèid dàta nach eil air a phasgadh a thilleadh dìreach le coipeadh niallach.

## Eisimpleir cleachdaidh

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Thèid luchdan nas fhaide a ghabhas teannachadh a phasgadh mar fhrèaman LZ4 le CRC32.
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

  // Thèid luchdan goirid a thilleadh dìreach mar bhìocadan tùsail, gun cheann-fhrèam a bharrachd.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Thèid luchdan tùsail a thòisicheas le FRAME_MAGIC a phasgadh mar fhrèam an-còmhnaidh, gus dà-chiallachd aig deasgadh a sheachnadh.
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

  // Ann an slighean teth, ath-chleachdibh am bufer toraidh agus am bufer sealach teannachaidh.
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

## Mìneachadh air an eadar-aghaidh

- `Frame::pack_adaptive`: Pasgadh inbheach; thèid dàta goirid agus dàta nach gabh teannachadh a thilleadh mar a tha iad, agus thèid ceann-fhrèam a chur gu h-èigneachail ri dàta aig a bheil ro-ràdh magic number fhrèam.
- `Frame::pack_adaptive_into`: Sgrìobhaidh e don bhufer toraidh a thug an neach-chur-gairm seachad agus ath-chleachdaidh am bufer sealach `scratch`, gus sgaoileadh dùbailte agus soilleireachadh aig an deireadh a sheachnadh.
- `Frame::unpack`: Dearbhaichidh agus deasgaichidh e frèaman teannachaidh; ma tha frèam air a dhìth no mura h-eil e teannachichte, thèid an t-sleamhnachadh a-steach a thilleadh tro iasad; às dèidh LZ4 a leudachadh, thè
- `Frame::unpack_with_max`: Dèan dearbhadh dì-phacaidh le crìoch sgriosachaidh gnàthaichte.
- `Frame::is_frame`: Dearbhaich a bheil gearradh bhìtean a’ tòiseachadh le `FRAME_MAGIC`.
- `FrameBody`: Enum toradh dì-phacaidh, a’ gabhail a-steach `Borrowed` (gearradh air iasad) agus `Owned` (le seilbh).
- `FrameCodec`: Enum de chruth còdachaidh a’ chinn-fhrèam (`None` agus `Lz4`), a’ toirt seachad dòighean tionndaidh `tag` agus `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Cunbhalan airson àireamh magic cruth frèam, àireamh dreach, fad ceann-frèam stèidhichte, an fhad dì-phacaidh as motha àbhaisteach agus stairsneach teannachaidh.
- `Error` agus `Result`: A’ còmhdach mhearachdan mar cheann-frèam air a ghearradh, còdachadh neo-aithnichte, dreachan nach eil a’ freagairt, bitsean glèidhte nach eil neoni, fad a’ dol thairis air a’ chrìoch, agus fàilligeadh dearbhaidh CRC-32.

## Eisimeileachdan

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
