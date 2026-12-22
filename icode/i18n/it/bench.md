Basandosi sui quattro set di dati di [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata` e `mk48`; codice di valutazione in [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)), le medie geometriche dei risultati confrontati con `bitcode 0.6.9`, misurate su Apple M2 Max e AMD EPYC, mostrano: riduzione del 33,2% del volume della codifica originale (`zlib` −13,4%, `zstd` −9,2%), accelerazione della deserializzazione di 1,25x e della seconda compressione con `zstd` di 2,15x; i dettagli completi per scenario sono in «Dettagli della valutazione delle prestazioni» a fine documento.

![Confronto delle velocità di serializzazione, deserializzazione e compressione zstd su più piattaforme](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Confronto tra il volume di codifica e il volume di compressione secondaria](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Rapporti di accelerazione medi geometrici su entrambe le piattaforme (`bitcode / icode`; valori superiori a `1,00x` indicano che `icode` è più veloce):

| Piattaforma | Serializzazione | Deserializzazione | Decodifica con prestito | Compressione zstd |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1,13x | 1,35x | 1,14x | 2,12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0,87x | 1,17x | 1,02x | 2,19x |
