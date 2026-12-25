# anstream (1.0.1) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel). Kütüphane derlenir; TESTİ DERLENMEZ: Rattle'da `Box<dyn Write>` ve `&mut dyn Write` akış olarak kullanılamıyor (`Stdout`, `Stderr`, `File`, `Vec<u8>` kullanılabilir).

**Kanıtlandı**: `.kanitli` hedefi, altındaki bütün crate'lerle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir.

Düzeltme (25 Aralık 2026): `dyn Write` türlerini deneyen test satırları Rattle'da kapalı (o uygulamalar kapalı); kalan test çalışır ve testiyle birlikte de kanıtlandı.
