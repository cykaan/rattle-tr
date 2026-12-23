# url (2.5.9) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok.

Gerçek Rattle derleyicisiyle ölçüldü (23 Aralık 2026, onuncu ölçüm, yerel): derlenir, 1 testi geçer; ayrıca 8 örnek adres asıl crate ile aynı sonucu verdi. `url[..]` Rattle'da yazılamaz (`Index` metin döndüremez), `as_str()` ve parça yöntemleri kullanılır. Kendi kodu ispatlayıcıdan geçer, ama `idna` henüz kanıtlanmadığı için `.kanitli` hedefi yok (23 Aralık 2026, yerel).
