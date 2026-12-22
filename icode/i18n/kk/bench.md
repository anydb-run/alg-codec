[rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) жобасындағы төрт деректер жиынына (`log`, `mesh`, `minecraft_savedata`, `mk48`; бағалау коды — [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)) негізделген, Apple M2 Max және AMD EPYC платформаларында `bitcode 0.6.9` нұсқасымен салыстырмалы геометриялық орташа нәтижелер: бастапқы кодтау көлемі 33.2%-ға азайды (`zlib` 13.4%-ға, `zstd` 9.2%-ға азайды), десериалдау 1.25x жылдамдады, `zstd` арқылы қайта сығу 2.15x жылдамдады; толық сценарийлік егжей-тегжейлер мақаланың соңындағы «Өнімділікті бағалау егжей-тегжейлері» бөлімінде қарастырылған.

![Платформалар аралық сериалдау, десериалдау және zstd сығу жылдамдықтарын салыстыру](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Кодтау көлемі мен қайта сығу көлемінің салыстыруы](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Екі платформадағы геометриялық орташа жылдамдау коэффициенті (`bitcode / icode`; `1.00x`-тен үлкен болса, `icode` жылдамырақ):

| Платформа | Сериалдау | Десериалдау | Borrow декодтау | zstd сығу |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
