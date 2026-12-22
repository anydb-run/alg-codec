Na temelju četiri skupova podataka iz [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata`, `mk48`; kod za testiranje v. [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)), na platformama Apple M2 Max i AMD EPYC, geometrijski prosjaci u usporedbi s `bitcode 0.6.9`: zapremina početnog kodiranja smanjena za 33,2 % (`zlib` za 13,4 %, `zstd` za 9,2 %), deserializacija ubrzana 1,25x, sekundarno komprimiranje s `zstd` ubrzano 2,15x; potpune pojedinosti po scenarijima u odjeljku „Detalji procjene performansi" na kraju teksta.

![Usporedba brzina serializacije, deserializacije i zstd komprimiranja na različitim platformama](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Usporedba veličine kodiranja i veličine sekundarne kompresije](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Geometrijski prosječni omjer ubrzanja na dvije platforme (`bitcode / icode`; vrijednosti veće od `1.00x` znače da je `icode` brži):

| Platforma | Serializacija | Deserializacija | Dekodiranje uz posudbu | zstd kompresija |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1,13x | 1,35x | 1,14x | 2,12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0,87x | 1,17x | 1,02x | 2,19x |
