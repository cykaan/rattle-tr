# percent-encoding (2.3.2) — Rattle sürümü

Rust'ta kod değişmedi. `rattle` özelliği açıkken:

- ASCII baytlardan metin `from_utf8_unchecked` yerine denetimli `from_utf8` ile yapılır (sonuç aynı; denetimsiz yol
  Rattle'ın kanıtlayıcısında elle kanıt istiyor).
- `decode_utf8` geçerli UTF-8 baytları yeniden kullanmak yerine bir kopya döndürür (asıl yol `*const [u8]` ham
  işaretçisi kullanıyor; Rattle'da boyutsuz türe ham işaretçi yok).
- `CONTROLS` denetimi `mem::transmute` işaretçisi yerine derleme anında `assert!` ile yapılır.
- Bir testte `Cow::Borrowed(b"..")` dizi yerine dilimle yazıldı (aynı anlam).

Rust'ta 18 iç testi iki yolda da geçiyor.

Gerçek Rattle'da ölçüldü (23 Aralık 2026, sekizinci ölçüm, derleyici 5398941b1): kütüphane derlenir; testleri henüz derlenmiyor.
