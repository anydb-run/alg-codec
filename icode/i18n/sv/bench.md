Baserat på de fyra datamängderna från [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata`, `mk48`; utvärderingskoden finns i [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)), geometriskt medel av jämförelsen med `bitcode 0.6.9` på plattformarna Apple M2 Max och AMD EPYC: den ursprungliga kodade storleken minskade med 33.2% (`zlib` minskade med 13.4%, `zstd` minskade med 9.2%), deserialisering 1.25x snabbare, `zstd`-sekundärkomprimering 2.15x snabbare. Fullständig detaljerad redogörelse per scen finns i "Detaljerad prestandautvärdering" i slutet av dokumentet.

![Jämförelse av serialisering, deserialisering och zstd-komprimeringshastighet över plattformar](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Jämförelse av kodad volym och volym efter sekundär komprimering](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Geometriskt medelvärde av hastighetsökningen på de två plattformarna (`bitcode / icode`; värden över `1.00x` innebär att `icode` är snabbare):

| Plattform | Serialisering | Deserialisering | Lånad avkodning | zstd-komprimering |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
