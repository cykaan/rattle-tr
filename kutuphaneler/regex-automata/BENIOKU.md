# regex-automata (0.4.19) — Rattle sürümü

`rust2rattle port --kanitta-kapali dfa-build,dfa-search` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (26 Aralık 2026, yerel): derlenir, 197 testi geçer. Vektörlü ön eleme Rattle'da kapalı.

**Kanıtlandı**: `.kanitli` hedefi, testleriyle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Sınır: o hedefte baştan kurulan DFA (`dfa::dense`, `dfa::sparse`, `dfa::regex`; `dfa-build` ve `dfa-search` özellikleri) yoktur, çünkü tablosunu ham baytlardan okur. `meta::Regex` onu yalnız hızlanmak için kullanır, sonuçları aynıdır. `Lazy` bir `OnceLock`'tur, havuzun sahibine ayrılan değer kilitli bir gözde durur.
