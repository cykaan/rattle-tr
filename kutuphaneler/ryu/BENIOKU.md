# ryu (1.0.24) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok. Hiçbir parçası kapalı değil (`small` özelliği kapalı hâliyle).

Doğrulama (2 Ocak 2027, yerel, derleyici 5fd9d5792; Bazel'de denenmedi): kütüphane kanıtlı.

- `tests/` ve belge örnekleri (50 test) Rust'ta geçiyor; `tests/` klasörü Rattle'da derlenmiyor.
- 300.000 `f64` ve 300.000 `f32` (NaN ve sonsuz dahil) Rattle'da yazıldı, metin özgün sürümünkiyle aynı.

Rattle'daki fark: rakamları ham adrese yazan işlevler bir dilim ve içindeki yeri alır (`rust2rattle kural imlec`). Dışarıya açık iki işlevin imzası
bu yüzden başka: `raw::format64(f, tampon, yer)` ve `raw::format32`. `Buffer` aynı kalır, ama orada sıfırla başlar.
