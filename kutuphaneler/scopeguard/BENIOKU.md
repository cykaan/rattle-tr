# scopeguard (1.2.0) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel). Derlenir, 6 testi geçer.

**Kanıtlandı**: `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Bu hedefte `ScopeGuard` ancak kapanışı da `Sync` ise `Sync`'tir.
