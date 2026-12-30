# Rattle (Türkçe)

Bu depo, Anthropic'in [anthropics/rattle](https://github.com/anthropics/rattle) projesinin resmî olmayan Türkçe forkudur. Asıl proje bir araştırma önizlemesidir: bakımı yapılmıyor, katkı kabul etmiyor ve güvenlik denetiminden geçmedi. Güvenilmeyen kodu doğrulamak ya da ürün olarak kullanmak için uygun değildir.

Bu fork derleyiciyi, mantığı ve kütüphaneyi de değiştiriyor (yaklaşık 9.500 satır), çünkü birçok Rust kütüphanesi asıl sürümle kanıtlanamıyor. Kanıtları denetleyen çekirdek aynı; güvenilen ön yüz ise değişti. Kanıtlı kütüphaneler [`kutuphaneler/`](kutuphaneler) klasöründe, özgün hâllerinden farkları [burada](https://github.com/cykaan/rust2rattle/blob/main/docs/RESULTS.md).

## Rattle nedir?

Rattle, Rust'a çok benzeyen bir programlama dilidir. Farkı şu: her fonksiyon ne beklediğini ve ne garanti ettiğini yazabilir, bilgisayar da bu sözün tutulduğunu matematiksel olarak kanıtlar. Kanıt yalnızca kaynak kodda kalmaz, işlemcinin çalıştırdığı x86 makine koduna kadar iner.

Üç hedefi var:

- **Doğruluk:** Programın baştan sona, çalışan dosyanın baytlarına kadar doğrulanması. Bellek güvenliği varsayılan olarak gelir; istenirse büyük sistemlerin tam davranışı da kanıtlanabilir.
- **Hızlı derleme:** Hata ayıklama derlemelerinde Rust'tan 10 kat hızlı olmak ve küçük değişikliklerde 100 milisaniyenin altına inmek.
- **Hızlı programlar:** Rust kadar güçlü olmak; işletim sistemi çekirdeğinden dağıtık sistemlere kadar alt seviye işlere uygun olmak.

## Bir örnek

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }   // çağıran: "sıra numarası listenin içinde"
    ensures { specs.IsAt self.now index result.now }  // fonksiyon: "o sıradaki elemanı veririm"
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

- `requires` (gerektirir): fonksiyonu çağıranın sağlaması gereken şart.
- `ensures` (garanti eder): fonksiyonun döndürdüğü sonuç hakkında verdiği söz.

Bu örnekte sınır kontrolü yok, çünkü her çağıran sıra numarasının sınırın içinde olduğunu kanıtlamak zorunda.

## Depoda neler var?

| Klasör | İçerik |
|---|---|
| `rattle/` | Dilin kendisi: derleyici, kanıt mantığı, standart kütüphane ve örnekler |
| `antt/` | AnTT: sözleşmelerin ve kanıtların yazıldığı kanıt aracı |
| `x86-model/` | x86 işlemcilerin ve Linux süreçlerinin matematiksel modeli |
| `skills/` | Yapay zekâ asistanlarının Rattle ve AnTT yazması için hazır talimatlar |

## Denemek istersen

- Sadece x86-64 Linux'ta çalışır. macOS, Windows ve ARM desteklenmiyor.
- Hazır derlenmiş sürüm yok. Derleyicinin tamamını derlemek yaklaşık 32 GB bellek ve 4–6 saat sürüyor.
- Ayrıntılar için: [rattle/README.md](rattle/README.md)

## Lisans

Asıl proje gibi Apache 2.0 lisanslıdır. Bkz. [LICENSE](LICENSE) ve [NOTICE](NOTICE).
