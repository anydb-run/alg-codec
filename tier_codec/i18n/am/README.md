# tier_codec

ለአንድ-ኮር ሎክ-ገድ ያለውን የማከማቻ ኢንጂን የተነጠለ የቅበላ ኮዲንግ/ዲኮዲንግ ላይብረሪ፤ በውስጥ ያለው የሚዲያ ማጂክ-ነር ባይፓስ፣ የFearlessSIMD ኢንትሮፒ ፈጣን ማጣሪያ፣ የዲኮምፕሬሽን ቦምብ መከላከያ እና በጊዜ-ሽፋን ላይ የተመሠረተ በትብብር የሥራ ምትሃትን ያካትታል።

## ዋና ባህሪያት

- በኮር ውስጥ የእንደገና-መጠቀም ሁኔታ፦ LocalTierCodec በግልጽ ለተለያዩ ትሬዶች መላክ እንደማይችል ተመልክቷል፤ የlz4_flexን የቅበላ ሃሽ ሰንጠረዥ እና pure Rust mzstd ኮደር/ዲኮደርን በቋሚነት እንደገና ይጠቀማል።
- የማጂክ-ነርና ከፍተኛ ኢንትሮፒ ፈጣን ማጣሪያ፦ JPEG፣ PNG፣ WebP፣ MP4፣ HEIC፣ GZIP፣ ZSTD ወዘተ የተቀበሉ ማጂክ-ነሮችን በራሱ በመለየት በቀጥታ ያሸግራል፤ ለትላልቅ የእታወቅ ክፍሎች ደግሞ FearlessSIMDን በመጠቀም የመደበኛነት ስርጭትን ይመረምራል፤ ደጋግሞ ምርመራን ለመከላከል inherited_high_entropyን በ�
- ጥቅምና የአክቶ መጠበቂያ፡ የመጠቀም ልዩነት ከ 3.125% በታች ከሆነ ወይም መግባቱ በጣም ትንሽ ከሆነ ወደ Raw በራስ-ራስ ይመለሳል፤ የመፍጠን ላይኮቹንና የመፍታት መስኮቶችን በጥብቅ በማረጋገጥ የመፍጠን ባንባ ይከላከላል።
- ተቀራሪ የዋልታ ማስገባት፡ Sans-I/O የአግሊ ስራ መገባበቻ ይሰጣል፣ በጊዜ ወጪ መሠረት ኮሮችን በራስ-ራስ ይነካል።
- ጥሩ ሥርዓት የመውጋት ዝርዝር፡ ጥንታዊው lz4_frame ገና በ worker/deploy, kv/format, sql/exec, sql/trigger ተናጠል ይጠቀማል፤ በተቀጣሪ በተለያየ ጊዜ ወደ tier_codec ከተሸገገ በጠቅላላ ይጠፋል።

## ጥቅም ምሳሌ

```rust
use tier_codec::{LocalTierCodec, TierProfile};

fn main() {
  let mut codec = LocalTierCodec::new().unwrap();
  let input = b"example-structured-object-payload-for-tier-codec-".repeat(16);
  let enc = codec.encode(&input, TierProfile::Hot, false).unwrap();
  let dec = codec.decode(enc.codec, &enc.payload, enc.raw_len).unwrap();
  assert_eq!(dec, input);
}
```
