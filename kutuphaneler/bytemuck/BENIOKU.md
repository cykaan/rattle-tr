# bytemuck (1.25.2) — Rattle sürümü

`rust2rattle port` çıktısı, varsayılan özelliklerle. **Bu, bytemuck'ın `unsafe` kodunun kanıtı değildir.** bytemuck bir tipin belleğini başka bir tip gibi
gösterir, bu Rattle'da elle kanıt ister. Rattle derlemesinde onun yerine aynı adlı işlevlerin güvenli karşılığı var
(`src/r2r_guvenli.rs`, `rust2rattle kural goruntu`).

Doğrulama (2 Ocak 2027, yerel, derleyici 5fd9d5792; Bazel'de denenmedi): kütüphane kanıtlı. Aynı üç deneme testi özgün bytemuck'ta ve Rattle'da
geçti. Crate'in `tests/` klasörü Rattle'da derlenmez.

Rattle'daki farklar:

- **Değerle çalışanlar her tipte çalışır:** `cast`, `pod_read_unaligned`, `zeroed`, `fill_zeroes`. Baytlar geçici bir `Vec`'ten geçer, özgünden yavaştır.
- **Başvuruyla çalışanlar yalnız aynı temel tip arasında:** `[u8]` ↔ `[[u8; 4]]`, `[[f32; 2]]` → `[f32]`. `cast_slice::<u32, u8>` ya da `bytes_of(&1u32)` **derlenmez**.
- `Pod`, `Zeroable` gibi trait'ler orada `unsafe` değil; kendi tipine uygulayan kod dönüşüm yöntemlerini de yazar. Türetmeler yok.
- `pod_align_to`, `TransparentWrapper`, işlemci vektörleri (`__m128`) ve ek özellikler (`extern_crate_alloc`, `must_cast`) yok.
