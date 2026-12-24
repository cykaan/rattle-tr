# lazy_static (1.5.1) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel). Derlenir (kendi içinde testi yok).

**Kanıtlandı**: `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Bu hedefte değer std'nin `OnceLock`'unda durur, yani tür `Sync`'in yanında `Send` de olmalıdır. `tests/test.rs`'in 9 testi kanıtlı hedefle Rattle'da geçti.
