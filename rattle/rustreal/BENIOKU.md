# Rustreal, Rattle'da

Rustreal'in (cykaan/rustreal-rattle) crate'lerini Rattle'da derleme denemeleri. İlki `rr_nav`:
dış bağımlılığı olmayan yürüme kodu (2.200 satır). `.rs` dosyası olduğu için Rattle'ın Rust
lehçesinde derlenir: taşma, sıfıra bölme ve dizi dışı erişim programı durdurur, sözleşme
gerekmez. Kanıtlı derleme, kodun tanımsız davranışa düşmediğini ("güvenli") kanıtlar.

```sh
rattle/rustreal/dene.sh    # kanıtsız derleme → testler → güvenlik kanıtı → kanıtlı testler
```

Ön kontrol (`rust2rattle uyum`, cykaan/rust2rattle): rr_nav'da engel yok; 15 `sin`/`cos`/`atan2`/`hypot`
çağrısının sonucu Rattle'da Rust'tan son basamakta ayrılabilir.
