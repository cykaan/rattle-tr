# simd-adler32 (0.3.10) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (23 Aralık 2026, yerel): derlenir, 7 testi geçer. Vektörlü (SIMD) yollar Rattle'da kapalı, düz yol kullanılır.

**Kanıtlandı**: `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir.
