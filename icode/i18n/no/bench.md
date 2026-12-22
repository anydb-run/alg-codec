Basert på fire datasett fra [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata`, `mk48`; testekoden finnes i [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)), på begge plattformene Apple M2 Max og AMD EPYC, sammenlignet med `bitcode 0.6.9`, er de geometriske gjennomsnittsresultatene: den opprinnelige kodede størrelsen reduseres med 33.2% (`zlib` reduseres med 13.4%, `zstd` reduseres med 9.2%), deserialisering går 1.25x raskere, sekundærkomprimering med `zstd` går 2.15x raskere. Fullstendige detaljer per scenario finnes i «Detaljer om ytelsestestene» i slutten av dokumentet.

![Sammenligning av serialiserings- og deserialiseringshastigheter samt zstd-komprimeringshastighet på tvers av plattformer](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Sammenligning av kodestørrelse og størrelse etter sekundærkomprimering](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Geometrisk gjennomsnittlig hastighetsforhold på de to plattformene (`bitcode / icode`; verdier over `1.00x` betyr at `icode` er raskere):

| Plattform | Serialisering | Deserialisering | Avkoding med låner | zstd-komprimering |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
