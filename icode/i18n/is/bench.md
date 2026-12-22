Miðað við fjögur gagnasafn úr [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata` og `mk48`; matskóðun er í [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)), voru rúðar meðaltöl rekin á tveimur vettvöngum, Apple M2 Max og AMD EPYC, í samanburði við `bitcode 0.6.9`: upphafleg kóðastærð minnkaði um 33,2% (`zlib` minnkaði um 13,4% og `zstd` um 9,2%), afturröðun varð 1,25x hraðari og `zstd`-sekundærþjöppun varð 2,15x hraðari. Ítarlegar upplýsingar um hvert tilvik má finna í „Ítarlegu afstakamati“ í lok textans.

![Samanburður á hraða röðunar, afturröðunar og zstd-þjöppunar á mismunandi vettvöngum](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Samanburður á stærð rafbókunar og stærð eftir annarri þjöppun](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Rúmfræðileg meðaltalshraðaukning á báðum vettvöngum (`bitcode / icode`; virði yfir `1.00x` merkir að `icode` er hraðara):

| Vettvangur | Rafbókun | Afturráðning | Ráðning með vísbendingum | zstd-þjöppun |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1.13x | 1.35x | 1.14x | 2.12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0.87x | 1.17x | 1.02x | 2.19x |
