Basado en los cuatro conjuntos de datos de [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata` y `mk48`; el código de evaluación está en [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)), estos son los resultados de la media geométrica de la comparación con `bitcode 0.6.9` en las plataformas Apple M2 Max y AMD EPYC: el tamaño de la codificación original se redujo un 33,2 % (`zlib` lo redujo un 13,4 % y `zstd` un 9,2 %), la deserialización se aceleró 1,25x y la compresión secundaria con `zstd` se aceleró 2,15x. Para los detalles completos por escenario, consulte la sección «Detalles de la evaluación de rendimiento» al final del documento.

![Comparación de las velocidades de serialización, deserialización y compresión con zstd entre plataformas](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Comparación del tamaño de codificación y del tamaño tras la compresión secundaria](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Relación de aceleración de la media geométrica en ambas plataformas (`bitcode / icode`; un valor superior a `1.00x` indica que `icode` es más rápido):

| Plataforma | Serialización | Deserialización | Decodificación por préstamo | Compresión con zstd |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1,13x | 1,35x | 1,14x | 2,12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0,87x | 1,17x | 1,02x | 2,19x |
