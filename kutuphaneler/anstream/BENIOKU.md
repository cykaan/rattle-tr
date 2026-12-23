# anstream (1.0.1) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok.

Gerçek Rattle derleyicisiyle ölçüldü (23 Aralık 2026, onuncu ölçüm, yerel): kütüphane derlenir; TESTİ DERLENMEZ: Rattle'da `Box<dyn Write>` ve `&mut dyn Write` akış olarak kullanılamıyor (`Stdout`, `Stderr`, `File`, `Vec<u8>` kullanılabilir). Kanıtlanmadı: ispatlayıcı denendi, açık kalan yerler var; `.kanitli` hedefi yok (23 Aralık 2026, yerel).
