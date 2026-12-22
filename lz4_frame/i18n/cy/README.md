# lz4_frame

Codeinydd-degodydd fframau cywasgedig LZ4 addasol, gydag arholiad cyflawnrwydd IEEE CRC-32.

Rhoddir llwythiau byr a data anghywasgadwyd yn eu ffurf bythynol; dim ond pan fo'r maint cyfan yn llai ar ôl cywasgu LZ4 y caiff pen ffram gywasgedig a'r llwyth eu ysgrifennu. I llwythiau bythynol sy'n dechrau gyda magic ffram, ychwanegir pen ffram amgysgedig gan y codeinydd-degodydd yn awtomatig i ddileu ansicrwydd. Ar ddatgofnodi, gwirir y magic, y fersiwn, y bitiau cadw, hyd bythynol, cymhareb chwyddo cywasgu a swm gwirio CRC-32; data heb ei fframio a brynir yn uniongyrchol trwy zero-copy.

## Enghreifftiau defnydd

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Caiff llwythiau hyr a chyasgadwyd eu fframio fel ffram LZ4 gyda CRC32.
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

  // Rhoddir llwythiau byr yn ôl yn uniongyrchol fel bythyniau bythynol, heb fframio pen ychwanegol.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Llwythiau bythynol sy'n dechrau gyda FRAME_MAGIC caiff eu fframio bob amser, i atal ansicrwydd wrth ddatgofnodi.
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

  // Aildefnyddir cefnfydd allbwn a chefnfydd storfa cywasgu ar y llwybrau poeth.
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

## Disgrifiad y rhyngwyneb

- `Frame::pack_adaptive`: fframio addasol; rhoddir data byr a data anghywasgadwyd yn ôl fel y maen nhw, a chaiff data sydd â blaenoriau magic ffram ei fframio'n gorfodol.
- `Frame::pack_adaptive_into`: ysgrifennir i gefnfydd allbwn a ddarperir gan y galwfa a aildefnyddir y cefnfydd storfa `scratch`, gan osgoi dosbarthu ailadroddus ac ail-lenu'r terfyn ol.
- `Frame::unpack`: gwirir a ddatgofnodir fframau cywasgedig; llwythiau heb fframio neu fframau amgysgedig a brynir yn uniongyrchol o'r slice mewnbynnu, a fframiau LZ4 a ddadwasgwir a darganfynnir fel vector bythynau a berthynir.
- `Frame::unpack_with_max`: cynnal datgofnodi a gwerthuso gyda ffin dadwasgu addasu.
- `Frame::is_frame`: penderfynu a yw slice bythynau yn dechrau gyda `FRAME_MAGIC`.
- `FrameBody`: enum canlyniadau datgofnodi, yn cynnwys `Borrowed` (slice a bryn) a `Owned` (gweithred a berthynir).
- `FrameCodec`: enum fformat codio pen ffram (`None` a `Lz4`), sy'n darparu dulliau troi `tag` a `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: cysonion magic fformat ffram, rhif fersiwn, hyd pen sefydlog, hyd ddatgofnodi uchaf rhagosodedig a throshold cywasgu.
- `Error` a `Result`: gorchymygiadau sy'n gorchuddio pen ffram torlosgedig, codio anhysbys, anghydfordd fersiwn, bitiau cadw an-sero, hydoedd yn ôl trefn, a methiant gwirio CRC-32.

## Dibyniaethau

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
