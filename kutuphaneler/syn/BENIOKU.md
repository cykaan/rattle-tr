# syn (3.0.10) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok.

Gerçek Rattle'da ölçüldü (23 Aralık 2026, sekizinci ölçüm): kütüphane derlenir (iç testi yok). `proc-macro` özelliği Rattle'da kapalı. Rust'ta iki biçim 73 gerçek dosyayı aynı çözümleyip aynı yazıyor.

Kanıtlanmadı: ham gösterici izleyen yerler var (`buffer.rs`'teki `Cursor`, `token.rs`'teki noktalama türleri); elle kanıt ister (24 Aralık 2026, yerel).
