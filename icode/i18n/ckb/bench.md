بە پشتبەستن بە چوار کۆمەڵە داتای [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`، `mesh`، `minecraft_savedata` و `mk48`؛ کۆدی هەڵسەنگاندن لە [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench) دایە)، لەسەر دوو پلاتفۆرمی Apple M2 Max و AMD EPYC، ئەنجامی ناوەندیی جیۆمەتری بەراورد بە `bitcode 0.6.9`: قەبارەی کۆدکردنی سەرەتایی 33.2% کەم بووەتەوە (`zlib` 13.4% و `zstd` 9.2% کەم بووەتەوە)، دیکۆدکردن 1.25x خێراترە، پەستاندنی دووەمی `zstd` 2.15x خێراترە؛ وردەکاریی تەواوی هەر دۆخێک لە کۆتایی دەقەکەدا لە بەشی «وردەکاریی هەڵسەنگاندنی کارایی»دا هاتووە.

![بەراوردی خێرایی سەرەلێکەوتن، دیکۆدکردن و پەستاندنی zstd لەسەر پلاتفۆرمە جیاوازەکان](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![بەراوردی قەبارەی کۆدکردن و قەبارەی پەستاندنی دووەم](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

ڕێژەی خێربوونی ناوەندی جیۆمەتری لەسەر هەردوو پلاتفۆرم (`bitcode / icode`؛ گەورەبوونی لە `1.00x` واتە `icode` خێراترە):

| پلاتفۆرم | سیریاڵکردن | دیزسیریاڵکردن | دیکۆدکردنی قەرزکراو | پەستاندنی zstd |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
