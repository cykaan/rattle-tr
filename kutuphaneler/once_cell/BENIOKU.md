# once_cell (1.21.4) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel). Derlenir, 2 iç testi geçer (`static mut` kullananlar ve panikten sonrasını sınayanlar Rattle'da kapalı).

**Kanıtlandı**: `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Bu hedefte ham hücrelerin ve bekleme kuyruğunun yerini std'nin `OnceCell`, `OnceLock` ve `Mutex`'i alır: davranış aynı, ama türlerin boyu büyür (iç test `test_size` bu yüzden orada düşer), `OnceRef` ve `OnceBox`'ın `Debug` çıktısı adres yerine `set`/`unset` der, `Lazy`'nin `Default`'u `T: 'static` ister. Crate'in `tests/` klasöründen 64 test kanıtlı hedefle Rattle'da da geçti (1000 iş parçacıklı sınama dahil).
