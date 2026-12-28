# crypto-common (Rattle için kopya)

Kriptografi zincirinin bir halkası: typenum → hybrid-array → crypto-common, block-buffer → digest → sha2.
Kodu yalnız aşağıdaki kuralla değişti. Rattle'da derlenir. Zincirin tamamı (sha2'ye kadar) Rattle'da derleniyor.

26 Aralık 2026: sayıların değeri sabitten değil işlevden alınır (`N::USIZE` → `N::to_usize()`, `rust2rattle kural tipsayi`); typenum artık tablosuz ve kanıtlı.

**Kanıtlandı** (28 Aralık 2026): `crypto_common.kanitli` ve aynı kaynağın `common.kanitli` adlı hâli, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir (iç testi yok). Kod değişmedi.

Kanıt, panik olmayacağını söylemez. Özgün 0.2.2'de `[u128; N]`'in `serialize`'ı panik veriyor (16 baytlık sayı 8 baytlık parçaya yazılıyor); RustCrypto'nun ana dalında düzelmiş, yeni sürümle gelecek.
