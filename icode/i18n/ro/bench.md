Pe baza celor patru seturi de date din [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata`, `mk48`; codul de evaluare se află în [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)), pe cele două platforme Apple M2 Max și AMD EPYC, rezultatele mediei geometrice obținute în comparație cu `bitcode 0.6.9` sunt următoarele: dimensiunea codificării brute a scăzut cu 33.2% (cu 13.4% pentru `zlib` și cu 9.2% pentru `zstd`), deserializarea este de 1.25x mai rapidă, iar compresia secundară cu `zstd` este de 2.15x mai rapidă. Detaliile complete pentru fiecare scenariu se găsesc la finalul documentului, în secțiunea „Detalii privind evaluarea performanței”.

![Comparație între platforme a vitezelor de serializare, deserializare și compresie zstd](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Comparația volumului de codare și a volumului după compresia secundară](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Raportul mediu geometric de accelerare pe cele două platforme (`bitcode / icode`, valori mai mari de `1.00x` indică faptul că `icode` este mai rapid):

| Platformă | Serializare | Deserializare | Decodare prin împrumut | Compresie zstd |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
