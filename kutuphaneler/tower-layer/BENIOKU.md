# tower-layer (0.3.3) — Rattle sürümü

`rust2rattle port` çıktısı; elle yazılmış satır yok, köprü yok, `unsafe` yok.

Doğrulama (30 Aralık 2026, yerel, derleyici ccba7e7df): kütüphane Rattle'da kanıtlı. İkisini birlikte kullanan küçük bir
program da (`tower-layer` ile sarılmış bir `tower-service`) testiyle kanıtlandı. Bazel'de denenmedi.

Bir fark var: `LayerFn`'in `Debug` çıktısı kapanışın tip adı yerine `F` yazar. O metni karşılaştıran tek test Rattle'da kapalı, Rust'ta geçiyor. Belge örnekleri `tower`'ın kendisini istediğinden tek başına derlenmiyor, burada koşulmadı.
