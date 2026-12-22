# lz4_frame

Comhchuibhreoir agus dí-chomhchuibhreoir frámaí comhbhrúite LZ4 atá in-oiriúnach, in éineacht le seiceáil sláinteachta CRC-32 IEEE.

Coimhdeann luchtanna gearra agus sonraí nach féidir a chomhbhrú ina bhfoirm bhunaidh; ní chuirtear ceannairí fráma comhbhrúite agus a lucht sa scríobhán ach amháin nuair a bhíonn an méid iomlán níos lú tar éis comhbhrú LZ4. I gcás bunlucht a thosaíonn le huimhir shonrach fráma, cuirtear ceannairí fráma neamhchomhbhrúite leis go huathoibríoch ag an gcomhchuibhreoir chun doiléireacht a dhíbirt. Le linn dhí-chomhchuibhrithe, bailíodh an t-uimhir shonrach, an leagan, na bit coinnithe, an fhad bhunaidh, an cóimheas díshínteachta comhbhrúite agus suim seiceála CRC-32; maidir le sonraí neamhphacáilte, maíonn sé iad go díreach trí iolrú nialasach.

## Sampla úsáide

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Pacáiltear luchtanna fada atá in-chomhbhrú mar fhraime LZ4 le CRC32.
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

  // Filleann luchtanna gearra ina mbunbheartanna gan ceannairí fráma breise.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Pacáiltear aon bhunlucht a thosaíonn le FRAME_MAGIC i bhfráma i gcónaí, chun doiléireacht le linn dhí-chomhchuibhrithe a sheachaint.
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

  // Athúsáidtear buafairí aschuir agus buafairí sealadacha comhbhrúite sa pháth te.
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

## Míniú ar an gcomhéadan

- `Frame::pack_adaptive`: pacáil in-oiriúnach; filleann sonraí gearra agus sonraí nach féidir a chomhbhrú mar iad, agus cuirtear fráma go héigeantach le sonraí a bhfuil tairsrutha uimhir shonrach fráma acu.
- `Frame::pack_adaptive_into`: scríobhann sé isteach i mbuafair aschuir a sholáthraíonn an glaoiteoir agus athúsáideann sé an buafair shealadach `scratch`, rud a sheachnaíonn athghabháil agus nialasú an deiridh.
- `Frame::unpack`: bailíonn agus dhí-chomhchuibhríonn sé frámaí comhbhrúite; máinítear frámaí neamhphacáilte nó neamhchomhbhrúite go díreach trí shleamhnán ionchuir a fháil ar iasacht, agus tar éis dhí-chomhbhrú fráma LZ4 filleann sé veicteoir byteanna a bhfuil úinéireacht aige.
- `Frame::unpack_with_max`: déanann sé bailíú agus dí-chomhchuibriú le teorainn dhíshínte saincheaptha.
- `Frame::is_frame`: aithníonn sé an dtosaíonn sleamhnán byteanna le `FRAME_MAGIC`.
- `FrameBody`: enum toraidh dhí-chomhchuibhrithe, lena n-áirítear `Borrowed` (sleamhnán ar iasacht) agus `Owned` (úinéireacht).
- `FrameCodec`: enum formáid chódaithe ceannairí fráma (`None` agus `Lz4`), lena bhfuil modhanna `tag` agus `from_tag` le haghaidh tiontaithe.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: tairisigh don uimhir shonrach formáid fráma, don uimhir leagáin, do fhad sheasta an cheannairí, do fhad uasta réamhshocraithe díshínte agus don tairseach chomhbhrúite.
- `Error` agus `Result`: clúdaíonn siad earráidí amhail ceannairí fráma gearrtha, códú anaithnid, leaganachtaí neamhchomhoiriúnacha, bit coinnithe neamh-nialasacha, sárú teorainne fad, agus teip seiceála CRC-32.

## Spleáchais

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
