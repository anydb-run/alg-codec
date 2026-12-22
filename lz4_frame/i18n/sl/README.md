# lz4_frame

Adaptivni kodek za kompresijske okvire LZ4 s preverjanjem celovitosti IEEE CRC-32.

Kratke obremenitve in nestisljivi podatki se izpišejo v izvorni bajtni obliki; glava in uporabna obremenitev kompresijskega okvira se zapišeta le, kadar je celotna velikost po kompresiji z LZ4 manjša. Pri izvornih obremenitvah, ki se začnejo s čarobno številko okvira, kodek samodejno doda glavo nestisnjenega okvira, da odpravi dvoumnost. Pri razpakiranju se preverijo čarobna številka, različica, rezervirani biti, izvorna dolžina, razmerje med stisnjenimi in razširjenimi podatki ter kontrolna vsota CRC-32; nepakirani podatki pa se neposredno vrnejo prek mehanizma zero-copy.

## Primer uporabe

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Daljše stisljive obremenitve se zapakirajo v okvire LZ4 s CRC32.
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

  // Kratke obremenitve se vrnejo neposredno kot izvorni bajti, brez dodatne glave okvira.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Izvorne obremenitve, ki se začnejo s FRAME_MAGIC, se vedno zapakirajo v okvire, da se prepreči dvoumnost pri razpakiranju.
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

  // V kritičnih poteh se ponovno uporabljata izhodni medpomnilnik in začasni medpomnilnik za kompresijo.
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

## Opis vmesnika

- `Frame::pack_adaptive`: adaptivno pakiranje; kratki podatki in nestisljivi podatki se vrnejo nespremenjeni, podatki s predpono čarobne številke okvira pa se obvezno zapakirajo v okvire.
- `Frame::pack_adaptive_into`: piše v izhodni medpomnilnik, ki ga zagotovi klicatelj, in ponovno uporablja začasni medpomnilnik `scratch`, s čimer se izogne ponovni alokaciji in izničevanju končnega dela.
- `Frame::unpack`: preveri in razpakira kompresijske okvire; nezapakirani ali nestisnjeni okviri neposredno posodijo vhodni rez, po razstiskanju okvira LZ4 pa vrne vektor bajtov z lastništvom.
- `Frame::unpack_with_max`: izvede razpakiranje in preverjanje z uporabo prilagodljive zgornje meje za razstiskanje.
- `Frame::is_frame`: ugotovi, ali se rez bajtov začne s `FRAME_MAGIC`.
- `FrameBody`: enumeracija rezultatov razpakiranja, ki vključuje posojeni rez `Borrowed` in lastniški `Owned`.
- `FrameCodec`: enumeracija formatov kodiranja glav okvirov (`None` in `Lz4`), ki ponuja metodi `tag` in `from_tag` za pretvorbo.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: konstante za čarobno številko formata okvira, različico, dolžino fiksne glave, privzeto največjo dolžino razstiskanja in prag za kompresijo.
- `Error` in `Result`: zajemata napake, kot so obrezana glava okvira, neznana kodiranja, neujemanje različic, nenulni rezervirani biti, prekoračitev dolžine in neuspešno preverjanje CRC-32.

## Odvisnosti

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
