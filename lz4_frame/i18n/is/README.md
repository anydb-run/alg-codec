# lz4_frame

Aðlögun LZ4-þjöppunarramma kóðari og afkóðari, með IEEE CRC-32 heildargagnasannprófun.

Stuttar byrðar og óþjöppanleg gögn eru skiluð í upprunalegum bitaformi; þjöppunarrammaviðurkenni og byrða eru skrifuð aðeins ef heildarstærðin minnkar eftir LZ4-þjöppun. Ef upprunaleg byrða hefst á rammadulltölunni bætir kóðarinn og afkóðarinn sjálfkrafa við óþjöppuðu rammaviðurkenni til að fjarlægja tvíræðni. Við afkóðun eru sannreyndar dulltala, útgáfa, varðveittir bitar, upprunaleg lengd, þjöppunar- og útvíkkunarlutfall og CRC-32-samsömuninn; gögn sem ekki eru umbundin eru skilin beint með zero-copy.

## Notkunardæmi

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Lengri þjappanlegum hleðslum er pakkað í LZ4-ramma með CRC32.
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

  // Stuttum hleðslum er skilað beint sem hráum bætum, án viðbótarrammahauss.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Hráum hleðslum sem byrja á FRAME_MAGIC er alltaf pakkað í ramma til að koma í veg fyrir tvímæli við afpökkun.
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

  // Endurnýta úttaksbiðminni og tímabundið þjöppunarbiðminni á heitum slóðum.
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

## Viðmótslýsing

- `Frame::pack_adaptive`: Aðlögunarhæf pökkun; stuttum gögnum og óþjappanlegum gögnum er skilað óbreyttum, gögnum með frammága (frame magic) forskeyti er þvingað í ramma.
- `Frame::pack_adaptive_into`: Skrifar í úttaksbiðminni sem kallandinn leggur til og endurnýtir `scratch` tímabundna biðminnið, forðast endurteknar úthlutanir og núllstillingu á enda.
- `Frame::unpack`: Staðfestir og afpakkrar þjappaða ramma; órammaðir eða óþjappaðir rammar fá lánaðan inntaksbút, en LZ4-rammar skila eignuðum bætum eftir afþjöppun.
- `Frame::unpack_with_max`: Framkvæmir afpökkunarstaðfestingu með sérsniðnum hámarksafþjöppunarmörkum.
- `Frame::is_frame`: Ákvarðar hvort bætabútur byrjar á `FRAME_MAGIC`.
- `FrameBody`: Táknun afpökkunarniðurstöðu, inniheldur lánaðan bút `Borrowed` og eignuð `Owned`.
- `FrameCodec`: Táknun rammahauskóðunar ( `None` og `Lz4` ), býður upp á umbreytingaraðferðirnar `tag` og `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Fastar fyrir rammaformats galdra, útgáfunúmer, fasta hauslengd, sjálfgefna hámarksafþjöppunarlengd og þjöppunarmörk.
- `Error` og `Result`: Ná yfir villur eins og styttan rammahaus, óþekkta kóðun, útgáfuósamræmi, ónúll stilltar varðveittar bita, lengd yfir mörkum og misheppnaða CRC-32-staðfestingu.

## Háðar einingar

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
