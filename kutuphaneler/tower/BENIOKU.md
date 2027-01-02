# tower (0.5.3) — Rattle sürümü, tokio istemeyen kısmı

`rust2rattle port --no-default-features --features util,filter,steer,discover,load-shed` çıktısı; köprü yok, özgününde de `unsafe` yok.
Açık olanlar: `ServiceBuilder`, `ServiceExt` ve `util`'in tamamı, `filter`, `steer`, `discover`, `load_shed`, `layer`.

Doğrulama (2 Ocak 2027, yerel, derleyici 5fd9d5792; Bazel'de denenmedi):

- Kütüphane ve Rattle'da açık tek iç testi kanıtlı (sözleşmesiz: tanımsız davranış yok).
- Dönüştüren, süzen, yönlendiren, yük atan ve kutulayan katmanları çalıştıran bir program 3 testiyle Rattle'da geçti ve kanıtlandı.
- tower'ın kendi takımı Rattle yazımı Rust'ta açılarak koştu: 73 test geçti (`balance` dışındaki bütün özelliklerle).

Rattle'daki farklar (`rust2rattle kural kule`, `paylas`):

- Kutulu servislerde (`boxed`, `BoxService`, `BoxCloneService`, `BoxLayer` ve benzerleri) istek, yanıt ve hata tipleri `'static` olmalı.
- `MapErr`, `MapResponse`, `MapResult`, `Then`, `AndThen` ve `Filter`'ın yanıt gelecekleri işi bir kutuda tutar: çağrı başına bir ayırma fazladan.
  Derleyicideki bir kanıt hatasına dolanmadır; düzelince kalkmalı.

Olmayanlar: `buffer`, `limit`, `timeout`, `retry`, `hedge`, `balance`, `ready-cache`, `spawn-ready`, `reconnect`, `make`, `load` (tokio ya da
`tracing` ister).
