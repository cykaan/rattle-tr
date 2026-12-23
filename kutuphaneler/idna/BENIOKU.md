# idna (1.1.0) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok.

Gerçek Rattle derleyicisiyle ölçüldü (23 Aralık 2026, onuncu ölçüm, yerel): derlenir. Kendi testleri `tests/` klasöründe, Rattle'da koşmaz; asıl crate ile aynı 6 örnek ad Rattle'da aynı sonucu verdi. Kendi kodu ispatlayıcıdan geçer, ama `idna_adapter` ve `smallvec` henüz kanıtlanmadığı için `.kanitli` hedefi yok (23 Aralık 2026, yerel).
