# shlex (2.0.1) — Rattle sürümü

`rattle` özelliği açıkken UTF-8 dönüşümleri `from_utf8_unchecked` yerine denetimli `from_utf8` ile yapılır (girdi
zaten geçerli UTF-8, sonuç aynı; denetimsiz yol Rattle'ın kanıtlayıcısında elle kanıt istiyor). `Quoter::join`
Rattle std'ye eklenen `Cow` dilimleri için `join` ile çalışır. Rust'ta kod değişmedi; 7 iç testi iki yolda da geçiyor.
