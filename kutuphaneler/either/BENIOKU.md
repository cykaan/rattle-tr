# either (1.19.0) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel). Derlenir, 7 testi geçer.

**Kanıtlandı**: `.kanitli` hedefi, altındaki bütün crate'lerle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Aynı 7 test bu hedefle de geçer. `as_pin_ref`, `as_pin_mut` ve `Future` bu hedefte yoktur (`Pin`'i denetimsiz açarlar).
