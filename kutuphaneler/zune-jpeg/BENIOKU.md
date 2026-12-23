# zune-jpeg (0.4.21) — Rattle sürümü

`rust2rattle port --varsayilansiz --ozellikler std` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel): derlenir, 4 testi geçer. Vektörlü (`x86`, `neon`) yollar kapalı.

**Kanıtlandı**: `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir.

Lisans: `Cargo.toml` alanı: `MIT OR Apache-2.0 OR Zlib`.
