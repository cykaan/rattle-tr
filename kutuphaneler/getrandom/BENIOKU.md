# getrandom (0.4.4) — Rattle sürümü

`rust2rattle port --ozellikler std,sys_rng` çıktısı (rand `SysRng` istiyor); köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (26 Aralık 2026, yerel): derlenir. Kendi testi yok; doldurma (boş, 1..100000 bayt), `u32`, `u64` ve hata kodları iki hedefin ayarıyla da ayrıca denendi.

**Kanıtlandı**: `.kanitli` hedefi, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. O hedefte baytlar std'nin denetimli `getrandom` çağrısıyla doğrudan verilen dilime yazılır; kaynak aynıdır (Linux'un `getrandom`'u). Sınır: `fill_uninit` orada yok. `proofs/Lib.antt` tek satırdır ve araç yazar: küçük koşulları Rattle'ın hazır taktiğine sordurur.
