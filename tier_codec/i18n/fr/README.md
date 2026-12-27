# tier_codec

Bibliothèque de codage-décodage par compression hiérarchisée destinée à un moteur de stockage sans verrou monocœur, intégrant le contournement des signatures multimédias, le filtrage rapide d'entropie FearlessSIMD, la protection contre les bombes de décompression et le cédage coopératif de tranches temporelles.

## Fonctionnalités principales

- Réutilisation d'état au sein du noyau : LocalTierCodec est explicitement marqué comme non transmissible entre threads et conserve de manière persistante la table de hachage de compression lz4_flex ainsi que le codec mzstd en Rust pur.
- Signatures et filtrage rapide de haute entropie : identification automatique et contournement direct des signatures déjà compressées (JPEG, PNG, WebP, MP4, HEIC, GZIP, ZSTD, etc.) ; pour les gros blocs d'entrée, échantillonnage et analyse statistique de distribution via FearlessSIMD, avec prise en charge de la transmission transparente de inherited_high_entropy afin d'éviter les détections redondantes.
- Rendement et garde-fous : retour automatique à Raw si le taux de compression est inférieur à environ 3,125 % ou si l'entrée est trop petite ; vérification stricte des limites de décompression et de la fenêtre de décodage pour prévenir les bombes de décompression.
- Orchestration par lots coopérative : fournit une interface asynchrone Sans-I/O pour le traitement par lots, déclenchant automatiquement le cédage de coroutine en fonction du budget temporel.
- Liste des anciens mécanismes à retirer : lz4_frame est encore utilisé indépendamment par worker/deploy, kv/format, sql/exec et sql/trigger ; il sera retiré de manière unifiée après la migration planifiée de chacun de ces modules vers tier_codec.

## Exemple d'utilisation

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
