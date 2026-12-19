# memchr (Rattle için taşınabilir kopya)

[memchr 2.8.3](https://github.com/BurntSushi/memchr)'ın kopyası; lisansı değişmedi (MIT ya da Unlicense, bkz. `LICENSE-MIT`, `UNLICENSE`).

Farkı:
- SIMD yok: x86_64 (SSE2/AVX2), aarch64 (NEON) ve wasm32 klasörleri silindi; onları seçen koşullar `any()` (hiç) oldu. Her işlemcide memchr'ın kendi taşınabilir kodu (`arch::all`) çalışır.
- `union SearcherKind` ve `union PrefilterKind` birer `enum` oldu (Rattle'da `union` yok).
- `rattle` özelliği: quickcheck testlerini kapatır (miri'deki gibi); Rattle derlemesi bunu açar.

Doğrulama: kendi testleri geçiyor (quickcheck'le 83 + 24, `--features rattle` ile 44 + 24); `rust2rattle check`: 0 engel.

Rattle: `rattle` özelliğinde arama ham işaretçisiz (`src/guvenli.rs`, `src/memchr_guvenli.rs`, `src/arch/all/memchr_guvenli.rs`; Rabin-Karp dilim indeksiyle). Dışarıdan görünen arayüz aynı; yalnız `find_raw`/`rfind_raw`/`count_raw` gibi ham işaretçi alan fonksiyonlar Rattle derlemesinde yok. Yineleyicilerde `count` kısayolu yok (Rattle'daki `Iterator::count` sözleşmesini varsayılanı karşılıyor). Testler: Rust'ta 83 + 24, `rattle` özelliğiyle 31 + 18 geçiyor. ripgrep'in `grep_matcher`'ı bununla Rattle'da derlenip test ediliyor.
