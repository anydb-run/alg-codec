Mula sa apat na dataset ng [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata`, `mk48`; ang code ng pagsusuri ay nasa [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)), ito ang geometric mean na resulta ng paghahambing sa `bitcode 0.6.9` sa Apple M2 Max at AMD EPYC: 33.2% mas maliit ang raw encoding size (13.4% para sa `zlib`, 9.2% para sa `zstd`), 1.25x mas mabilis ang deserialization, at 2.15x mas mabilis ang pangalawang compression gamit ang `zstd`. Ang kumpletong detalye bawat senaryo ay nasa "Mga Detalye ng Pagsusuri sa Performance" sa dulo.

![Paghahambing ng bilis ng serialization, deserialization, at zstd compression sa cross-platform](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Paghahambing ng laki ng encoding at laki ng pangalawang compression](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Geometric mean na speedup ratio sa dalawang platform (`bitcode / icode`; kung mas mataas sa `1.00x`, mas mabilis ang `icode`):

| Platform | Serialization | Deserialization | Borrowed Decoding | zstd Compression |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
