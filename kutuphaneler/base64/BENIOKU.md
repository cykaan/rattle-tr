# base64 (0.23.1) — Rattle sürümü

`rust2rattle port` çıktısı; kütüphane kodu değişmedi.

- `simd-unsafe` özelliği (varsayılanda açık) Rattle derlemesinde açılmaz: yalnız AVX2/NEON işlemci komutlarıyla
  yazılmış `engine::simd` modülünü açıyor; Rattle bu komutları vermiyor. Rattle'da `GeneralPurpose` motoru
  çalışır (çıktısı aynı; SIMD yalnız hız içindi).
- Rattle'da olmayan test bağımlılıklarını (`rand`, `rstest` …) kullanan 9 test modülü Rattle derlemesinde kapalı
  (`cfg(all(test, not(feature = "rattle")))`). Rust'ta hepsi çalışır.

Köprü yok. Rust'ta 246 kütüphane testi geçiyor; Rattle'ın göreceği özelliklerle (`std`, `rattle`, SIMD kapalı)
kalan 19 test geçiyor. Rattle'da derleme yeni mantıkla derlenmiş derleyiciyi bekliyor.
