На основі [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) — чотири набори даних (`log`, `mesh`, `minecraft_savedata`, `mk48`; код оцінювання див. у [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)); на двох платформах — Apple M2 Max та AMD EPYC — геометричне середнє результатів порівняння з `bitcode 0.6.9`: обсяг первинного коду зменшено на 33,2% (`zlib` — на 13,4%, `zstd` — на 9,2%), швидкість десеріалізації зросла в 1,25 раза, вторинне стиснення `zstd` — у 2,15 раза. Повна деталізація за сценаріями наведена наприкінці у розділі «Деталі оцінки продуктивності».

![Порівняння швидкості кросплатформної серіалізації, десеріалізації та стиснення zstd](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Порівняння обсягу коду після серіалізації та вторинного стиснення](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Геометричне середнє коефіцієнтів прискорення на двох платформах (`bitcode / icode`; значення більше за `1.00x` означають, що `icode` працює швидше):

| Платформа | Серіалізація | Десеріалізація | Декодування з позиченням | Стиснення zstd |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
