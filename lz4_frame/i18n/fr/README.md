# lz4_frame

Encodeur/décodeur de trames LZ4 adaptatif, avec vérification d'intégrité IEEE CRC-32.

Les charges utiles courtes et les données non compressibles sont restituées sous forme de octets bruts ; l'en-tête et la charge utile d'une trame compressée ne sont écrits que si la taille totale après compression LZ4 est inférieure. Pour les charges utiles brutes commençant par le magic number d'une trame, l'encodeur/décodeur ajoute automatiquement un en-tête de trame non compressée afin d'éliminer toute ambiguïté. Lors du décodage, le magic number, la version, les bits réservés, la longueur brute, le taux de compression/décompression et la somme de contrôle CRC-32 sont vérifiés ; les données non encapsulées sont renvoyées directement par emprunt sans copie.

## Exemples d'utilisation

```rust
use core::error::Error as StdError;

use lz4_frame::{FRAME_MAGIC, Frame, FrameBody};

fn main() -> Result<(), Box<dyn StdError>> {
  // Les charges utiles longues et compressibles sont encapsulées dans des trames LZ4 avec CRC32.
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

  // Les charges utiles courtes sont renvoyées directement sous forme de octets bruts, sans en-tête de trame supplémentaire.
  let short = b"short payload";
  let short_packed = Frame::pack_adaptive(short)?;
  println!(
    "short: raw={} B, packed={} B, framed={}",
    short.len(),
    short_packed.len(),
    Frame::is_frame(&short_packed)
  );

  // Les charges utiles brutes commençant par FRAME_MAGIC sont toujours encapsulées dans une trame, afin d'éviter toute ambiguïté lors du décodage.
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

  // Dans les chemins critiques, les tampons de sortie et les tampons temporaires de compression sont réutilisés.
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

## Description des interfaces

- `Frame::pack_adaptive` : encapsulation adaptative ; les données courtes et non compressibles sont renvoyées telles quelles, tandis que les données précédées du magic number d'une trame reçoivent obligatoirement un en-tête.
- `Frame::pack_adaptive_into` : écriture dans le tampon de sortie fourni par l'appelant et réutilisation du tampon temporaire `scratch`, afin d'éviter des allocations répétées et le remplissage de zéros en fin de tampon.
- `Frame::unpack` : vérifie et décode les trames compressées ; pour les trames non encadrées ou non compressées, il emprunte directement le slice d'entrée, tandis que les trames LZ4 décompressées sont renvoyées sous forme de vecteur d'octets propriétaire.
- `Frame::unpack_with_max` : effectue la vérification du décodage en utilisant une limite de décompression personnalisée.
- `Frame::is_frame` : détermine si un slice d'octets commence par `FRAME_MAGIC`.
- `FrameBody` : énumération des résultats du décodage, comprenant `Borrowed` (slice emprunté) et `Owned` (données propriétaires).
- `FrameCodec` : énumération des formats d'en-tête de trame (`None` et `Lz4`), fournissant les méthodes de conversion `tag` et `from_tag`.
- `FRAME_MAGIC`, `FRAME_VERSION`, `FRAME_HEADER_LEN`, `FRAME_RAW_MAX`, `COMPRESS_MIN` : constantes relatives au magic number du format de trame, à sa version, à la longueur fixe de l'en-tête, à la longueur maximale de décompression par défaut et au seuil de compression.
- `Error` et `Result` : couvrent les erreurs suivantes : troncature de l'en-tête de trame, encodage inconnu, incompatibilité de version, bits réservés non nuls, dépassement de la limite de longueur et échec de la vérification CRC-32.

## Dépendances

- [crc32fast](https://crates.io/crates/crc32fast)
- [lz4_flex](https://crates.io/crates/lz4_flex)
- [thiserror](https://crates.io/crates/thiserror)
- [zerocopy](https://crates.io/crates/zerocopy)
