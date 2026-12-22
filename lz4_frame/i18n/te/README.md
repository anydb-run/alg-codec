# lz4_frame

అనుకూల LZ4 కంప్రెషన్ ఫ్రేమ్ ఎన్‌కోడర్-డీకోడర్, IEEE CRC-32 ఇంటిగ్రిటీ చెక్‌తో కూడినది.

చిన్న లోడ్‌లు మరియు కంప్రెస్ చేయలేని డేటాను మూల బైట్ రూపంలోనే అవుట్‌పుట్ చేస్తుంది; LZ4తో కంప్రెస్ చేసిన తర్వాత మొత్తం పరిమాణం తగ్గినప్పుడు మాత్రమే కంప్రెస్డ్ ఫ్రేమ్ హెడర్ మరియు పేలోడ్‌ను రాస్తుంది. ఫ్రేమ్ మ్యాజిక్‌తో మొదలయ్యే మూల లోడ్‌లకు, సందిగ్ధతను తొలగించడానికి ఎన్‌కోడర్-డీకోడర్ స్వయంచాలకంగా అన్‌కంప్రెస్డ్ ఫ్రేమ్ హెడర్‌ను జోడిస్తుంది. అన్‌ప్యాక్ చేసేటప్పుడు మ్యాజిక్, వెర్షన్, రిజర్వ్ బిట్‌లు, మూల పొడవు, కంప్రెషన్-డీకంప్రెషన్ నిష్పత్తి మరియు CRC-32 చెక్‌సమ్‌లను ధృవీకరిస్తుంది; ప్యాక్ చేయని డేటాను సున్నా-కాపీ ద్వారా నేరుగా తిరిగి ఇస్తుంది.

## ఉపయోగ ఉదాహరణ

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // పొడవైన, కంప్రెస్ చేయగల లోడ్‌ను CRC32తో కూడిన LZ4 ఫ్రేమ్‌గా ప్యాక్ చేస్తారు.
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

  // చిన్న లోడ్‌ను అదనపు ఫ్రేమ్ హెడర్ లేకుండా మూల బైట్‌లుగానే తిరిగి ఇస్తారు.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC‌తో మొదలయ్యే మూల లోడ్‌ను అన్‌ప్యాక్ సందిగ్ధతను నివారించడానికి ఎల్లప్పుడూ ఫ్రేమ్‌గా ప్యాక్ చేస్తారు.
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

  // హాట్-పాత్‌లో అవుట్‌పుట్ బఫర్‌ను మరియు కంప్రెషన్ స్క్రాచ్ బఫర్‌ను పునఃఉపయోగిస్తారు.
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

## ఇంటర్‌ఫేస్ వివరణ

- `Frame::pack_adaptive`: అనుకూల ప్యాకింగ్; చిన్న డేటా మరియు కంప్రెస్ చేయలేని డేటాను మూల రూపంలోనే తిరిగి ఇస్తుంది, ఫ్రేమ్ మ్యాజిక్ ప్రీఫిక్స్ ఉన్న డేటాకు తప్పనిసరిగా ఫ్రేమ్‌ను జోడిస్తుంది.
- `Frame::pack_adaptive_into`: కాల్ చేసేవారు అందించిన అవుట్‌పుట్ బఫర్‌లో రాసి, `scratch` స్క్రాచ్ బఫర్‌ను పునఃఉపయోగిస్తుంది; తద్వారా పునరావృత అలాట్‌మెంట్‌లు మరియు తుది భాగాన్ని సున్నా చేయడం నివారించబడుతుంది.
- `Frame::unpack`: కంప్రెస్డ్ ఫ్రేమ్‌ను ధృవీకరించి అన్‌ప్యాక్ చేస్తుంది; ఫ్రేమ్ లేని లేదా అన్‌కంప్రెస్డ్ ఫ్రేమ్‌లకు ఇన్‌పుట్ స్లైస్‌ను నేరుగా బోర్రో చేస్తుంది, LZ4 ఫ్రేమ్‌ను డీకంప్రెస్ చేసిన తర్వాత యాజమాన్యం కలిగిన బైట్ వెక్టర్‌ను తిరిగి ఇస్తుంది.
- `Frame::unpack_with_max`: కస్టమ్ డీకంప్రెషన్ పరిమితిని ఉపయోగించి అన్‌ప్యాక్ ధృవీకరణను నిర్వహిస్తుంది.
- `Frame::is_frame`: బైట్ స్లైస్ `FRAME_MAGIC`తో మొదలవుతుందో లేదో నిర్ధారిస్తుంది.
- `FrameBody`: అన్‌ప్యాక్ ఫలిత ఎన్యుమ్; బోర్రో చేసిన స్లైస్ `Borrowed` మరియు యాజమాన్యం కలిగిన `Owned`లను కలిగి ఉంటుంది.
- `FrameCodec`: ఫ్రేమ్ హెడర్ ఎన్‌కోడింగ్ ఫార్మాట్ ఎన్యుమ్ (`None` మరియు `Lz4`); `tag` మరియు `from_tag` మార్పిడి పద్ధతులను అందిస్తుంది.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: ఫ్రేమ్ ఫార్మాట్ మ్యాజిక్, వెర్షన్ నంబర్, స్థిర హెడర్ పొడవు, డీఫాల్ట్ గరిష్ఠ డీకంప్రెషన్ పొడవు మరియు కంప్రెషన్ థ్రెషోల్డ్ కాన్స్టెంట్‌లు.
- `Error` మరియు `Result`: కత్తిరించబడిన ఫ్రేమ్ హెడర్, తెలియని ఎన్‌కోడింగ్, వెర్షన్ సరిపోలకపోవడం, రిజర్వ్ బిట్‌లు సున్నా కాకపోవడం, పొడవు పరిమితిని దాటడం మరియు CRC-32 చెక్ విఫలం కావడం వంటి తప్పులను కవర్ చేస్తాయి.

## ఆధారాలు

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
