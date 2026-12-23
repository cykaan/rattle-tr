# crossbeam-utils (0.8.23) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok.

Gerçek Rattle derleyicisiyle ölçüldü (23 Aralık 2026, onuncu ölçüm, yerel): derlenir, 1 testi geçer. `AtomicCell`'in iyimser okuması Rattle'da kapalı (`read_volatile` yok), kilitli yol kullanılır. Kanıtlanmadı: ispatlayıcı denendi, açık kalan yerler var; `.kanitli` hedefi yok (23 Aralık 2026, yerel).
