# rand_chacha (Rattle için karşılık)

crates.io'daki [rand_chacha 0.10.1](https://github.com/rust-random/rand)'in kopyası; lisansı değişmedi
(MIT ya da Apache-2.0). ChaCha tabanlı rastgele sayı üreteci.

Tek fark `src/guts.rs`'te: ChaCha çekirdeğinin üç yardımcı fonksiyonu (`add_pos`, `d0123`,
`refill_wide_impl`) `Mach: Machine` üzerinden genel değil, [ppv-lite86](../ppv-lite86)'nın taşınabilir arka
ucuna (`GenericMachine`) bağlı. Sebep: Rattle bir ilişkili tipe (`Mach::u64x2`) iki ayrı üst trait yoluyla
ulaşmayı henüz desteklemiyor ("two routes to one impl or associated type"). Rattle'da zaten tek arka uç var,
yani davranış aynı.

Doğrulama: Rattle'da derleniyor ve kendi 13 testi (bilinen sonuç vektörleri dahil) Rattle'da geçiyor; Rust'ta
da geçiyor. Kanıtlı derleme henüz yok (bkz. ppv-lite86).

Gerçek Rattle'da ölçüldü (23 Aralık 2026, sekizinci ölçüm, derleyici 5398941b1): DERLENMİYOR: güncel derleyicide `guts.rs`'te iki yoldan gelen trait.
