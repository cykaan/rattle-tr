# chacha20 (0.10.2) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok. `port --ozellikler rng --varsayilansiz` ile taşındı (rand'ın kullandığı biçim: `cipher`'sız). Rattle'da yazılım yolu seçili (`chacha20_backend = "soft"`; SSE2/AVX2/NEON kolları kapalı); `cfg_if!` düz `cfg` öğelerine açıldı. Rust'ta bilinen-yanıt (KAT) testleri dahil 27 test yazılım yolunda da geçiyor.

Rattle'da derleme yeni mantıkla derlenmiş derleyiciyi bekliyor.
