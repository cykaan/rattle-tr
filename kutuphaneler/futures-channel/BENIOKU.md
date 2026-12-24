# futures-channel (0.3.34) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (25 Aralık 2026, yerel). Derlenir, 1 iç testi geçer.

**Kanıtlandı**: `.kanitli` hedefi, altındaki bütün crate'lerle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Bu hedefte `Pin` dilin güvenli yoluyla açılır, elle kurulmuş deneme kilidinin ve kilitsiz kuyruğun yerine std `Mutex`'i kullanılır. futures'ın kendi 48 testi (çok iş parçacıklı olanlar dahil) kanıtlı hedefin ayarıyla Rust'ta geçti; Rattle'da koşmadı.
