استنادًا إلى أربع مجموعات بيانات من [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark)（`log` و`mesh` و`minecraft_savedata` و`mk48`، ويُرجع إلى [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench) للاطلاع على شيفرة التقييم）， وعلى منصتي Apple M2 Max وAMD EPYC، تُظهر النتائج المتوسط الهندسي للمقارنة مع `bitcode 0.6.9`: انخفاض حجم الترميز الأصلي بنسبة 33.2% (وانخفاضه بنسبة 13.4% مع `zlib` و9.2% مع `zstd`)، وتسارع فك التسلسل بمقدار 1.25x، وتسارع الضغط الثانوي باستخدام `zstd` بمقدار 2.15x. للاطلاع على التفاصيل الكاملة حسب كل سيناريو، يُرجع إلى «تفاصيل تقييم الأداء» في نهاية المستند.

![مقارنة سرعات التسلسل وفك التسلسل وضغط zstd عبر المنصات](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![مقارنة حجم الترميز وحجم الضغط الثانوي](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

نسب التسارع الهندسية المتوسطة على المنصتين (`bitcode / icode`، حيث تعني القيمة الأكبر من `1.00x` أن `icode` أسرع):

| المنصة | التسلسل | إلغاء التسلسل | فك الترميز بالاستعارة | ضغط zstd |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
