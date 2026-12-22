Op grond van die vier datastelle van [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata`, `mk48`; sien die evalueringskode by [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)), is die geometriese gemiddelde resultate op die twee platforms Apple M2 Max en AMD EPYC, in vergelyking met `bitcode 0.6.9`, soos volg: die oorspronklike enkoderingsgrootte het met 33.2% afgeneem (`zlib` het met 13.4% afgeneem, `zstd` met 9.2%), deserialisering het met 1.25x versnel, sekondêre kompressie met `zstd` het met 2.15x versnel, en die volledige uiteensetting per scenario is aan die einde van die dokument onder “Prestasie-evaluasiedetaille” te sien.

![Vergelyking van serialiserings-, deserialiserings- en zstd-kompressiespoed oor platforms](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Vergelyking van kodeervolume en sekondêre kompressievolume](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Geometriese gemiddelde versnellingsverhoudings op die twee platforms (`bitcode / icode`; `1.00x` of hoër beteken dat `icode` vinniger is):

| Platform | Serialisering | Deserialisering | Geleende ontkodering | zstd-kompressie |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
