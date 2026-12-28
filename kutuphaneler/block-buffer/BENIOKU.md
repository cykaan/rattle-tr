# block-buffer (Rattle için kopya)

Kriptografi zincirinin bir halkası: typenum → hybrid-array → crypto-common, block-buffer → digest → sha2.
Kodu yalnız aşağıdaki kuralla değişti. Rattle'da derlenir. Zincirin tamamı (sha2'ye kadar) Rattle'da derleniyor.

26 Aralık 2026: sayıların değeri sabitten değil işlevden alınır (`N::USIZE` → `N::to_usize()`, `rust2rattle kural tipsayi`); typenum artık tablosuz ve kanıtlı.

**Kanıtlandı** (28 Aralık 2026): `block_buffer.kanitli`, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir (iç testi yok). İlk değersiz tampon Rattle'da sıfırla başlar, ham göstericiler dilim olur (`rust2rattle kural tampon`); Rust kodu aynıdır. Kendi `tests/` klasöründeki 11 test, `rattle` açık ve kapalı, Rust'ta geçiyor. En büyük blok 255 bayt; Rattle'da 129-255 arasından yalnız hybrid-array'in tanımladığı boylar var.
