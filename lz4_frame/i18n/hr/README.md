# lz4_frame

Adaptivni enkoder i dekoder LZ4 komprimiranih okvira, s IEEE CRC-32 provjerom integriteta.

Kratka korisna opterećenja i nekompresibilni podaci izlazno se ostavljaju u izvornom bajtovskom obliku; zaglavlje i korisni podaci komprimiranog okvira zapisuju se samo ako je ukupna veličina nakon LZ4 kompresije manja. Ako izvorno korisno opterećenje počinje magičnim brojem okvira, enkoder i dekoder automatski dodaju zaglavlje nekompresiranog okvira kako bi uklonili dvosmislenost. Tijekom raspakiravanja provjeravaju se magični broj, verzija, rezervirani bitovi, izvorna duljina, omjer kompresije i dekompresije te CRC-32 zbroj provjere; nepakirani podaci izravno se vraćaju putem zero-copy mehanizma.

## Primjer uporabe

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Dulja kompresibilna korisna opterećenja pakiraju se u LZ4 okvire s CRC32 provjerom.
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

  // Kratka korisna opterećenja vraćaju se izravno kao izvorni bajtovi, bez dodatnog pakiranja u okvire.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Izvorna korisna opterećenja koja počinju s FRAME_MAGIC uvijek se pakiraju u okvire kako bi se spriječila dvosmislenost pri raspakiravanju.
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

  // U kritičnim putanjama ponovno se koriste izlazni međuspremnik i privremeni kompresijski međuspremnik.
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

## Opis sučelja

- `Frame::pack_adaptive`: adaptivno pakiranje; kratki i nekompresibilni podaci vraćaju se u izvornom obliku, a podaci s prefiksom magičnog broja okvira obvezno se pakiraju u okvire.
- `Frame::pack_adaptive_into`: zapisuje u izlazni međuspremnik koji pruža pozivatelj i ponovno koristi privremeni međuspremnik `scratch`, čime se izbjegavaju ponovljene alokacije i poništavanje podataka na kraju.
- `Frame::unpack`: provjerava i raspakira komprimirane okvire; okvire bez zaglavlja ili nekompresirane okvire izravno vraća kao posuđene presjeke ulaza, dok se nakon dekompresije LZ4 okvira vraća vektor bajtova s punim vlasništvom.
- `Frame::unpack_with_max`: provodi raspakiravanje i provjere uz prilagodivu gornju granicu dekompresije.
- `Frame::is_frame`: utvrđuje započinje li presjek bajtova s `FRAME_MAGIC`.
- `FrameBody`: enumeracija rezultata raspakiravanja, koja obuhvaća posuđeni presjek `Borrowed` i vlasnički podatak `Owned`.
- `FrameCodec`: enumeracija formata kodiranja zaglavlja okvira (`None` i `Lz4`), koja pruža metode `tag` i `from_tag` za pretvorbu.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: konstante za magični broj formata okvira, verziju, fiksnu duljinu zaglavlja, zadanu maksimalnu duljinu dekompresije i prag kompresije.
- `Error` i `Result`: obuhvaćaju pogreške poput odsijecanja zaglavlja okvira, nepoznatog kodiranja, neusklađene verzije, nultih rezerviranih bitova, prekoračenja duljine i neuspjeha CRC-32 provjere.

## Ovisnosti

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
