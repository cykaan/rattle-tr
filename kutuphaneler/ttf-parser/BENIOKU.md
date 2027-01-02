# ttf-parser (0.25.1) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, özgününde de `unsafe` yok. Hiçbir parçası kapalı değil.

Doğrulama (2 Ocak 2027, yerel, derleyici 5fd9d5792; Bazel'de denenmedi): 

- Kütüphane ve 37 iç testi kanıtlı, testler Rattle'da geçiyor.
- `tests/`'teki 149 test Rattle yazımı Rust'ta açılarak geçti.
- İki yazı tipinin bütün çizgileri, genişlikleri ve karakter eşlemesi Rattle'da özgünle aynı.

Rattle'daki fark: `FromData::SIZE` sabiti yerine aynı değeri veren bir işlev var (`rust2rattle kural olcu`), çünkü Rattle'da bir sabit tip
parametresine bağlı olamaz. `FromData`'yı dışarıdan uygulayan kod da onu yazar.
