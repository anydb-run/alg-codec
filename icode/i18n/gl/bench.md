A partir dos catro conxuntos de datos de [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata` e `mk48`; o código de avaliación está en [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)), nas dúas plataformas Apple M2 Max e AMD EPYC, os resultados da media xeométrica en comparación con `bitcode 0.6.9`: o tamaño da codificación orixinal redúcese un 33,2% (`zlib` redúceo un 13,4% e `zstd` un 9,2%); a desserialización acelérase 1,25x; a compresión secundaria con `zstd` acelérase 2,15x; para os detalles completos por escenario, véxase a sección «Detalles da avaliación de rendemento» ao final do texto.

![Comparación da velocidade de serialización, desserialización e compresión con zstd entre plataformas](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Comparación do tamaño da codificación e do tamaño tras a compresión secundaria](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Razón de aceleración da media xeométrica nas dúas plataformas (`bitcode / icode`; valores superiores a `1.00x` indican que `icode` é máis rápido):

| Plataforma | Serialización | Desserialización | Descodificación por empréstito | Compresión con zstd |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1,13x | 1,35x | 1,14x | 2,12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0,87x | 1,17x | 1,02x | 2,19x |
