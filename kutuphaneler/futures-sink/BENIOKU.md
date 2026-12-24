# futures-sink (0.3.34) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (25 Aralık 2026, yerel). Derlenir; kendi testi yok.

**Kanıtlandı**: `.kanitli` hedefi, altındaki bütün crate'lerle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Bu hedefte `Pin` dilin güvenli yoluyla açılır; bu yüzden `Vec<T>` ve `VecDeque<T>` için `Sink`, `T: Unpin` ister.
