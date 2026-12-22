Basert på fire datasett frå [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata`, `mk48`; testkoden finst i [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)), viser det geometriske gjennomsnittet av samanlikninga med `bitcode 0.6.9` på båe plattformane Apple M2 Max og AMD EPYC: volumet til den opphavlege kodinga er redusert med 33,2 % (`zlib` redusert med 13,4 %, `zstd` redusert med 9,2 %), deserialiseringa er 1,25 gonger raskare, sekundærkomprimeringa med `zstd` er 2,15 gonger raskare. Fullstendige detaljar for kvar scene finst i «Detaljar om ytelsestestane» mot slutten av dokumentet.

![Samanlikning av serialiseringsfart, deserialiseringsfart og zstd-komprimeringsfart på tvers av plattformar](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Samanlikning av kodingsvolum og volum etter sekundærkomprimering](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Geometrisk gjennomsnittleg akselerasjonsforhold på dei to plattformane (`bitcode / icode`; verdiar over `1.00x` tyder at `icode` er raskare):

| Plattform | Serialisering | Deserialisering | Låneavkoding | zstd-komprimering |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1,13x | 1,35x | 1,14x | 2,12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0,87x | 1,17x | 1,02x | 2,19x |
