[rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) نىڭ تۆت گۇرۇپپا سانلىق مەلۇمات توپلىمىغا (`log`، `mesh`، `minecraft_savedata`، `mk48`؛ باھالاش كودى [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench) دا) ئاساسەن، Apple M2 Max ۋە AMD EPYC قوش سۇپىسىدا `bitcode 0.6.9` بىلەن سېلىشتۇرۇلغان گېئومېتىرىيلىك ئوتتۇرىچە نەتىجىلەر: ئەسلى كودلاش ھەجىمى %33.2 كىچىكلەيدۇ (`zlib` %13.4، `zstd` %9.2 كىچىكلەيدۇ)، دېسېرىيالىزاتسىيە سۈرئىتى 1.25x ئاشىدۇ، `zstd` نىڭ ئىككىنچى قېتىملىق سىقىش سۈرئىتى 2.15x ئاشىدۇ؛ ھەر بىر سەنارىيە بويىچە تولۇق تەپسىلاتلار ماقالىنىڭ ئاخىرىدىكى «ئىقتىدار باھالاش تەپسىلاتلىرى» قىسمىدا.

![سۇپىلار ئارا سېرىلاش، دېسېرىيالىزاتسىيە ۋە zstd سىقىش سۈرئىتى سېلىشتۇرۇشى](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![كودلاش ھەجىمى ۋە ئىككىنچى قېتىم قىسىلغان ھەجىم سېلىشتۇرۇشى](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

قوش سۇپىدىكى گېئومېتىرىيەلىك ئوتتۇرىچە تېزلىتىش نىسبىتى (`bitcode / icode`؛ `1.00x` دىن چوڭ بولسا `icode` تېزرەك دېگەنلىك):

| سۇپا | كودلاش | كود ئېچىش | قەرز ئېلىپ كود ئېچىش | zstd قىسىش |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
