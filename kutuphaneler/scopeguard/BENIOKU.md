# scopeguard (1.2.0) — Rattle sürümü

Rust'ta kod değişmedi. `rattle` özelliği açıkken:

- `ManuallyDrop` + `ptr::read` yerine değeri `Option` içinde tutan güvenli bir yuva (`Yuva`) kullanılır; yalnız
  `into_inner` ve `drop` ayrı yazıldı, alan erişimleri aynı. Asıl yol Rattle'ın kanıtlayıcısında elle kanıt istiyor.
- `unsafe impl Sync for ScopeGuard` kapalı (aynı sebep).
- Rattle'da panik programı bitirir ve yıkıcı çalıştırmaz (geri sarma yok); `std::thread::panicking()` hep `false`.
  Bu yüzden panikten sonra devam etmeyi sınayan iki test (`test_defer_success_2`, `test_defer_unwind_1`) kapalı.
  `defer_on_success!` normal çıkışta çalışır, `defer_on_unwind!` hiç çalışmaz — Rattle'ın panik modeliyle tutarlı.

Rust'ta `rattle` açıkken 6 testin hepsi, kapalıyken 8 testin hepsi geçiyor.
