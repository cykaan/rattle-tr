# pin-project-lite (0.2.19) — Rattle sürümü

`rust2rattle port` çıktısı; elle yazılmış satır yok, köprü yok.

Asıl kütüphane tek bir makrodur (`pin_project!`) ve sabitlenmiş bir değerin alanlarına `unsafe` ile iner. Rattle'da sabitleme
dilin parçası olduğundan makronun Rattle ikizi aynı şeyi `unsafe`'siz yazar (`rust2rattle kural pinmakro`): `#[pin]` alan dilin
`pin` alanı olur, `project` ve `project_ref` bir kalıpla açılır. Makroyu çağıran kod değişmez; Rust'ta özgün makro durur.

Doğrulama: kütüphane ve makroyu kullanan sınamaları Rattle'da kanıtlı. Aynı 7 sınama Rust'ta özgün makroyla, Rattle'da
ikizle geçiyor (özgün `tests/`'ten seçildi: projeksiyonlar, düşme sırası, `PinnedDrop`, `Unpin`).

Bilinen sınırlar:

- **`enum` üzerinde `project_replace` `unsafe` kalır.** Varyant değişebildiği için güvenli yazılamıyor. Derlenir ve çalışır;
  kanıtı, onu kullanan crate'in kendisi vermelidir. Yapılardaki (`struct`) `project_replace` güvenlidir.
- **`Unpin`:** yaşam süresi parametresi olan tipte kararı derleyici verir ve sabit olmayan alanlara da bakar; bazı tipler Rust'ta
  `Unpin` iken Rattle'da olmaz. Parametresiz tipte `#[pin]` alanın tipi yaşam süresi anıyorsa (`Pin<Box<dyn Future>>`)
  derleyici "`Unpin` at only some lifetimes" diyerek reddeder.
- **`#[pin] a: I` ile `b: I::Item` yan yana:** derlenir ve çalışır, kanıtı derleyicinin bir hatasına takılır.
