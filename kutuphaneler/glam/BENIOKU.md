# glam (Rattle için skaler kopya)

[glam 0.33.12](https://github.com/bitshifter/glam-rs)'ın kopyası; lisansı değişmedi (MIT ya da Apache 2.0, bkz. `LICENSE-*`).

Farkı: yalnız `f32` türleri ve SIMD'siz skaler kod kaldı (`scalar-math` varsayılan). SSE2, NEON, WASM, `core::simd`, `f64` ve tam sayı türleri silindi: 228 bin satırdan 28,6 bin satıra indi. Rattle'a taşımanın ilk adımı budur; Rattle'da derlenip sözleşmeleri eklenince paket deposuna girecek.

Doğrulama: Rustreal'in `rr-anim`, `rr-play` ve `rr-nav` testleri (177 test) bu kopyayla da asıl glam ile de geçiyor.

Not: `Cargo.toml`'daki `f64`, tam sayı türleri ve SIMD özellikleri artık çalışmaz; dosyaları silindi.

Rattle: `rattle` özelliğinde `Affine2`, `Affine3` ve `Affine3A`'nın ham işaretçili `Deref`/`DerefMut`'ı kapalı (`x_axis` gibi kısayollar yerine `matrix2`/`matrix3`/`translation` alanları); vektör ve matrislerin `AsRef<[f32; N]>`/`AsMut<[f32; N]>`'si de (15 tane, aynı ham işaretçi dönüşümü; yerine `to_array()`). Böylece kanıtlı derleme elle kanıt istemiyor.
