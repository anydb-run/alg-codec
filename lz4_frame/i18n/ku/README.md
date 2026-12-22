# lz4_frame

Kodker û dekodkerê çarçoveyên kompresyona LZ4 ya adaptîf, bi kontrola temamîyê ya IEEE CRC-32.

Barên kurt û daneyên ku nayên kompreskirin bi forma xwe ya orîjînal a byteyan tên derxistin; tenê dema ku piştî kompresyona LZ4 qebareya giştî kêmtir dibe, serê çarçoveya kompreskirî û bar tê nivîsandin. Ji bo barên orîjînal ên bi hejmarê sêwirandî yê çarçoveyê destpêkirî, kodker û dekodker bi xweber serê çarçoveya nekompreskirî zêde dike da ku nezelalî rake. Di dema vekirinê de, hejmarê sêwirandî, guhertoyê, bitên veqetandî, dirêjahiya orîjînal, rêjeya berfirehbûna kompresyonê û koma kontrolê ya CRC-32 tên piştrastkirin; daneyên ku nehatine pakêtkirin jî rasterast bi teknîka sifir-kopiyê tên vegerandin.

## Mînaka bikaranînê

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Barên dirêjtir ên ku dikarin bên kompreskirin wekî çarçoveyên LZ4 bi CRC32 tên pakêtkirin.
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

  // Barên kurt rasterast wekî byteyên orîjînal tên vegerandin, bêyî zêdekirina serê çarçoveyê.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Barên orîjînal ên bi FRAME_MAGIC destpêkirî her tim wekî çarçove tên pakêtkirin, da ku nezelalî di dema vekirinê de neyê çêkirin.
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

  // Di rêçên germ de, tamponên derxistinê û tamponên demkî yên kompresyonê ji nû ve tên bikaranîn.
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

## Şiroveya navberê

- `Frame::pack_adaptive`: Pakêtkirina adaptîf; daneyên kurt û daneyên ku nayên kompreskirin bi xweber tên vegerandin, daneyên bi pêşgirê hejmarê sêwirandî yê çarçoveyê bi zorê tên zêdekirin wekî çarçove.
- `Frame::pack_adaptive_into`: Daneyan nav tampona derxistinê ya ku aliyê gazîker peyda kiriye dinivîse û tampona demkî ya `scratch` ji nû ve bi kar tîne, da ku ji veqetandina dubare û sifirkirina dawiya tamponê dûr bikeve.
- `Frame::unpack`: Çarçoveyên kompreskirî piştrast dike û vedike; çarçoveyên bê-ser an nekompreskirin rasterast bi parçeya têketinê tên bikaranîn, û piştî vekirina çarçoveyên LZ4 vektoreke byteyan a xwedî mafê xwe vedigerîne.
- `Frame::unpack_with_max`: Bi sînorê vekirinê yê kesane, vekirin û piştrastkirinê pêk tîne.
- `Frame::is_frame`: Destnîşan dike ka parçeya byteyan bi `FRAME_MAGIC` dest pê dike an na.
- `FrameBody`: Enuma encamên vekirinê, ku `Borrowed` (parçeya deyndarkirî) û `Owned` (xwedî mafê xwe) dihewîne.
- `FrameCodec`: Enuma şêwazên kodkirina serê çarçoveyê (`None` û `Lz4`), bi rêbazên veguherandinê yên `tag` û `from_tag` re.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: Hejmarê sêwirandî yê formata çarçoveyê, hejmara guhertoyê, dirêjahiya sabît a serê çarçoveyê, dirêjahiya herî zêde ya vekirinê ya standard û nirxên sabît ên sînorê kompresyonê.
- `Error` û `Result`: Çewtiyên wekî qutbûna serê çarçoveyê, kodkirina nenas, naguncana guhertoyan, bitên veqetandî yên ne-sifir, derbasbûna sînorê dirêjahiyê û têkçûna kontrola CRC-32 vedihewînin.

## Girêdayîbûn

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
