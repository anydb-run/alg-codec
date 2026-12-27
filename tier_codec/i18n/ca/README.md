# tier_codec

Biblioteca de codificació i descodificació amb compressió multinivell per a motors d'emmagatzematge sense bloqueig orientats a un únic nucli, amb bypass integrat de signatures multimèdia, filtre ràpid d'entropia FearlessSIMD, protecció contra bombes de descompressió i cessions cooperatives de quarts de temps.

## Característiques principals

- Reutilització d'estat dins del nucli: LocalTierCodec està marcat explícitament com a no enviable entre fils i reutilitza de manera permanent la taula de hash de compressió de lz4_flex i els codificadors/descodificadors mzstd en Rust pur.
- Bypass de signatures i filtre ràpid d'alta entropia: identifica automàticament les signatures de continguts ja comprimits com JPEG, PNG, WebP, MP4, HEIC, GZIP i ZSTD i els salta directament; per a blocs d'entrada grans, mostra una mostra i n'analitza la distribució estadística amb FearlessSIMD; admet la transmissió transparent de inherited_high_entropy per evitar reexploracions.
- Reducció i mesures de seguretat: si el guany de compressió és inferior al 3,125 % o l'entrada és massa petita, es reverteix automàticament a Raw; es valida estrictament el límit de descompressió i la finestra de descodificació per prevenir bombes de descompressió.
- Programació cooperativa per lots: ofereix una interfície asincrònica Sans-I/O per lots i activa automàticament cessions de control de les corrutines segons el pressupost de temps.
- Llista de retirada de mecanismes antics: lz4_frame continua sent utilitzat de manera independent per worker/deploy, kv/format, sql/exec i sql/trigger; es retirarà de manera unificada quan cadascun d'aquests components el migri posteriorment a tier_codec.

## Exemple d'ús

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
