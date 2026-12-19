# num-traits (Rattle için kopya)

[num-traits 0.2.19](https://github.com/rust-num/num-traits)'ın kopyası; lisansı değişmedi (MIT ya da Apache 2.0).

Farkı: `build.rs` (autocfg) silindi; yalnız Rust 1.62'den eski derleyiciyi soruyordu (`has_total_cmp`), çekirdekteki `total_cmp` hep kullanılır.

`rattle` özelliği: `Wrapping<T>` için `ConstZero`/`ConstOne` kapalı (Rattle'da bir sabit üreteç parametresine dayanamaz; `Zero`/`One` duruyor).

Doğrulama: kendi testleri geçiyor (16 + 183 + 51); `rust2rattle check`: 0 engel (not: `acos` Rattle'da son basamakta ayrılabilir).

Rattle'da `check_refnum_ops` ve `check_refref_ops` testleri somut türle (`i32`) çalışıyor: asıl hâlleri `for<'a>` sınırlı iç fonksiyon kullanıyor, Rattle kanıtı onu henüz denetleyemiyor. `&T: RefNum<T>` adlı ömürle yine sınanıyor. Kanıtlı derleme geçti.
