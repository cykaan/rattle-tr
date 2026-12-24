# url (2.5.9) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel): derlenir, 1 testi geçer. `url[..]` Rattle'da yazılamaz (`Index` metin döndüremez), `as_str()` ve parça yöntemleri kullanılır.

**Kanıtlandı**: `.kanitli` hedefi, altındaki bütün crate'lerle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Kanıtlı zincir 23 örnek adreste (uluslararası adlar, IPv4 ve IPv6, bozuk ve çok uzun adresler) asıl crate ile aynı sonucu verdi.
