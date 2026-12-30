# http (1.6.0) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (25 Aralık 2026, yerel). Derlenir, 133 iç testi geçer (tip adının metnini karşılaştıran bir test Rattle'da kapalı); kanıtlı hedefin ayarıyla da 133'ü geçer.

**Kanıtlandı**: `.kanitli` hedefi, altındaki bütün crate'lerle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Bu hedefte `HeaderMap`'in değiştiren, boşaltan ve tüketen gezginleri ham gösterici yerine ayrı ayrı ödünç alınan dizilerle çalışır. Ek değer varsa gezgin başında onlar kadar yer ayrılır. Bir gezginin kalan sayısı (`size_hint`) asıl crate'ten daha kesin olabilir.

Crate'in dış testleri: Rust'ta 46 `HeaderMap` testi, 8 durum kodu testi ve rastgele işlem testi tam geçti. Rattle'da 48'i geçti, 2'si düştü (panik sonrası devam etmeyi ölçüyorlar; Rattle'da panik programı bitirir), derlenmeyen 4'ü çıkarıldı.

`.kanitli` hedefi dilimlidir (`sliced`), altındaki `bytes` ve `itoa` da: programın kararı `http`'nin yalnız ulaştığı kısmını sayar. Std'nin kanıtsız tür sorgularına inen `Extensions::insert`/`remove`, `from_maybe_shared` ve `Error::is`'e ulaşan bir program Bazel'de karar alamaz.
