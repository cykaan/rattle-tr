# futures-util (0.3.34) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok. Özellikler: `std`, `alloc`, `async-await`, `slab`.

**Kanıt özgün ham bellekli parçalar için değildir.** Rattle'da şunların yerine aynı arayüzlü güvenli kod geçer, Rust'ta özgünü durur:

- `FuturesUnordered` (ve üstündeki `FuturesOrdered`, `buffer_unordered`, `select_all`, büyük `join_all`): ham işaretçili iki bağlı liste
  yerine bir kez yazılan hücreler, `slab` ve kilitli bir uyanma kuyruğu.
- `Shared`, `flatten_unordered`: ortak hücre yerine std `Mutex` ve `OnceLock`.
- `MaybeDone`, `Map`, `Unfold`, küçük `join_all` ve sabitlenmiş `Option` alanları: `unsafe` iniş yerine dilin `pin` alanları.

Doğrulama (2 Ocak 2027, yerel, derleyici 5fd9d5792; Bazel'de denenmedi):

- Kütüphane ve 8 testi kanıtlı (sözleşmesiz: tanımsız davranış yok), testler Rattle'da geçiyor. Crate'in kendi iç testi yok, bu testleri
  araç ekler.
- `futures`'ın kendi test takımı, Rattle'daki güvenli parçalar Rust'ta açılarak koştu: 228 test geçti. Geçmeyen üçü: işin panikten sonra
  kümeden düşmesi (Rattle'da panik programı durdurur) ve yalnız Rust'taki sınama yedeğinde farklı olan iki uyandırıcı sayacı.

Rattle'da olmayanlar:

- `try_flatten_unordered`, `flat_map_unordered`, `MutexGuard::map`, `Peek` ailesinin `Debug`'ı, `join!`/`select!` makroları (proc makro;
  `join` ve `select` işlevleri var). `io`, `sink`, `channel`, `compat`, `bilock` özellikleri denenmedi.
- Yalnız kanıtlı hedefte: eşzamansız `lock::Mutex`, `next_if_eq`, `TryFuture` ile `TryStream`'in `inspect_ok` ve `inspect_err`'i.

Farklar: `FuturesUnordered`'ı gezme sırası başkadır ve eklenen her iş iki ayırma yapar (özgünü bir). `iter_pin_ref` yalnız `Unpin` işlerle gezilir.
`MaybeDone::Done` sonucu `Option` içinde tutar; `take_output` ve `output_mut` aynıdır.
