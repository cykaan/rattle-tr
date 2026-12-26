# rand (0.10.5) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (26 Aralık 2026, yerel): derlenir, 14 iç testi geçer. **Kanıtlandı**: `.kanitli` hedefi ve testlerinin teoremi.

Kanıtlı hedefin farkları (üretilen sayılar aynıdır):

- Sayı dizileri (`fill`) baytları doğrudan dilime değil, ayrı bir bayt dizisine alıp oradan okur.
- `ThreadRng`'nin üreteci `Rc<UnsafeCell<..>>` değil, kalıcı bir `&'static RefCell<..>`'tir: her iş parçacığının üreteci (birkaç yüz bayt) program bitene kadar durur.
