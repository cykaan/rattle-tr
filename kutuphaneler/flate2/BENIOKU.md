# flate2 (1.1.11) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel): derlenir, 31 testi geçer (futures, quickcheck, rand isteyen test modülleri Rattle'da kapalı).

**Kanıtlandı**: `.kanitli` hedefi, altındaki bütün crate'lerle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir ve aynı 31 testi geçer. Bu hedefte ilk değersiz yere yazan işlevler (`compress_vec`, `decompress_vec`, `*_uninit`) yeri önce sıfırlar, yani asıldan yavaştır.
