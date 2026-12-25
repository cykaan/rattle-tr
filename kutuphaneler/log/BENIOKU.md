# log (0.4.35) — Rattle sürümü

`rust2rattle port --ozellikler std` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (26 Aralık 2026, yerel): derlenir, 21 testi geçer; `dyn` tip parametresi isteyen `test_foreign_impl` Rattle'da kapalı (`--test-ele`). Kaydedici tanımlama, düzey ve çağrı yeri ayrıca denendi.

**Kanıtlandı**: `.kanitli` hedefi, testleriyle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Rattle'da `static mut` kaydedici kilitli bir küreseldir; `max_level`'ın `transmute`'u düzeyleri tek tek eşleyen bir `match`'tir.
