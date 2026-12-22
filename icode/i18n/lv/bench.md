Pamatojoties uz četrām [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) datu kopām (`log`, `mesh`, `minecraft_savedata`, `mk48`; novērtēšanas kods pieejams [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)), šie ir ģeometriskie vidējie rezultāti salīdzinājumā ar `bitcode 0.6.9` abās platformās — Apple M2 Max un AMD EPYC: sākotnējā kodējuma apjoms samazināts par 33.2% (`zlib` — par 13.4%, `zstd` — par 9.2%), deserializācija paātrināta 1.25x, bet `zstd` sekundārā kompresija — 2.15x; pilns detalizēts sadalījums pa scenārijiem atrodams raksta beigās sadaļā «Veiktspējas novērtēšanas detaļas».

![Starpplatformu serializācijas, deserializācijas un zstd kompresijas ātruma salīdzinājums](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Kodēšanas apjoma un sekundārās kompresijas apjoma salīdzinājums](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Ģeometriskie vidējie paātrinājuma koeficienti abās platformās (`bitcode / icode`; vērtība virs `1.00x` nozīmē, ka `icode` ir ātrāks):

| Platforma | Serializācija | Deserializācija | Dekodēšana ar borrow | zstd kompresija |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
