Na podstawie czterech zestawów danych z [rust_serialization_benchmark](https://github.com/djkoloski/rust_serialization_benchmark) (`log`, `mesh`, `minecraft_savedata`, `mk48`; kod testowy: [icode_bench](https://atomgit.com/anydb/alg-codec/tree/main/icode_bench)) uzyskano średnie geometryczne wyników porównawczych z `bitcode 0.6.9` na platformach Apple M2 Max i AMD EPYC: rozmiar oryginalnego kodowania zmniejszył się o 33,2% (`zlib` o 13,4%, `zstd` o 9,2%), deserializacja przyspieszona 1,25-krotnie, ponowna kompresja `zstd` przyspieszona 2,15-krotnie. Pełne szczegóły poszczególnych scenariuszy w sekcji „Szczegóły testów wydajności" na końcu dokumentu.

![Porównanie prędkości serializacji, deserializacji i kompresji zstd na różnych platformach](https://x-0.kdns.fr/_HzA_3SDXkCmo2iYVX_q_OiBzm4fO-yg-Th5AUQfGHU)

![Porównanie rozmiaru kodowania i rozmiaru po ponownej kompresji](https://x-0.kdns.fr/xRaFJZROtt5qwj3Pprayl1um9Fc2f3rRx3X9b5PfLKM)

Średnie geometryczne współczynniki przyspieszenia na obu platformach (`bitcode / icode`; wartość większa niż `1.00x` oznacza, że `icode` jest szybszy):

| Platforma | Serializacja | Deserializacja | Dekodowanie z użyciem referencji | Kompresja zstd |
| --- | ---: | ---: | ---: | ---: |
| Apple M2 Max (`darwin · aarch64 · NEON`) | 1,13x | 1,35x | 1,14x | 2,12x |
| AMD EPYC (`linux · x86_64 · AVX2`) | 0,87x | 1,17x | 1,02x | 2,19x |
