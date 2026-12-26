# crypto-common (Rattle için kopya)

Kriptografi zincirinin bir halkası: typenum → hybrid-array → crypto-common, block-buffer → digest → sha2.
Kodu yalnız aşağıdaki kuralla değişti. Rattle'da derlenir; kanıtlı derleme henüz yok. Zincirin tamamı (sha2'ye kadar) Rattle'da derleniyor.

26 Aralık 2026: sayıların değeri sabitten değil işlevden alınır (`N::USIZE` → `N::to_usize()`, `rust2rattle kural tipsayi`); typenum artık tablosuz ve kanıtlı. Kanıtlı derleme, Rattle'ın kanıt üreticisinde genel ilişkili tipli alanı (`Array(U::ArrayType<T>)`) bekliyor.
