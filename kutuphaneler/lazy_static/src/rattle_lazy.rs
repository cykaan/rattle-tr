//! rattle-tr: lazy_static'in Rattle yolu. Değer ilk erişimde bir kez kurulur (`OnceLock`); asıl `inline_lazy.rs`
//! ile aynı davranış, `unsafe` ve tip parametresine dayanan sabit olmadan.

extern crate std;

use self::std::sync::OnceLock;

pub struct Lazy<T: Sync>(OnceLock<T>);

impl<T: Sync> Lazy<T> {
    pub const fn new() -> Self {
        Lazy(OnceLock::new())
    }

    #[inline(always)]
    pub fn get(&'static self, f: fn() -> T) -> &T {
        self.0.get_or_init(f)
    }
}

#[macro_export]
#[doc(hidden)]
macro_rules! __lazy_static_create {
    ($NAME:ident, $T:ty) => {
        static $NAME: $crate::lazy::Lazy<$T> = $crate::lazy::Lazy::new();
    };
}
