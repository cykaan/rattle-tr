# siphasher (1.0.6) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok. Hiçbir parçası kapalı değil, yalnız `serde` özelliği açılmadı.

Doğrulama (2 Ocak 2027, yerel, derleyici 5fd9d5792; Bazel'de denenmedi): kütüphane ve testleri kanıtlı, varsayılan özelliklerle derlenen 13 test
Rattle'da geçiyor.

Rattle'daki fark: 8 baytlık sayı `copy_nonoverlapping` yerine denetimli `from_ne_bytes` ile okunur (`rust2rattle kural imlec`), sonra crate'te ham
işlem kalmadığı için `unsafe` de kalkar (`kural gereksiz`). `Hash128` karşılaştırmasının süresi orada sabit olmayabilir: Rattle'da `read_volatile` yok.
