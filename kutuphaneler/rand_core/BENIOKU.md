# rand_core (Rattle için kopya)

crates.io'daki rand_core 0.10.1, kodu değişmeden. `rust2rattle check`: 0 engel, 0 not.

Rattle derlemesi `rattle` özelliğiyle yapılır (BUILD.bazel bunu açar). Bu özellikte iki küçük fark var:
- `UnwrapErr::re()` yok: `&mut R` üzerinde `?Sized` bir `R` istiyor, Rattle buna izin vermiyor.
- `panic_msg` hatayı `Display` sınırıyla alıyor; Rattle'da `Error`, `Display`'i kendiliğinden getirmiyor.
`utils.rs`'teki `size_of_val(dilim)` yerine `src.len()` var (iki derlemede de; anlamı aynı).
