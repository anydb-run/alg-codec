Stèidhichte air ceithir sheataichean-dàta bho [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata`, `mk48`; faic [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench) airson an còd deuchainn), na toraidhean cuibheasach geo-mhearachail an coimeas ri `bitcode 0.6.9` air dà àrd-ùrlar, Apple M2 Max agus AMD EPYC: lùghdaich meud an còdaidh thùsail 33.2% (`zlib` 13.4%, `zstd` 9.2%), bidh dì-seòrsachadh 1.25x nas luaithe, bidh dàrna brùthadh le `zstd` 2.15x nas luaithe; faic «Mion-fhiosrachadh deuchainn coileanaidh» aig deireadh an artaigil airson mion-fhiosrachadh iomlan gach suidheachaidh.

![Coimeas eadar-àrd-ùrlair: astar seòrsachaidh, dì-seòrsachaidh is brùthadh zstd](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Coimeas eadar meud a' chòdaidh agus meud a' dhàrna compressaidh](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Co-mheasan luathachaidh cuibheasach-geòmatraigeach air an dà àrd-ùrlar (`bitcode / icode`; ma tha e nas motha na `1.00x`, tha `icode` nas luaithe):

| Àrd-ùrlar | Còdachadh | Dì-chòdachadh | Dì-chòdachadh le iasad | Compressadh zstd |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
