[rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) proiektuko lau datu-multzoetan oinarrituta (`log`, `mesh`, `minecraft_savedata` eta `mk48`; ebaluazio-kodea [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench) atalean dago), Apple M2 Max eta AMD EPYC bi plataformetan `bitcode 0.6.9` bertsioarekin alderatutako batezbesteko geometrikoaren emaitzak: jatorrizko kodearen bolumena %33,2 murriztu da (`zlib`-ek %13,4 murriztu du, eta `zstd`-k %9,2), desserializazioa 1,25 aldiz azeleratu da, eta `zstd`-ren bigarren konpresioa 2,15 aldiz. Eszena bakoitzaren xehetasun osoak testuaren amaierako «Errendimendu-ebaluazioaren xehetasunak» atalean aurki daitezke.

![Plataforma anitzetako serializazioaren, desserializazioaren eta zstd konpresio-abiaduren alderaketa](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Kodearen bolumenaren eta bigarren mailako konpresioaren bolumenaren alderaketa](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Bi plataformetako batezbesteko geometrikoaren azelerazio-erlazioak (`bitcode / icode`; `1.00x`-etik handiagoak diren balioek `icode` azkarragoa dela adierazten dute):

| Plataforma | Serializazioa | Desserializazioa | Deskodeatzea maileguan | zstd konpresioa |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1,13x | 1,35x | 1,14x | 2,12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0,87x | 1,17x | 1,02x | 2,19x |
