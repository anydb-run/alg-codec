# lz4_frame

Адаптив LZ4-компрессия кадрларын кодлау һәм декодлау өчен модуль, IEEE CRC-32 бөтенлек тикшерүе белән бергә.

Кыска йөкләмәләр һәм компрессияләп булмый торган мәгълүматлар оригиналь байт формасында чыгарыла; LZ4 белән компрессияләгәннән соң гомуми күләме кечерәк булган очракта гына компрессияләнгән кадр башлыгы һәм йөкләмәсе языла. Кадр магик сигнатурасы белән башланган оригиналь йөкләмәләр өчен модуль ике мәгънәлелекне бетерү максатында автоматик рәвештә компрессияләнмәгән кадр башлыгын өсти. Декодлау вакытында магик сигнатура, версия, сакланган битләр, оригиналь озынлык, компрессия-дәгелгән күләм нисбәте һәм CRC-32 контрол суммасы тикшерелә; кадрга урнаштырылмаган мәгълүматлар исә турыдан-туры нуль күчерү ысулы белән кайтарыла.

## Куллану мисалы

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Озынрак компрессияләнерлек йөкләмәләр CRC32'ле LZ4 кадрларына төрөлә.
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

  // Кыска йөкләмәләр турыдан-туры оригиналь байтлар рәвешендә кайтарыла, өстәмә кадр башлыгы төрелми.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC белән башланган оригиналь йөкләмәләр декодлауда ике мәгънәлелекне булдырмас өчен һәрвакыт кадр итеп төрөлә.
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

  // Еш эшләнә торган юлларда чыгу буферын һәм компрессия өчен вакытлы буферны кабат кулланырга.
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

## Интерфейс тасвирламасы

- `Frame::pack_adaptive`: адаптив төрү; кыска мәгълүмат һәм компрессияләп булмый торган мәгълүмат үзгәрешсез кайтарыла, кадр магик сигнатурасы белән башланган мәгълүматка мәҗбүри рәвештә кадр өстәлә.
- `Frame::pack_adaptive_into`: чакыручы биргән чыгу буферына яза һәм `scratch` вакытлы буферын кабат куллана, кабат бүлеп бирүдән һәм ахыргы өлешне нульләүдән саклана.
- `Frame::unpack`: компрессияләнгән кадрны тикшереп ача; кадрга төрелмәгән яки компрессияләнмәгән кадрлар кереш киҫелешен турыдан-туры ишарә итеп куллана, LZ4 кадрын ачканнан соң бөтенлеккә ия байтлар векторы кайтарыла.
- `Frame::unpack_with_max`: махсус декомпрессия чиге кулланып ачу тикшерүен башкара.
- `Frame::is_frame`: байтлар киҫелешенең `FRAME_MAGIC` белән башлану-башланмавын билгели.
- `FrameBody`: ачу нәтиҗәсе перечислениесе, эчендә кереш киҫелешенә ишарә итүче `Borrowed` һәм бөтенлеккә ия `Owned` бар.
- `FrameCodec`: кадр башлыгы кодлау форматы перечислениесе (`None` һәм `Lz4`), `tag` һәм `from_tag` үзгәртү ысулларын бирә.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: кадр форматының магик сигнатурасы, версия номеры, даими башлык озынлыгы, стандарт максималь ачу озынлыгы һәм компрессия бусагасы константалары.
- `Error` һәм `Result`: киселгән кадр башлыгы, билгесез кодлау, версия туры килмәве, сакланган битләрнең нульдән аермалы булуы, озынлык чигеннән ашу һәм CRC-32 тикшерүе уңышсыз булу кебек хаталарны каплый.

## Бәйлелекләр

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
