# percent-encoding (2.3.2) — Rattle sürümü

`rattle` özelliği açıkken `percent_decode(..).decode_utf8()` geçerli UTF-8 baytları yeniden kullanmak yerine bir
kopya döndürür: asıl kod bunu `*const [u8]` ham işaretçisi ve `from_utf8_unchecked` ile yapıyor, Rattle'da boyutsuz
türe ham işaretçi yok. Sonuç aynı. Rust'ta kod değişmedi.
