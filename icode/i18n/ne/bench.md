[rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) मा आधारित चारवटा डेटासेट (`log`、`mesh`、`minecraft_savedata`、`mk48`，मूल्याङ्कन कोड [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench) मा हेर्नुहोस्) को आधारमा Apple M2 Max र AMD EPYC दुवै प्लेटफर्ममा `bitcode 0.6.9` सँग तुलनात्मक ज्यामितीय औसत परिणाम: मूल एन्कोडिङ आकार 33.2% घट्यो (`zlib` 13.4% घटायो, `zstd` 9.2% घटायो), डि-सिरियलाइजेसन 1.25x तीव्र भयो, `zstd` दोस्रो चरणको कम्प्रेसन 2.15x तीव्र भयो, विस्तृत परिदृश्य-निम्न विवरण लेखको अन्त्यमा「प्रदर्शन मूल्याङ्कन विस्तृत विवरण」मा हेर्नुहोस्।

![प्लेटफर्म-पार सिरियलाइजेसन, डि-सिरियलाइजेसन र zstd कम्प्रेसन गति तुलना](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![एन्कोडिङ आकार र द्वितीय कम्प्रेसन आकार तुलना](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

द्वि-प्लेटफर्म ज्यामितीय औसत गति-वृद्धि अनुपात (`bitcode / icode`, `1.00x` भन्दा बढी भएमा `icode` छिटो छ):

| प्लेटफर्म | सेरियलाइजेसन | डिसेरियलाइजेसन | बोर-डिकोडिङ | zstd कम्प्रेसन |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
