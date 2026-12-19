# indexmap (Rattle için küçük karşılık)

Asıl [indexmap](https://github.com/indexmap-rs/indexmap) hashbrown'ın ham tablosu üzerine kurulu; Rattle
onu derleyemiyor. Bu klasör aynı adla, sık kullanılan arayüzün sıfırdan yazılmış küçük bir karşılığı:
kayıtlar yan yana `Vec`'lerde, yerleri anahtarın özetine göre std `HashMap`'te. `unsafe` yok
(`#![forbid(unsafe_code)]`).

Var olanlar: `IndexMap` (ekleme, `entry`, `get*`, `get_index*`, `swap_remove*`, `shift_remove*`, `pop`,
`retain`, `swap_indices`, yineleyiciler, `Index<usize>`/`Index<&Q>`) ve `IndexSet` (aynıları, `as_slice`,
`is_disjoint`/`is_subset`/`is_superset`). Sıralama, aralık ve `serde` desteği yok.

Sürüm 2.99.0: Cargo'da `[patch.crates-io]` ile verildiğinde `indexmap = "2.x"` isteyen her crate bunu
alsın diye.

Doğrulama: pathfinding'in 361 testi bununla geçiyor (asıl indexmap yerine).

Lisans: MIT ya da Apache-2.0 (LICENSE-MIT, LICENSE-APACHE). Kod asıl indexmap'ten kopyalanmadı; yalnız arayüzü (ad ve imzalar) onunkiyle aynı.
