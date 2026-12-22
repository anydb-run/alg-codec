# lz4_frame

Adapta LZ4-komprimada kadra kodigilo kaj malkodigilo, kun IEEE CRC-32-integreca kontrolo.

Malpezaj ŝarĝoj kaj nekomprimeblaj datumoj estas eldonataj en sia originala bajta formo; la komprimada kadra kapo kaj ŝarĝo estas skribataj nur kiam la tuta volumeno post LZ4-komprimado estas pli malgranda. Por originalaj ŝarĝoj komenciĝantaj per kadra magia nombro, la kodigilo aŭtomate aldonas nekompresitan kadran kapon por forigi ambiguecon. Dum malkodado estas kontrolataj la magia nombro, versio, rezervitaj bitoj, originala longo, komprimada proporcio kaj CRC-32-kontrolsumo; nepakigitaj datumoj estas rekte redonataj per nulkopio.

## Ekzemplo de uzado

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Pli longaj komprimeblaj ŝarĝoj estas pakataj en LZ4-kadron kun CRC32.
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

  // Malpezaj ŝarĝoj estas rekte redonataj kiel originalaj bajtoj, sen aldona kadra kapo.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Originalaj ŝarĝoj komenciĝantaj per FRAME_MAGIC ĉiam estas pakataj en kadron por eviti malkodan ambiguecon.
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

  // En kritikaj pluveturoj la eldona bufero kaj la komprimada provizora bufero estas rekomencitaj.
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

## Interfaca priskribo

- `Frame::pack_adaptive`: Adapta pako; malpezaj datumoj kaj nekomprimeblaj datumoj estas redonataj senŝanĝe, dum datumoj antaŭigitaj per kadra magia nombro estas devige pakataj en kadron.
- `Frame::pack_adaptive_into`: Skribas en la de la vokanto provizitan eldonan buferon kaj rekomence uzas la provizoran buferon `scratch`, evitante ripetan asignadon kaj nuligon de la fino.
- `Frame::unpack`: Kontrolas kaj malkodas komprimadajn kadrojn; nekadrigitajn aŭ nekompresitajn kadrojn ĝi rekte pruntas kiel enigan tranĉaĵon, dum post LZ4-malkomprimado ĝi redonas propran bajtektoron.
- `Frame::unpack_with_max`: Efektas malkodan kontroladon kun uzanto-difinita malkomprimada limo.
- `Frame::is_frame`: Determinas, ĉu bajta tranĉaĵo komenciĝas per `FRAME_MAGIC`.
- `FrameBody`: Enumo de malkodaj rezultoj, enhavanta pruntitan tranĉaĵon `Borrowed` kaj propran `Owned`.
- `FrameCodec`: Enumo de kadra-kapaj kodformoj (`None` kaj `Lz4`), kun metodoj `tag` kaj `from_tag` por konvertado.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Konstantoj por la kadra magia nombro, versio, fiksa kaplongo, defaŭlta maksimuma malkomprimada longo kaj komprimada sojlo.
- `Error` kaj `Result`: Kovras erarojn kiel troaĉetita kadra kapo, nekonata kodo, versia nesamspeco, nenulaj rezervitaj bitoj, longo super la limo kaj CRC-32-kontrola malsukceso.

## Dependoj

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
