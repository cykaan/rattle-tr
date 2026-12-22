use alloc::boxed::Box;
use core::marker::PhantomData;
use core::ptr::NonNull;

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
#[repr(transparent)]
pub struct Own<T>
where
    T: ?Sized,
{
    pub ptr: NonNull<T>,
}
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
#[repr(transparent)]
pub struct Own<T>

{
    pub ptr: NonNull<T>,
}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
unsafe impl<T> Send for Own<T> where T: ?Sized {}
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
unsafe impl<T> Send for Own<T>  {}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
unsafe impl<T> Sync for Own<T> where T: ?Sized {}
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
unsafe impl<T> Sync for Own<T>  {}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<T> Copy for Own<T> where T: ?Sized {}
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<T> Copy for Own<T>  {}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<T> Clone for Own<T>
where
    T: ?Sized,
{
    fn clone(&self) -> Self {
        *self
    }
}
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<T> Clone for Own<T>

{
    fn clone(&self) -> Self {
        *self
    }
}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<T> Own<T>
where
    T: ?Sized,
{
    pub fn new(ptr: Box<T>) -> Self {
        Own {
            ptr: NonNull::from(Box::leak(ptr)),
        }
    }

    pub fn cast<U: CastTo>(self) -> Own<U::Target> {
        Own {
            ptr: self.ptr.cast(),
        }
    }

    pub unsafe fn boxed(self) -> Box<T> {
        unsafe { Box::from_raw(self.ptr.as_ptr()) }
    }

    pub fn by_ref(&self) -> Ref<T> {
        Ref {
            ptr: self.ptr,
            lifetime: PhantomData,
        }
    }

    pub fn by_mut(&mut self) -> Mut<T> {
        Mut {
            ptr: self.ptr,
            lifetime: PhantomData,
        }
    }
}
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<T> Own<T>

{
    pub fn new(ptr: Box<T>) -> Self {
        Own {
            ptr: NonNull::from(Box::leak(ptr)),
        }
    }

    pub fn cast<U: CastTo>(self) -> Own<U::Target> {
        Own {
            ptr: self.ptr.cast(),
        }
    }

    pub unsafe fn boxed(self) -> Box<T> {
        unsafe { Box::from_raw(self.ptr.as_ptr()) }
    }

    pub fn by_ref(&self) -> Ref<T> {
        Ref {
            ptr: self.ptr,
            lifetime: PhantomData,
        }
    }

    pub fn by_mut(&mut self) -> Mut<T> {
        Mut {
            ptr: self.ptr,
            lifetime: PhantomData,
        }
    }
}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
#[repr(transparent)]
pub struct Ref<'a, T>
where
    T: ?Sized,
{
    pub ptr: NonNull<T>,
    lifetime: PhantomData<&'a T>,
}
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
#[repr(transparent)]
pub struct Ref<'a, T>

{
    pub ptr: NonNull<T>,
    lifetime: PhantomData<&'a T>,
}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<'a, T> Copy for Ref<'a, T> where T: ?Sized {}
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<'a, T> Copy for Ref<'a, T>  {}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<'a, T> Clone for Ref<'a, T>
where
    T: ?Sized,
{
    fn clone(&self) -> Self {
        *self
    }
}
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<'a, T> Clone for Ref<'a, T>

{
    fn clone(&self) -> Self {
        *self
    }
}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<'a, T> Ref<'a, T>
where
    T: ?Sized,
{
    pub fn new(ptr: &'a T) -> Self {
        Ref {
            ptr: NonNull::from(ptr),
            lifetime: PhantomData,
        }
    }

    pub fn from_raw(ptr: NonNull<T>) -> Self {
        Ref {
            ptr,
            lifetime: PhantomData,
        }
    }

    pub fn cast<U: CastTo>(self) -> Ref<'a, U::Target> {
        Ref {
            ptr: self.ptr.cast(),
            lifetime: PhantomData,
        }
    }

    pub fn by_mut(self) -> Mut<'a, T> {
        Mut {
            ptr: self.ptr,
            lifetime: PhantomData,
        }
    }

    pub fn as_ptr(self) -> *const T {
        self.ptr.as_ptr().cast_const()
    }

    pub unsafe fn deref(self) -> &'a T {
        unsafe { &*self.ptr.as_ptr() }
    }
}
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<'a, T> Ref<'a, T>

