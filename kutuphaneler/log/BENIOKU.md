# log (0.4.35) — Rattle sürümü

Rust'ta kod değişmedi; değişiklikler yalnız `rattle` özelliğinde (özellik `std`'yi de açar):

- Küresel kaydedici: asıl `log` onu bir `static mut` ile bir `AtomicUsize` durum bayrağında tutuyor; Rattle'da
  `static mut` yok. `src/rattle_kayit.rs` aynı davranışı `OnceLock` ile veriyor: en çok bir kez kurulur,
  kurulmadan önce `logger()` hiçbir şey yapmayan kaydediciyi verir, ikinci kurma `SetLoggerError` döner,
  `set_boxed_logger`'ın kutusu yalnız kurma olacaksa sızdırılır. `set_logger_racy` Rattle'da `set_logger` ile aynı.
- `max_level()`: `usize` → `LevelFilter` `transmute`'u yerine aynı eşleme (`match`).

Rust'ta testler (kütüphane 21-22, makrolar 10, bütünleşme 26) özellik kapalı da açık da geçiyor.
`rust2rattle check`: 0 engel. Rattle'da derleme yeni mantıkla derlenmiş derleyiciyi bekliyor.
