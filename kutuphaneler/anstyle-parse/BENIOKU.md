# anstyle-parse (1.0.1) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel): derlenir, 2 testi geçer.

**Kanıtlandı**: `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. `osc_dispatch`'in dilim dizisi Rattle'da ilk değersiz değil, boş dilimlerle başlar.
