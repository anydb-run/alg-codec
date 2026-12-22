# lz4_frame

IEEE CRC-32 무결성 검사를 포함하는 적응형 LZ4 압축 프레임 인코더/디코더.

짧은 페이로드와 압축 불가능한 데이터는 원시 바이트 형태로 그대로 출력합니다. LZ4로 압축한 후 전체 크기가 더 작아지는 경우에만 압축 프레임 헤더와 페이로드를 기록합니다. 프레임 매직 넘버로 시작하는 원시 페이로드의 경우, 인코더/디코더는 모호성을 제거하기 위해 자동으로 비압축 프레임 헤더를 추가합니다. 언패킹 시 매직 넘버, 버전, 예약 비트, 원시 길이, 압축/확장 비율 및 CRC-32 체크섬을 검증하며, 캡슐화되지 않은 데이터는 제로 카피로 바로 반환합니다.

## 사용 예시

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // 길고 압축 가능한 페이로드는 CRC32가 포함된 LZ4 프레임으로 캡슐화됩니다.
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

  // 짧은 페이로드는 추가적인 프레임 헤더 없이 원시 바이트로 바로 반환됩니다.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // FRAME_MAGIC으로 시작하는 원시 페이로드는 언패킹 시 모호성을 방지하기 위해 항상 프레임으로 캡슐화됩니다.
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

  // 핫 패스에서는 출력 버퍼와 압축 임시 버퍼를 재사용합니다.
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

## 인터페이스 설명

- `Frame::pack_adaptive`: 적응형 캡슐화. 짧은 데이터와 압축 불가능한 데이터는 원시 형태로 반환하며, 프레임 매직 넘버 접두사가 있는 데이터는 강제로 프레임을 추가합니다.
- `Frame::pack_adaptive_into`: 호출자가 제공한 출력 버퍼에 기록하고 `scratch` 임시 버퍼를 재사용하여 중복 할당과 말단 제로화를 방지합니다.
- `Frame::unpack`: 압축 프레임을 검증하고 언패킹합니다. 프레임이 없거나 비압축인 경우 입력 슬라이스를 바로 참조하며, LZ4 프레임은 압축 해제 후 소유권을 가진 바이트 벡터로 반환합니다.
- `Frame::unpack_with_max`: 사용자 정의 압축 해제 상한을 사용하여 언패킹 검증을 수행합니다.
- `Frame::is_frame`: 바이트 슬라이스가 `FRAME_MAGIC`으로 시작하는지 판단합니다.
- `FrameBody`: 언패킹 결과 열거형으로, 참조 슬라이스인 `Borrowed`와 소유권을 가진 `Owned`를 포함합니다.
- `FrameCodec`: 프레임 헤더 인코딩 형식 열거형(`None`과 `Lz4`)으로, `tag`와 `from_tag` 변환 메서드를 제공합니다.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN`: 프레임 형식 매직 넘버, 버전 번호, 고정 헤더 길이, 기본 최대 압축 해제 길이 및 압축 임계값 상수.
- `Error`와 `Result`: 잘린 프레임 헤더, 알 수 없는 인코딩, 버전 불일치, 예약 비트가 0이 아닌 경우, 길이 초과 및 CRC-32 검증 실패 등의 오류를 처리합니다.

## 의존성

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
