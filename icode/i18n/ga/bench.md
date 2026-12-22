Bunaithe ar na ceithre thacar sonraí ó [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata`, `mk48`, féach ar an gcód measúnaithe i [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)), ar dhá ardán (Apple M2 Max agus AMD EPYC), torthaí meán-geoiméadrach i gcomparáid le `bitcode 0.6.9`: laghdaíodh méid an chódaithe bhunaidh faoi 33.2% (faoi 13.4% le `zlib`, faoi 9.2% le `zstd`), luasú 1.25x ar an díchódú, luasú 2.15x ar chomhbhrú dara céime `zstd`, mionsonraí iomlána do gach cás i "Sonraí Measúnaithe Feidhmíochta" ag deireadh an téiste.

![Comparáid idir-ardán ar luas sraitheála, díshraitheála agus comhbhrú zstd](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Comparáid idir méid an chódaithe agus méid an dara comhbhrú](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Coibhneas meán-geoiméadrach an mhéadaithe ar an dá ardán (`bitcode / icode`; is brí le luach níos mó ná `1.00x` go bhfuil `icode` níos tapúla):

| Ardán | Siondrúchán | Díshiondrúchán | Díchódú iasachta | Comhbhrú zstd |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
