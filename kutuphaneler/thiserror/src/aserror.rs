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

// rattle-tr: Rattle'da `&dyn` ikizi genel impl'le çakışır; işini genel impl görür (rust2rattle).
#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<'a> AsDynError<'a> for dyn Error + 'a {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}

// rattle-tr: Rattle'da `&dyn` ikizi genel impl'le çakışır; işini genel impl görür (rust2rattle).
#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<'a> AsDynError<'a> for dyn Error + Send + 'a {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}

// rattle-tr: Rattle'da `&dyn` ikizi genel impl'le çakışır; işini genel impl görür (rust2rattle).
#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<'a> AsDynError<'a> for dyn Error + Send + Sync + 'a {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}

// rattle-tr: Rattle'da `&dyn` ikizi genel impl'le çakışır; işini genel impl görür (rust2rattle).
#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<'a> AsDynError<'a> for dyn Error + Send + Sync + UnwindSafe + 'a {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}

#[doc(hidden)]
pub trait Sealed {}
impl<T: Error> Sealed for T {}
// rattle-tr: Rattle'da `&dyn` ikizi genel impl'le çakışır; işini genel impl görür (rust2rattle).
#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl Sealed for dyn Error + '_ {}
// rattle-tr: Rattle'da `&dyn` ikizi genel impl'le çakışır; işini genel impl görür (rust2rattle).
#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl Sealed for dyn Error + Send + '_ {}
// rattle-tr: Rattle'da `&dyn` ikizi genel impl'le çakışır; işini genel impl görür (rust2rattle).
#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl Sealed for dyn Error + Send + Sync + '_ {}
// rattle-tr: Rattle'da `&dyn` ikizi genel impl'le çakışır; işini genel impl görür (rust2rattle).
#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl Sealed for dyn Error + Send + Sync + UnwindSafe + '_ {}
