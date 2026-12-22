[rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) पर आधारित चार डेटासेट समूहों (`log`, `mesh`, `minecraft_savedata`, `mk48`; मूल्यांकन कोड [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench) में देखें) के लिए Apple M2 Max और AMD EPYC दोनों प्लेटफ़ॉर्म पर `bitcode 0.6.9` की तुलना में ज्यामितीय औसत परिणाम: मूल एन्कोडिंग आकार में 33.2% कमी (`zlib` में 13.4%, `zstd` में 9.2%), डीसीरियलाइज़ेशन में 1.25x गतिवृद्धि, `zstd` द्वितीयक कंप्रेशन में 2.15x गतिवृद्धि; समपूर्ण परिदृश्य-वार विवरण लेख अंत में «प्रदर्शन मूल्यांकन विवरण» में देखें।

![क्रॉस-प्लेटफ़ॉर्म सीरियलाइज़ेशन, डीसीरियलाइज़ेशन और zstd कंप्रेशन गति की तुलना](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![एन्कोडेड आकार और द्वितीयक संपीडन आकार की तुलना](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

दोनों प्लेटफ़ॉर्म पर ज्यामितीय माध्यन गति अनुपात (`bitcode / icode`, `1.00x` से अधिक का अर्थ है कि `icode` तेज़ है):

| प्लेटफ़ॉर्म | सीरियलाइज़ेशन | डीसीरियलाइज़ेशन | लोन डिकोडिंग | zstd संपीडन |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
