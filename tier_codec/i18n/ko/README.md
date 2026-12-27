# tier_codec

단일 코어 무락 저장 엔진을 위한 계층적 압축 인/디코더 라이브러리로, 미디어 매직 넘버 바이패스, FearlessSIMD 엔트로피 퀵 스크리닝, 압축 해제 폭탄 방지 및 타임슬라이스 협동 양보 기능이 내장되어 있습니다.

## 핵심 기능

- 코어 내 상태 재사용: LocalTierCodec은 명시적으로 스레드 간 전송 불가로 표시되며, lz4_flex 압축 해시 테이블과 순수 Rust 기반 mzstd 인/디코더를 상주 재사용합니다.
- 매직 넘버 및 고엔트로피 퀵 스크리닝: JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD 등 이미 압축된 매직 넘버를 자동 식별하여 직접 바이패스하고, 대용량 입력에 대해서는 FearlessSIMD로 통계적 분포를 샘플링하며, inherited_high_entropy를 투명 전달하여 중복 탐지를 방지합니다.
- 이득 및 안전 가드레일: 압축률이 약 3.125%에 미달하거나 입력이 지나치게 작을 경우 자동으로 Raw로 회귀하며, 압축 해제 상한값과 디코딩 윈도우를 엄격히 검증하여 압축 해제 폭탄을 방지합니다.
- 협동 배치 스케줄링: Sans-I/O 비동기 배치 인터페이스를 제공하며, 시간 예산에 따라 코루틴 양보를 자동으로 트리거합니다.
- 기존 메커니즘 소거 목록: 기존 lz4_frame은 worker/deploy, kv/format, sql/exec, sql/trigger에서 여전히 독립적으로 사용 중이며, 향후 각 모듈이 일정에 따라 tier_codec로 마이그레이션된 후 일괄 소거됩니다.

## 사용 예시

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
