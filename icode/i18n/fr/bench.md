Sur la base des quatre jeux de données de [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata`, `mk48` ; le code d'évaluation se trouve dans [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)), les résultats de la moyenne géométrique sur les deux plateformes Apple M2 Max et AMD EPYC, en comparaison avec `bitcode 0.6.9` : volume de codage brut réduit de 33,2 % (`zlib` : réduction de 13,4 %, `zstd` : réduction de 9,2 %), désérialisation accélérée de 1,25x, compression secondaire `zstd` accélérée de 2,15x. Pour le détail par scénario, se reporter à « Détails de l'évaluation des performances » en fin de document.

![Comparaison des vitesses de sérialisation, de désérialisation et de compression zstd inter-plateformes](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Comparaison du volume de codage et du volume après compression secondaire](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Ratio d'accélération moyen géométrique sur les deux plateformes (`bitcode / icode` ; une valeur supérieure à `1.00x` indique qu'`icode` est plus rapide) :

| Plateforme | Sérialisation | Désérialisation | Décodage par emprunt | Compression zstd |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1,13x | 1,35x | 1,14x | 2,12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0,87x | 1,17x | 1,02x | 2,19x |
