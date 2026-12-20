# serde_core (Rattle için kopya)

crates.io'daki serde_core 1.0.230. Tek değişiklik: derleme betiği (`build.rs`) yok. Betik yalnız
`__private230` adlı tek satırlık bir modül üretiyordu; o modül artık `src/crate_root.rs`'te yazılı.
Betiğin derleyiciye bildirdiği koşul adları `Cargo.toml`'daki `[lints]`'te. Rust 1.81'den eski derleyiciler
için olan yollar kullanılmıyor.

`crate_root!` makrosunun gövdesi `lib.rs`'e açıldı: Rattle başka dosyadaki makronun tanımladığı modülleri
okumuyor. Rattle derlemesi `rattle` özelliğiyle yapılır (BUILD.bazel bunu açar); bu özellikte şunlar yok:
`CStr`, `Path`, `OsStr` için `Serialize`/`Deserialize`; `Box<CStr>`, `Box<OsStr>`, `Cow<T>`, `&Path`;
`dyn Expected` için `Display` (yerine `&dyn Expected` için var). Nedeni: Rattle'da boyutsuz yapılara impl
yazılamıyor, `Box<CStr>` gibi türler yok ve `Cow` için `ToOwned::Owned` sınırı bir `Drop` impl'i istiyor.
`PathBuf`'un `Serialize` gövdesi `Path`'inkini açıkça yazıyor (iki derlemede de; anlamı aynı).

Bu kapalı impl'lerin çoğunun Rattle biçimi `src/rattle_ek.rs`'te (yalnız `rattle` özelliğinde): `&Path`, `&CStr`,
`&OsStr`, `OsString` için yazma; `&Path` için okuma; `Cow<str>`, `Cow<[T]>`, boyutlu `Cow<T>`, `Cow<Path>`,
`Cow<OsStr>` için yazma ve okuma; `Box<CStr>`, `Box<OsStr>` için yazma (okumaları yeniden açık: bu türler artık
Rattle kütüphanesinde `BoxCStr`, `BoxOsStr` olarak var, `rattle/library/std/src/ffi/boxed.rt`). Rust'ta `rattle`
özelliğiyle serde_json'dan geçen çıktıları asıl serde'ninkiyle aynı. Kapalı kalan: `dyn Expected` için `Display`.
