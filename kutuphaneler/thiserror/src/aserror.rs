use core::error::Error;
use core::panic::UnwindSafe;

#[doc(hidden)]
pub trait AsDynError<'a>: Sealed {
    fn as_dyn_error(&self) -> &(dyn Error + 'a);
}

impl<'a, T: Error + 'a> AsDynError<'a> for T {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<'a> AsDynError<'a> for dyn Error + 'a {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}
// rattle-tr: Rattle `dyn` tipi için impl istemiyor, referansı için istiyor; impl onun için.
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<'r2r, 'a> AsDynError<'a>  for &'r2r (dyn Error + 'a) {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        *self
    }
}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<'a> AsDynError<'a> for dyn Error + Send + 'a {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}
// rattle-tr: Rattle `dyn` tipi için impl istemiyor, referansı için istiyor; impl onun için.
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<'r2r, 'a> AsDynError<'a>  for &'r2r (dyn Error + Send + 'a) {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        *self
    }
}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<'a> AsDynError<'a> for dyn Error + Send + Sync + 'a {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}
// rattle-tr: Rattle `dyn` tipi için impl istemiyor, referansı için istiyor; impl onun için.
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<'r2r, 'a> AsDynError<'a>  for &'r2r (dyn Error + Send + Sync + 'a) {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        *self
    }
}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<'a> AsDynError<'a> for dyn Error + Send + Sync + UnwindSafe + 'a {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}
// rattle-tr: Rattle `dyn` tipi için impl istemiyor, referansı için istiyor; impl onun için.
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<'r2r, 'a> AsDynError<'a>  for &'r2r (dyn Error + Send + Sync + UnwindSafe + 'a) {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        *self
    }
}

#[doc(hidden)]
pub trait Sealed {}
impl<T: Error> Sealed for T {}
#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl Sealed for dyn Error + '_ {}
// rattle-tr: Rattle `dyn` tipi için impl istemiyor, referansı için istiyor; impl onun için.
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<'r2r> Sealed  for &'r2r (dyn Error + '_) {}
#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl Sealed for dyn Error + Send + '_ {}
// rattle-tr: Rattle `dyn` tipi için impl istemiyor, referansı için istiyor; impl onun için.
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<'r2r> Sealed  for &'r2r (dyn Error + Send + '_) {}
#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl Sealed for dyn Error + Send + Sync + '_ {}
// rattle-tr: Rattle `dyn` tipi için impl istemiyor, referansı için istiyor; impl onun için.
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<'r2r> Sealed  for &'r2r (dyn Error + Send + Sync + '_) {}
#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl Sealed for dyn Error + Send + Sync + UnwindSafe + '_ {}
// rattle-tr: Rattle `dyn` tipi için impl istemiyor, referansı için istiyor; impl onun için.
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<'r2r> Sealed  for &'r2r (dyn Error + Send + Sync + UnwindSafe + '_) {}
