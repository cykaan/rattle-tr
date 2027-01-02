# sync_wrapper (1.0.3) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok.

Özgünü, içeriğe yalnız `&mut` ile ulaşıldığı için `unsafe impl Sync` yazar. Rattle'da değer bunun yerine bir std `Mutex`'inde durur
(`rust2rattle kural paylas`); kilit hiç alınmaz. Kanıt bu karşılık içindir. Rust'ta özgün kod durur.

Doğrulama (2 Ocak 2027, yerel, derleyici 5fd9d5792; Bazel'de denenmedi): kütüphane ve aracın eklediği 2 test kanıtlı, testler Rattle'da
geçiyor. Crate'in kendi testi yok.

Rattle'daki farklar: `SyncWrapper<T>` ancak `T: Send` ise `Sync`'tir (özgünü her `T` için), `get_pin_mut` `T: Unpin` ister. `SyncFuture` ve
`SyncStream` işi kutuda tutar, `into_inner`'ları yoktur. `futures` özelliği Rattle'da denenmedi.
