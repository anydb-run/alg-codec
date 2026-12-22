# lz4_frame

Mukautuva LZ4-pakkausrungon kooderi ja dekooderi IEEE CRC-32-integriteetintarkistuksella.

Lyhyet kuormat ja pakkaamaton data lähetetään alkuperäisinä bityseinä; pakatun rungon otsikko ja kuorma kirjoitetaan vain, jos LZ4-pakkaus pienentää datan kokonaiskoon. Jos alkuperäinen kuorma alkaa rungon tunnisteella, kooderi lisää automaattisesti pakkaamattoman rungon otsikon kahdennusvaaran poistamiseksi. Purkamisen yhteydessä tarkistetaan tunniste, versio, varatut bitit, alkuperäinen pituus, pakkaussuhde sekä CRC-32-tarkistussumma; pakkaamaton data palautetaan suoraan nollakopiointia hyödyntäen.

## Käyttöesimerkki

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Pidempi pakattava kuorma pakataan CRC32-suojattuun LZ4-runkoon.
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

  // Lyhyt kuorma palautetaan suoraan alkuperäisinä bityseinä ilman ylimääräistä rungon otsikkoa.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Alkuperäinen kuorma, joka alkaa tunnisteella FRAME_MAGIC, pakataan aina runkoksi purkamisen kahdennusvaaran välttämiseksi.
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

  // Ulostulopuskuria ja pakkaustilapäistä puskuria käytetään uudelleen kuumilla koodipoluilla.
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

## Rajapinnan kuvaus

- `Frame::pack_adaptive`: Mukautuva pakkaus: lyhyt data ja pakkaamaton data palautetaan ennallaan, ja rungon tunnisteella alkava data pakataan pakollisesti runkoksi.
- `Frame::pack_adaptive_into`: Kirjoittaa dataa soittajan tarjoamaan ulostulopuskuriin ja käyttää uudelleen `scratch`-tilapäistä puskuria välttääkseen ylimääräisiä allokointeja ja loppuosan nollaamista.
- `Frame::unpack`: Tarkistaa ja purkaa pakatun rungon; runkoa tai pakkaamatonta dataa ei pakata, vaan syötesiivu lainataan suoraan; LZ4-rungon purkamisen jälkeen omistusoikeuden omaava bittivektori palautetaan.
- `Frame::unpack_with_max`: Suorittaa purkamisen tarkistuksen määritellyllä purkamisen enimmäisrajalla.
- `Frame::is_frame`: Tarkistaa, alkaako bittisiivu tunnisteesta `FRAME_MAGIC`.
- `FrameBody`: Purkamistuloksen enum, johon kuuluvat lainattu siivu `Borrowed` ja omistusoikeuden omaava data `Owned`.
- `FrameCodec`: Runko-otsikon koodausmuotojen enum (`None` ja `Lz4`), jolla on `tag`- ja `from_tag`-muuntelumetodit.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Runkomuodon tunniste, versio, kiinteän otsikon pituus, oletusarvoinen enimmäispurkapituus ja pakkauskynnys.
- `Error` ja `Result`: Käsittelevät muun muassa rungon otsikon leikkaantumisen, tuntemattoman koodauksen, version epäsopivuuden, varattujen bittien nollasta poikkeavan arvon, pituuden ylittymisen sekä CRC-32-tarkistuksen epäonnistumisen.

## Riippuvuudet

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
