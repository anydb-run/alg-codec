[rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) の4つのデータセット（`log`、`mesh`、`minecraft_savedata`、`mk48`。評価コードは [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench) を参照）に基づき、Apple M2 Max と AMD EPYC の2つのプラットフォーム上で `bitcode 0.6.9` と比較した幾何平均の結果は次の通りです。生のエンコードサイズは33.2%縮小（`zlib` は13.4%縮小、`zstd` は9.2%縮小）、逆シリアル化は1.25倍高速化、`zstd` による2次圧縮は2.15倍高速化しました。シナリオ別の詳細な結果は文末の「性能評価の詳細」をご参照ください。

![クロスプラットフォームにおけるシリアル化、逆シリアル化、zstd 圧縮の速度比較](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![コードサイズと2次圧縮後サイズの比較](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

2プラットフォームの幾何平均高速化率（`bitcode / icode`。`1.00x` 超で `icode` の方が高速）：

| プラットフォーム | シリアライズ | 逆シリアライズ | 借用デコード | zstd 圧縮 |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
