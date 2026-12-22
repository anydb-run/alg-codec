# lz4_frame

LZ4 konpresio-marken kodekatzaile-deskodekatzaile egokigarria, IEEE CRC-32 osasun egiaztapenarekin.

Kargu labanak eta ezin konprimitzeko datuak byte jatorrizko formatan ateratzen dira; LZ4 konpresioaren ondoren tamaina orokorra txikiagoa bada bakarrik idazten dira konpresio-markaren goiburua eta karga. Marka magikoarekin hasten diren karga jatorrian, kodekatzaile-deskodekatzaileak modu automatikoan gehitzen du konprimatu gabeko marka-goiburua zeherkortasuna ezabatzeko. Deskonposatzean magic zenbakia, bertsioa, gorbe biltegian, jatorrizko luzeera, konpresio-zabaldu erlazioa eta CRC-32 egiaztapen-batura egiaztatzen dira; inplementatu gabeko datuak zuzenean maileguz, kopiatu gabe itzultzen dira.

## Erabilera adibidea

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Luzeagoak diren konprimatzeko gai den karguak CRC32 duen LZ4 markan inpletzatu egiten dira.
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

  // Kargu labanak zuzenean byte jatorrizkotan itzultzen dira, markaren goibururik gabe.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC-ekin hasten diren kargu jatorrizkoak beti markan inpletzatzen dira, deskonposatze-zeherkortasuna saihesteko.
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

  // Bide beroetan, irteera-buferak eta konpresio bufer behin-behinekoak berrerabiltzen dira.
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

## Interfazearen azalpena

- `Frame::pack_adaptive`: inpletatze egokigarria; datu laban eta ezin konprimitzeko datuak jatorrizkoan itzultzen dira, eta marka magikoaren aurrezko datuak behartuta markan inpletzatzen dira.
- `Frame::pack_adaptive_into`: deitzaileak emandako irteera-buferran idazten du eta `scratch` bufer behin-behinekoa berrerabiltzen du, eskaintza errepikorrak eta bukaeran zero-purugapena saihesten du.
- `Frame::unpack`: konpresio-marka egiaztatzen eta deskonposatzen du; markagabeak edo konprimatu gabeko markak sarrera-zatikia zuzenean maileguz itzultzen dute, eta LZ4 markak deskonprimatzean jabetza duen byte bektorea itzultzen du.
- `Frame::unpack_with_max`: deskonposatze-egiaztapena muga pertsonalizatuarekin exekutatzen du.
- `Frame::is_frame`: byte zatikiak `FRAME_MAGIC`-ekin hasten den edo ez zehazten du.
- `FrameBody`: deskonposatze-emaitza enum-ia, `Borrowed` zatiki mailegua eta `Owned` jabetza duena barne.
- `FrameCodec`: marka-goiburu kodifikazio formatu enum-ia (`None` eta `Lz4`), `tag` eta `from_tag` bihurketa metodoak eskaintzen ditu.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: marka formatuaren zenbaki magikoa, bertsio zenbakia, finko goiburuko luzeera, lehenetsitako deskonposatze muga maximoa eta konpresio tresna konstanteak.
- `Error` eta `Result`: marka goiburu moztailea, ezagut gabeko kodeketa, bertsio desadostasuna, gorbe biltegian zero ez, luzeera mugatik gainezka eta CRC-32 egiaztapen akatsak estaltzen dituen akatsak.

## Mendotasunak

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
