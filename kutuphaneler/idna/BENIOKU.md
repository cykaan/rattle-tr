# idna (1.1.0) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel): derlenir. Kendi testleri `tests/` klasöründe, Rattle'da koşmaz; asıl crate ile aynı 6 örnek ad Rattle'da aynı sonucu verdi. **Kanıtlandı**: `.kanitli` hedefi, altındaki bütün crate'lerle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir.
