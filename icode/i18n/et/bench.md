Projekti [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) nelja andmestiku (`log`, `mesh`, `minecraft_savedata` ja `mk48`; hindamiskoodi leiab [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench) kataloogis) põhjal Apple M2 Maxi ja AMD EPYCi platvormidel saadud geomeetriline keskmine võrdluses `bitcode 0.6.9`-ga: algse kodeeringu maht vähenes 33.2% (`zlib`-i puhul 13.4%, `zstd`-i puhul 9.2%), deserialiseerimine kiirenes 1.25x ning `zstd` sekundaalne kompressioon kiirenes 2.15x. Täielik stsenaariumikaupa ülevaade on toodud artikli lõpus pealkirja all „Jõudluse hindamise üksikasjad".

![Ristplatvormiline serialiseerimise, deserialiseerimise ja zstd-kompressiooni kiiruste võrdlus](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Kodeerimismahtude ja sekundaarse kompressiooni mahtude võrdlus](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Geomeetriline keskmine kiirenemine mõlemal platvormil (`bitcode / icode`; väärtus üle `1.00x` tähendab, et `icode` on kiirem):

| Platvorm | Serialiseerimine | Deserialiseerimine | Laenul dekodeerimine | zstd-kompressioon |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
