# smallvec (1.16.7) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok. Değişiklik: `self as *mut _` hedefi `Self` yazıldı. Rust'ta 65 test iki yolda da geçiyor.

Gerçek Rattle'da ölçüldü (23 Aralık 2026, sekizinci ölçüm, derleyici 5398941b1): DERLENMİYOR: `SliceIndex` ile genel dizinleme (dalda çalışılıyor).
