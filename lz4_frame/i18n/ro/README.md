# lz4_frame

Codec adaptiv pentru cadre de compresie LZ4, cu verificare a integrității prin IEEE CRC-32.

Sarcinile utile scurte și datele necompresibile sunt returnate sub formă de octeți originali; antetul cadrului comprimat și încărcătura sunt scrise doar dacă dimensiunea totală după compresia LZ4 este mai mică. Pentru sarcinile utile originale care încep cu magicul cadrului, codificatorul/decodificatorul adaugă automat un antet de cadru necomprimat pentru a elimina ambiguitatea. La deconstruire, se verifică magicul, versiunea, biții rezervați, lungimea originală, raportul de expansiune la compresie și suma de control CRC-32; datele neîmpachetate sunt returnate direct prin zero-copy.

## Exemplu de utilizare

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Sarcinile utile mai lungi, care pot fi comprimate, sunt împachetate în cadre LZ4 cu CRC32.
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

  // Sarcinile utile scurte sunt returnate direct ca octeți originali, fără un antet de cadru suplimentar.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Sarcinile utile originale care încep cu FRAME_MAGIC sunt întotdeauna împachetate într-un cadru, pentru a preveni ambiguitatea la deconstruire.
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

  // Pe căile critice, se reutilizează bufferul de ieșire și bufferul temporar de compresie.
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

## Descrierea interfețelor

- `Frame::pack_adaptive`: Împachetare adaptivă; datele scurte și cele necompresibile sunt returnate ca atare, iar datele cu prefixul magicului cadrului sunt forțate să primească un cadru.
- `Frame::pack_adaptive_into`: Scrie în bufferul de ieșire furnizat de apelant și reutilizează bufferul temporar `scratch`, evitând alocările repetate și golirea finală.
- `Frame::unpack`: Verifică și deconstruiește cadrele comprimate; pentru datele fără cadru sau necomprimate, se returnează direct o referință la felia de intrare, iar pentru cadrele LZ4, după decompresie se returnează un vector de octeți cu proprietate.
- `Frame::unpack_with_max`: Efectuează verificarea deconstruirii folosind o limită personalizată pentru decompresie.
- `Frame::is_frame`: Verifică dacă o felie de octeți începe cu `FRAME_MAGIC`.
- `FrameBody`: Enum pentru rezultatele deconstruirii, care include `Borrowed` (referință) și `Owned` (proprietate).
- `FrameCodec`: Enum pentru formatul de codificare al antetului cadrului (`None` și `Lz4`), care oferă metodele `tag` și `from_tag` pentru conversie.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Constante pentru magicul formatului de cadru, numărul de versiune, lungimea fixă a antetului, lungimea maximă implicită de decompresie și pragul de compresie.
- `Error` și `Result`: Acoperă erori precum antetul cadrului trunchiat, codificare necunoscută, versiune necompatibilă, biți rezervați nenuli, depășirea lungimii și eșecul verificării CRC-32.

## Dependențe

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
