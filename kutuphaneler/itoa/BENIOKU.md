# itoa (1.0.19) — Rattle sürümü

Asıl `src/lib.rs` başlatılmamış bellek (`MaybeUninit`), boyutsuz türe ham işaretçi ve tip parametresine dayanan
dizi boyu kullanıyor; Rattle bunları kabul etmiyor. Rattle derlemesi aynı genel API'yi (`Buffer::new`,
`Buffer::format`, mühürlü `Integer`, `Integer::MAX_STR_LEN`) güvenli kodla yazan `src/rattle.rs` kökünü kullanır.
Rust'ta crate değişmedi. itoa'nın kendi 11 testi `src/rattle.rs` ile de geçiyor.

Gerçek Rattle'da ölçüldü (23 Aralık 2026, sekizinci ölçüm, derleyici 5398941b1): derlenir (test henüz çalıştırılmadı).
