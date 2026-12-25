# smallvec (1.16.7) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel): `const_generics` ve `serde` özellikleriyle derlenir, 53 testi geçer (panikten sonrasını sınayanlar ve `bincode1` isteyen `test_serde` Rattle'da kapalı).

**Kanıtlandı** (24 Aralık 2026, yerel): `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Bu hedefte öğeler ham bellek yerine `Vec`'te durur: ilk öğede yer ayırır, yani asıldan yavaş olabilir. `set_len`, `from_raw_parts` ve `from_buf_and_len_unchecked` yoktur, `serde` kapalıdır. Aynı testlerin 52'sini geçer; kalan `drain_forget`, unutulan `Drain`'den geriye kaç öğe kaldığına bakar (smallvec bunu belirsiz bırakır).

25 Aralık 2026: `.kanitli` hedefi artık `serde` özelliğiyle; testleriyle birlikte de kanıtlandı (Sculta-TR bunu ister). Ona bağlı idna ve url yeniden kanıtlandı.
