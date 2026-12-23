# unicode-bidi (0.3.18) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok.

Gerçek Rattle derleyicisiyle ölçüldü (23 Aralık 2026, onuncu ölçüm, yerel): kısmi taşıma (`--kismi`): `bidi_class` ve sınıf tabloları derlenir, `str`/`[u16]`'ya genel `TextSource` yolu kapalı; testi derlenmez. idna'nın gerektirdiği kısım budur. Kanıtı (`.kanitli`) henüz denenmedi.