{
    pub fn new(ptr: &'a T) -> Self {
        Ref {
            ptr: NonNull::from(ptr),
            lifetime: PhantomData,
        }
    }

    pub fn from_raw(ptr: NonNull<T>) -> Self {
        Ref {
            ptr,
            lifetime: PhantomData,
        }
    }

    pub fn cast<U: CastTo>(self) -> Ref<'a, U::Target> {
        Ref {
            ptr: self.ptr.cast(),
            lifetime: PhantomData,
        }
    }

    pub fn by_mut(self) -> Mut<'a, T> {
        Mut {
            ptr: self.ptr,
            lifetime: PhantomData,
        }
    }

    pub fn as_ptr(self) -> *const T {
        self.ptr.as_ptr().cast_const()
    }

    pub unsafe fn deref(self) -> &'a T {
        unsafe { &*self.ptr.as_ptr() }
    }
}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
#[repr(transparent)]
pub struct Mut<'a, T>
where
    T: ?Sized,
{
    pub ptr: NonNull<T>,
    lifetime: PhantomData<&'a mut T>,
}
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
#[repr(transparent)]
pub struct Mut<'a, T>

{
    pub ptr: NonNull<T>,
    lifetime: PhantomData<&'a mut T>,
}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<'a, T> Copy for Mut<'a, T> where T: ?Sized {}
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<'a, T> Copy for Mut<'a, T>  {}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<'a, T> Clone for Mut<'a, T>
where
    T: ?Sized,
{
    fn clone(&self) -> Self {
        *self
    }
}
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<'a, T> Clone for Mut<'a, T>

{
    fn clone(&self) -> Self {
        *self
    }
}

#[cfg(any(not(feature = "rattle"), r2r_rustc))]
impl<'a, T> Mut<'a, T>
where
    T: ?Sized,
{
    pub fn cast<U: CastTo>(self) -> Mut<'a, U::Target> {
        Mut {
            ptr: self.ptr.cast(),
            lifetime: PhantomData,
        }
    }

    pub fn by_ref(self) -> Ref<'a, T> {
        Ref {
            ptr: self.ptr,
            lifetime: PhantomData,
        }
    }

    pub fn extend<'b>(self) -> Mut<'b, T> {
        Mut {
            ptr: self.ptr,
            lifetime: PhantomData,
        }
    }

    pub unsafe fn deref_mut(self) -> &'a mut T {
        unsafe { &mut *self.ptr.as_ptr() }
    }
}
#[cfg(all(feature = "rattle", not(r2r_rustc)))]
impl<'a, T> Mut<'a, T>

{
    pub fn cast<U: CastTo>(self) -> Mut<'a, U::Target> {
        Mut {
            ptr: self.ptr.cast(),
            lifetime: PhantomData,
        }
    }

    pub fn by_ref(self) -> Ref<'a, T> {
        Ref {
            ptr: self.ptr,
            lifetime: PhantomData,
        }
    }

    pub fn extend<'b>(self) -> Mut<'b, T> {
        Mut {
            ptr: self.ptr,
            lifetime: PhantomData,
        }
    }

    pub unsafe fn deref_mut(self) -> &'a mut T {
        unsafe { &mut *self.ptr.as_ptr() }
    }
}

impl<'a, T> Mut<'a, T> {
    pub unsafe fn read(self) -> T {
        unsafe { self.ptr.as_ptr().read() }
    }
}

// Force turbofish on all calls of `.cast::<U>()`.
pub trait CastTo {
    type Target;
}

impl<T> CastTo for T {
    type Target = T;
}
