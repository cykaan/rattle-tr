# pin-project-lite (0.2.19) — Rattle sürümü

`rust2rattle port` çıktısı; elle yazılmış satır yok, köprü yok.

Asıl kütüphane tek bir makrodur (`pin_project!`) ve sabitlenmiş bir değerin alanlarına `unsafe` ile iner. Rattle'da sabitleme
dilin parçası olduğundan makronun Rattle ikizi aynı şeyi `unsafe`'siz yazar (`rust2rattle kural pinmakro`): `#[pin]` alan dilin
`pin` alanı olur, `project` ve `project_ref` bir kalıpla açılır. Makroyu çağıran kod değişmez; Rust'ta özgün makro durur.

Doğrulama: kütüphane ve makroyu kullanan sınamaları Rattle'da kanıtlı. Aynı 8 sınama Rust'ta özgün makroyla, Rattle'da
ikizle geçiyor (özgün `tests/`'ten seçildi: projeksiyonlar, düşme sırası, `PinnedDrop`, `Unpin`).

Bilinen sınırlar:

- **`enum` üzerinde `project_replace` `unsafe` kalır.** Varyant değişebildiği için güvenli yazılamıyor. Derlenir ve çalışır;
  kanıtı, onu kullanan crate'in kendisi vermelidir. Yapılardaki (`struct`) `project_replace` güvenlidir.
- **`Unpin`:** Rust'takiyle aynı alanlara bakar. Tek ayrık durum: aynı tipin iki ayrı yaşam süreli hâli iki `#[pin]` alanda durursa
  (`#[pin] x: &'a mut T, #[pin] y: &'b mut T`) derleyici reddeder. Taranan 982 kullanımda böylesi yoktu.
