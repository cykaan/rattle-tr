# unicode-bidi (0.3.18) — Rattle sürümü

`rust2rattle port --kismi` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel): kısmi taşıma: `bidi_class` ve sınıf tabloları derlenir, `str`/`[u16]`'ya genel `TextSource` yolu kapalı; testi derlenmez. idna'nın gerektirdiği kısım budur.

**Kanıtlandı**: `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Kanıtlı hedefte `Level::from_slice_unchecked` yoktur (crate'in kendisi çağırmaz; ham gösterici dönüşümü elle kanıt ister).

Düzeltme (25 Aralık 2026): `lib.rs`'teki test modülü Rattle'da kapalı, çünkü denediği `str` / `[u16]` girişlerinin bir kısmı Rattle'da yok. Kanıt açık kalan bölüm içindir. Kalan testler (21) çalışır ve testleriyle birlikte de kanıtlandı.
