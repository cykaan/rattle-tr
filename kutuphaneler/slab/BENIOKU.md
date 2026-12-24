# slab (0.4.12) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel). Derlenir (kendi içinde testi yok).

**Kanıtlandı**: `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Bu hedefte `get_disjoint_mut` ve `get2_unchecked_mut` dilimi bölerek verir. `tests/slab.rs`'in 48 testinin 43'ü iki hedefte de geçer; kalan beşi panikten sonrasını, bellek sınırını ve `clone_from`'un ayırdığı yeri sınar.
