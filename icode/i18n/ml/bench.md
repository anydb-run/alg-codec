[rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark)-ലെ നാല് ഡാറ്റാസെറ്റുകൾ (`log`, `mesh`, `minecraft_savedata`, `mk48`; മൂല്യനിർണയ കോഡ് [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)-ൽ കാണാം) ഉപയോഗിച്ച്, Apple M2 Max, AMD EPYC എന്നീ രണ്ട് പ്ലാറ്റ്‌ഫോമുകളിൽ `bitcode 0.6.9`-നോട് താരതമ്യം ചെയ്ത ജ്യാമിതീയ ശരാശരി ഫലങ്ങൾ: മൂല എൻകോഡിങ് വലുപ്പം 33.2% കുറവ് (`zlib` 13.4% കുറവ്, `zstd` 9.2% കുറവ്), ഡീസീരിയലൈസേഷൻ 1.25x വേഗത, `zstd` രണ്ടാംഘട്ട കംപ്രഷൻ 2.15x വേഗത; പൂർണ്ണ സാഹചര്യ-വീക്ഷിത വിശദാംശങ്ങൾ ലേഖനാന്തത്തിലെ «പ്രകടന മൂല്യനിർണയ വിശദാംശങ്ങൾ» എന്ന ഭാഗത്ത് കാണുക.

![പല-പ്ലാറ്റ്‌ഫോം സീരിയലൈസേഷൻ, ഡീസീരിയലൈസേഷൻ, zstd കംപ്രഷൻ വേഗത താരതമ്യം](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![എൻകോഡ് വലുപ്പവും രണ്ടാംഘട്ട കംപ്രഷൻ വലുപ്പവും തമ്മിലുള്ള താരതമ്യം](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

രണ്ട് പ്ലാറ്റ്‌ഫോമുകളിലെയും ജ്യാമിതീയ ശരാശരി വേഗവർധന നിരക്കുകൾ (`bitcode / icode`; `1.00x`-ൽ കൂടുതലാണെങ്കിൽ `icode` ആണ് വേഗമേറിയത്):

| പ്ലാറ്റ്‌ഫോം | സീരിയലൈസേഷൻ | ഡീസീരിയലൈസേഷൻ | ബോറോഡ് ഡീകോഡിംഗ് | zstd കംപ്രഷൻ |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
