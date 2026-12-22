На основу четири скупа података из [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata`, `mk48`, код за процену доступан у [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)), на платформама Apple M2 Max и AMD EPYC, приказани су геометријски просечни резултати у поређењу са `bitcode 0.6.9`: обим изворно кодираног податка смањен је за 33.2% (`zlib` за 13.4%, `zstd` за 9.2%), брзина десеријализације повећана 1.25x, секундарна компресија `zstd` убрзана 2.15x; потпуне детаље по сценаруима погледајте у одељку „Детаљи процене перформанси" на крају текста.

![Поређење брзина серијализације, десеријализације и zstd компресије на различитим платформама](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Поређење обима кодираног податка и податка након секундарне компресије](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Геометријски просек убрзања на обе платформе (`bitcode / icode`; вредности веће од `1.00x` означавају да је `icode` бржи):

| Платформа | Серијализација | Десеријализација | Декодирање уз позајмицу | zstd компресија |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
