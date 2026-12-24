# miniz_oxide (0.9.1) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel): derlenir, 29 testi geçer.

**Kanıtlandı**: `.kanitli` hedefi, altındaki bütün crate'lerle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir ve aynı 29 testi geçer. Bu hedefte `apply_match`'in hücre dilimi yerine ödünç alınan dilim ve sıra numarası vardır.
