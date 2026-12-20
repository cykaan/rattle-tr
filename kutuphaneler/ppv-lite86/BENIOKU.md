# ppv-lite86 (Rattle için karşılık)

crates.io'daki [ppv-lite86 0.2.21](https://github.com/cryptocorrosion/cryptocorrosion)'in kopyası; lisansı
değişmedi (MIT ya da Apache-2.0). rand_chacha'nın ChaCha çekirdeği bunun üstünde çalışır.

Asıl sürüm iki şeye dayanıyor ve ikisi de Rattle'da yok: `union` ve zerocopy kütüphanesi. Bu kopyada:

- **x86_64 SIMD arka ucu çıkarıldı.** Her yerde taşınabilir `generic` arka uç kullanılır; asıl sürümün
  `no_simd` özelliğiyle aynı yol. Hız düşer, sonuç değişmez.
- **`vec128_storage` artık `union` değil.** Aynı 16 baytın `[u32; 4]` görünümünü tutar; `[u64; 2]` görünümü
  aynı baytlardan, platformun bayt sırasıyla hesaplanır (union okumasıyla aynı sonuç).
- **zerocopy yok.** `read_from_bytes`/`write_to` yerine aynı işi yapan küçük fonksiyonlar var; asıl sürüm gibi
  uzunluk 16 değilse paniğe düşer.

Doğrulama: Rattle'da derleniyor, kendi 2 testi geçiyor; rand_chacha'nın 13 testi de bunun üstünde Rattle'da
geçiyor. Kanıtlı derleme henüz yok: `Machine` trait'inin kendine dönen sınırı (`type u32x4: u32x4<Self>`)
Rattle'ın kanıtlayıcısında desteklenmiyor. Ayrıca `dispatch!` makroları gövdeyi somut tiplere bağlar
(`machine_types` modülü), çünkü Rattle aynı ilişkili tipe iki üst trait yoluyla ulaşmayı henüz desteklemiyor.
