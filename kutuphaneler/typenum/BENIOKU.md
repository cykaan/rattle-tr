# typenum (1.20.1) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok. Kriptografi zincirinin temeli: typenum → hybrid-array → crypto-common, block-buffer → digest → sha2.

Gerçek Rattle derleyicisiyle ölçüldü (26 Aralık 2026, yerel): derlenir, 19 iç testi geçer. **Kanıtlandı**: `.kanitli` hedefi ve testlerinin teoremi. Derinliği 12 biti aşan iki test satırı (`N32768`, `U2147483648`) yalnız kanıtlı test hedefinde kapalı: kanıtları belleğe sığmıyor. Kanıtsız testlerde koşarlar.

Rattle bir sabitin tip parametresine dayanmasını kabul etmez. Rattle derlemesinde:

- Genel sayının sabiti yoktur, işlevi vardır: `N::USIZE` yerine `N::to_usize()`. Değer aynıdır, her sayı için çalışır.
- Adı olan somut sayıların `USIZE`'ı durur (`U32::USIZE`), dizi boyu olarak yazılabilir. Öbür genişlikler (`U32::U8`) işlevle alınır.
