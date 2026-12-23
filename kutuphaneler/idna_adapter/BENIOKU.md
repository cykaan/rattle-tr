# idna_adapter (1.1.0) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok.

Gerçek Rattle derleyicisiyle ölçüldü (23 Aralık 2026, onuncu ölçüm, yerel): derlenir (testi yok). Bilerek 1.1.0: unicode-rs tabanlı; 1.2 ICU4X ister, onun crate'leri kayıtta yok. Kendi kodu ispatlayıcıdan geçer, ama `idna_mapping` henüz kanıtlanmadığı için `.kanitli` hedefi yok (23 Aralık 2026, yerel).
