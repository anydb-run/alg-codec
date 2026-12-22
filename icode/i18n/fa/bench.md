بر پایهٔ چهار مجموعه‌دادهٔ [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`، `mesh`، `minecraft_savedata` و `mk48`؛ کد ارزیابی را در [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench) ببینید)، میانگین هندسی نتایج مقایسه با `bitcode 0.6.9` بر روی دو پلتفرم Apple M2 Max و AMD EPYC: حجم کدگذاری اولیه 33.2% کاهش یافته است (`zlib` 13.4% و `zstd` 9.2% کاهش)، سرعت بازکدگذاری 1.25 برابر افزایش یافته و فشرده‌سازی دوم با `zstd` نیز 2.15 برابر سریع‌تر شده است. جزئیات کامل هر سناریو را در بخش «جزئیات ارزیابی عملکرد» در پایان متن ببینید.

![مقایسهٔ سرعت کدگذاری، بازکدگذاری و فشرده‌سازی zstd در پلتفرم‌های مختلف](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![مقایسهٔ حجم کدگذاری و حجم فشرده‌سازی ثانویه](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

نسبت شتاب میانگین هندسی دو پلتفرم (`bitcode / icode`؛ مقادیر بزرگ‌تر از `1.00x` نشان‌دهندهٔ سرعت بیشتر `icode` است):

| پلتفرم | کدگذاری | بازکدگذاری | بازکدگذاری امانتی | فشرده‌سازی zstd |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
