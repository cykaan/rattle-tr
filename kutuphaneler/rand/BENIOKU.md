# rand (0.10.5) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok. Bağımlılıklar Rattle sürümleriyle: `../chacha20` (yazılım yolu), `../getrandom` (Rattle std'nin `getrandom(2)`'si), `../rand_core`. Rattle'da olmayan test bağımlılıklarını (postcard, rand_pcg, rayon, serde_json) kullanan 16 test modülü Rattle derlemesinde kapalı. Rust'ta kütüphane testleri: ok. 105 passed; 0 failed; 0 (asıl), rattle özelliğiyle: test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured;.

Rattle'da derleme yeni mantıkla derlenmiş derleyiciyi bekliyor.
