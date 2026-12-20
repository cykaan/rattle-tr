# lazy_static (1.5.1) — Rattle sürümü

`rattle` özelliği açıkken `lazy::Lazy`, Rattle std'deki `OnceLock` üstüne kurulu `src/rattle_lazy.rs`'ten gelir:
değer ilk erişimde bir kez kurulur. Asıl yol (`inline_lazy.rs`) tip parametresine dayanan bir sabit
(`Lazy::INIT`), `MaybeUninit` ve `unsafe` kullanıyor; Rattle bunları kabul etmiyor. `lazy_static!` makrosunun
kullanımı aynı. Rattle yolu için iki test eklendi (`rattle_testleri`). Rust'ta kod değişmedi.
