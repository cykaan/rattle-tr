use core::fmt;
use core::mem::MaybeUninit;
use core::ops::{
    Index, IndexMut, Range, RangeFrom, RangeFull, RangeInclusive, RangeTo, RangeToInclusive,
};

#[cfg(not(feature = "rattle"))]
/// Uninitialized byte slice.
///
/// Returned by `BufMut::chunk_mut()`, the referenced byte slice may be
/// uninitialized. The wrapper provides safe access without introducing
/// undefined behavior.
///
/// The safety invariants of this wrapper are:
///
///  1. Reading from an `UninitSlice` is undefined behavior.
///  2. Writing uninitialized bytes to an `UninitSlice` is undefined behavior.
///
/// The difference between `&mut UninitSlice` and `&mut [MaybeUninit<u8>]` is
/// that it is possible in safe code to write uninitialized bytes to an
/// `&mut [MaybeUninit<u8>]`, which this type prohibits.
#[repr(transparent)]
pub struct UninitSlice([MaybeUninit<u8>]);

// rattle-tr: Rattle'da `[T]` taşıyan yapı yok; `&UninitSlice` ve `&mut UninitSlice` orada ayrı yapılar (rust2rattle).
#[cfg(not(feature = "rattle"))]
#[doc(hidden)]
#[allow(dead_code)]
pub type UninitSliceRef<'r2r> = &'r2r UninitSlice;
#[cfg(not(feature = "rattle"))]
#[doc(hidden)]
#[allow(dead_code)]
pub type UninitSliceMut<'r2r> = &'r2r mut UninitSlice;

#[cfg(not(feature = "rattle"))]
#[allow(dead_code)]
impl UninitSlice {
    #[inline]
    pub(crate) fn r2r_slice(&self) -> &[MaybeUninit < u8 >] {
        &self.0
    }

    #[inline]
    pub(crate) fn r2r_index<I>(&self, range: I) -> &Self
    where
        Self: ::core::ops::Index<I, Output = Self>,
    {
        &self[range]
    }

    #[inline]
    pub(crate) fn r2r_index_mut<I>(&mut self, range: I) -> &mut Self
    where
        Self: ::core::ops::IndexMut<I, Output = Self>,
    {
        &mut self[range]
    }

    #[inline]
    pub(crate) fn r2r_into_index_mut<I>(&mut self, range: I) -> &mut Self
    where
        Self: ::core::ops::IndexMut<I, Output = Self>,
    {
        &mut self[range]
    }
}

/// `UninitSliceRef` ve `UninitSliceMut` kuran fonksiyonların adı.
#[cfg(feature = "rattle")]
pub enum UninitSlice {}

/// `&UninitSlice`.
#[cfg(feature = "rattle")]
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub struct UninitSliceRef<'r2r>(pub(crate) &'r2r [MaybeUninit < u8 >]);

/// `&mut UninitSlice`.
#[cfg(feature = "rattle")]
#[allow(dead_code)]
pub struct UninitSliceMut<'r2r>(pub(crate) &'r2r mut [MaybeUninit < u8 >]);

#[cfg(feature = "rattle")]
#[allow(dead_code)]
impl<'r2r> UninitSliceRef<'r2r> {
    #[inline]
    pub(crate) fn r2r_of(slice: &'r2r [MaybeUninit < u8 >]) -> Self {
        UninitSliceRef(slice)
    }

    #[inline]
    pub(crate) fn r2r_slice(self) -> &'r2r [MaybeUninit < u8 >] {
        self.0
    }

    #[inline]
    pub fn r2r_index<R: ::core::ops::RangeBounds<usize>>(self, range: R) -> Self {
        let from = match ::core::ops::RangeBounds::start_bound(&range) {
            ::core::ops::Bound::Included(at) => *at,
            ::core::ops::Bound::Excluded(at) => *at + 1,
            ::core::ops::Bound::Unbounded => 0,
        };
        let to = match ::core::ops::RangeBounds::end_bound(&range) {
            ::core::ops::Bound::Included(at) => *at + 1,
            ::core::ops::Bound::Excluded(at) => *at,
            ::core::ops::Bound::Unbounded => self.0.len(),
        };
        UninitSliceRef(&self.0[from..to])
    }
}

#[cfg(feature = "rattle")]
#[allow(dead_code)]
impl<'r2r> UninitSliceMut<'r2r> {
    #[inline]
    pub(crate) fn r2r_of(slice: &'r2r mut [MaybeUninit < u8 >]) -> Self {
        UninitSliceMut(slice)
    }

    #[inline]
    pub(crate) fn r2r_slice(&self) -> &[MaybeUninit < u8 >] {
        &*self.0
    }

    #[inline]
    pub(crate) fn r2r_slice_mut(&mut self) -> &mut [MaybeUninit < u8 >] {
        &mut *self.0
    }

    #[inline]
    pub fn r2r_index<R: ::core::ops::RangeBounds<usize>>(&self, range: R) -> UninitSliceRef<'_> {
        let from = match ::core::ops::RangeBounds::start_bound(&range) {
            ::core::ops::Bound::Included(at) => *at,
            ::core::ops::Bound::Excluded(at) => *at + 1,
            ::core::ops::Bound::Unbounded => 0,
        };
        let to = match ::core::ops::RangeBounds::end_bound(&range) {
            ::core::ops::Bound::Included(at) => *at + 1,
            ::core::ops::Bound::Excluded(at) => *at,
            ::core::ops::Bound::Unbounded => self.0.len(),
        };
        UninitSliceRef(&self.0[from..to])
    }

    #[inline]
    pub fn r2r_index_mut<R: ::core::ops::RangeBounds<usize>>(&mut self, range: R) -> UninitSliceMut<'_> {
        let from = match ::core::ops::RangeBounds::start_bound(&range) {
            ::core::ops::Bound::Included(at) => *at,
            ::core::ops::Bound::Excluded(at) => *at + 1,
            ::core::ops::Bound::Unbounded => 0,
        };
        let to = match ::core::ops::RangeBounds::end_bound(&range) {
            ::core::ops::Bound::Included(at) => *at + 1,
            ::core::ops::Bound::Excluded(at) => *at,
            ::core::ops::Bound::Unbounded => self.0.len(),
        };
        UninitSliceMut(&mut self.0[from..to])
    }

    #[inline]
    pub fn r2r_into_index_mut<R: ::core::ops::RangeBounds<usize>>(self, range: R) -> Self {
        let from = match ::core::ops::RangeBounds::start_bound(&range) {
            ::core::ops::Bound::Included(at) => *at,
            ::core::ops::Bound::Excluded(at) => *at + 1,
            ::core::ops::Bound::Unbounded => 0,
        };
        let to = match ::core::ops::RangeBounds::end_bound(&range) {
            ::core::ops::Bound::Included(at) => *at + 1,
            ::core::ops::Bound::Excluded(at) => *at,
            ::core::ops::Bound::Unbounded => self.0.len(),
        };
        UninitSliceMut(&mut self.0[from..to])
    }
}


#[cfg(not(feature = "rattle"))]
impl UninitSlice {
    #[cfg(not(feature = "r2r_kanit"))]
/// Creates a `&mut UninitSlice` wrapping a slice of initialised memory.
    ///
    /// # Examples
    ///
    /// ```
    /// use bytes::buf::UninitSlice;
    ///
    /// let mut buffer = [0u8; 64];
    /// let slice = UninitSlice::new(&mut buffer[..]);
    /// ```
    #[inline]
    pub fn new(slice: &mut [u8]) -> UninitSliceMut<'_> {
        unsafe { &mut *(slice as *mut [u8] as *mut [MaybeUninit<u8>] as *mut UninitSlice) }
    }

    #[cfg(not(feature = "r2r_kanit"))]
/// Creates a `&mut UninitSlice` wrapping a slice of uninitialised memory.
    ///
    /// # Examples
    ///
    /// ```
    /// use bytes::buf::UninitSlice;
    /// use core::mem::MaybeUninit;
    ///
    /// let mut buffer = [MaybeUninit::uninit(); 64];
    /// let slice = UninitSlice::uninit(&mut buffer[..]);
    ///
    /// let mut vec = Vec::with_capacity(1024);
    /// let spare: &mut UninitSlice = vec.spare_capacity_mut().into();
    /// ```
    #[inline]
    pub fn uninit(slice: &mut [MaybeUninit<u8>]) -> UninitSliceMut<'_> {
        unsafe { &mut *(slice as *mut [MaybeUninit<u8>] as *mut UninitSlice) }
    }

    #[cfg(not(feature = "r2r_kanit"))]
fn uninit_ref(slice: &[MaybeUninit<u8>]) -> UninitSliceRef<'_> {
        unsafe { &*(slice as *const [MaybeUninit<u8>] as *const UninitSlice) }
    }

    #[cfg(not(feature = "r2r_kanit"))]
/// Create a `&mut UninitSlice` from a pointer and a length.
    ///
    /// # Safety
    ///
    /// The caller must ensure that `ptr` references a valid memory region owned
    /// by the caller representing a byte slice for the duration of `'a`.
    ///
    /// # Examples
    ///
    /// ```
    /// use bytes::buf::UninitSlice;
    ///
    /// let bytes = b"hello world".to_vec();
    /// let ptr = bytes.as_ptr() as *mut _;
    /// let len = bytes.len();
    ///
    /// let slice = unsafe { UninitSlice::from_raw_parts_mut(ptr, len) };
    /// ```
    #[inline]
    pub unsafe fn from_raw_parts_mut<'a>(ptr: *mut u8, len: usize) -> UninitSliceMut<'a> {
        let maybe_init: &mut [MaybeUninit<u8>] =
            core::slice::from_raw_parts_mut(ptr.cast(), len);
        Self::uninit(maybe_init)
    }

    #[cfg(not(feature = "r2r_kanit"))]
/// Write a single byte at the specified offset.
    ///
    /// # Panics
    ///
    /// The function panics if `index` is out of bounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use bytes::buf::UninitSlice;
    ///
    /// let mut data = [b'f', b'o', b'o'];
    /// let slice = unsafe { UninitSlice::from_raw_parts_mut(data.as_mut_ptr(), 3) };
    ///
    /// slice.write_byte(0, b'b');
    ///
    /// assert_eq!(b"boo", &data[..]);
    /// ```
    #[inline]
    pub fn write_byte(&mut self, index: usize, byte: u8) {
        assert!(index < self.len());

        unsafe { self[index..].as_mut_ptr().write(byte) }
    }

    #[cfg(not(feature = "r2r_kanit"))]
/// Copies bytes from `src` into `self`.
    ///
    /// The length of `src` must be the same as `self`.
    ///
    /// # Panics
    ///
    /// The function panics if `src` has a different length than `self`.
    ///
    /// # Examples
    ///
    /// ```
    /// use bytes::buf::UninitSlice;
    ///
    /// let mut data = [b'f', b'o', b'o'];
    /// let slice = unsafe { UninitSlice::from_raw_parts_mut(data.as_mut_ptr(), 3) };
    ///
    /// slice.copy_from_slice(b"bar");
    ///
    /// assert_eq!(b"bar", &data[..]);
    /// ```
    #[inline]
    pub fn copy_from_slice(&mut self, src: &[u8]) {
        use core::ptr;

        assert_eq!(self.len(), src.len());

        unsafe {
            ptr::copy_nonoverlapping(src.as_ptr(), self.as_mut_ptr(), self.len());
        }
    }

    #[cfg(not(feature = "r2r_kanit"))]
/// Return a raw pointer to the slice's buffer.
    ///
    /// # Safety
    ///
    /// The caller **must not** read from the referenced memory and **must not**
    /// write **uninitialized** bytes to the slice either.
    ///
    /// # Examples
    ///
    /// ```
    /// use bytes::BufMut;
    ///
    /// let mut data = [0, 1, 2];
    /// let mut slice = &mut data[..];
    /// let ptr = BufMut::chunk_mut(&mut slice).as_mut_ptr();
    /// ```
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.0.as_mut_ptr().cast()
    }

    #[cfg(not(feature = "r2r_kanit"))]
/// Return a `&mut [MaybeUninit<u8>]` to this slice's buffer.
    ///
    /// # Safety
    ///
    /// The caller **must not** read from the referenced memory and **must not** write
    /// **uninitialized** bytes to the slice either. This is because `BufMut` implementation
    /// that created the `UninitSlice` knows which parts are initialized. Writing uninitialized
    /// bytes to the slice may cause the `BufMut` to read those bytes and trigger undefined
    /// behavior.
    ///
    /// # Examples
    ///
    /// ```
    /// use bytes::BufMut;
    ///
    /// let mut data = [0, 1, 2];
    /// let mut slice = &mut data[..];
    /// unsafe {
    ///     let uninit_slice = BufMut::chunk_mut(&mut slice).as_uninit_slice_mut();
    /// };
    /// ```
    #[inline]
    pub unsafe fn as_uninit_slice_mut(&mut self) -> &mut [MaybeUninit<u8>] {
        &mut self.0
    }

    /// Returns the number of bytes in the slice.
    ///
    /// # Examples
    ///
    /// ```
    /// use bytes::BufMut;
    ///
    /// let mut data = [0, 1, 2];
    /// let mut slice = &mut data[..];
    /// let len = BufMut::chunk_mut(&mut slice).len();
    ///
    /// assert_eq!(len, 3);
    /// ```
    #[inline]
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

#[cfg(feature = "rattle")]
#[allow(dead_code, unused_unsafe)]
impl UninitSlice {
    #[cfg(not(feature = "r2r_kanit"))]
#[inline]
    pub fn new(slice: &mut [u8]) -> UninitSliceMut<'_> {
        unsafe { {
            let count = slice.len();
            UninitSliceMut::r2r_of(::core::slice::from_raw_parts_mut(slice.as_mut_ptr() as *mut MaybeUninit < u8 >, count))
        } }
    }

    #[cfg(not(feature = "r2r_kanit"))]
#[inline]
    pub fn uninit(slice: &mut [MaybeUninit<u8>]) -> UninitSliceMut<'_> {
        unsafe { UninitSliceMut::r2r_of(slice) }
    }

    #[cfg(not(feature = "r2r_kanit"))]
fn uninit_ref(slice: &[MaybeUninit<u8>]) -> UninitSliceRef<'_> {
        unsafe { UninitSliceRef::r2r_of(slice) }
    }

    #[cfg(not(feature = "r2r_kanit"))]
#[inline]
    pub unsafe fn from_raw_parts_mut<'a>(ptr: *mut u8, len: usize) -> UninitSliceMut<'a> {
        let maybe_init: &mut [MaybeUninit<u8>] =
            core::slice::from_raw_parts_mut(ptr.cast(), len);
        UninitSlice::uninit(maybe_init)
    }
}

#[cfg(feature = "rattle")]
#[allow(dead_code, unused_unsafe)]
impl<'r2r> UninitSliceRef<'r2r> {
    #[inline]
    pub fn len(self) -> usize {
        self.0.len()
    }
}

#[cfg(feature = "rattle")]
#[allow(dead_code, unused_unsafe)]
impl UninitSliceMut<'_> {
    #[cfg(not(feature = "r2r_kanit"))]
#[inline]
    pub fn write_byte(&mut self, index: usize, byte: u8) {
        assert!(index < self.len());

        unsafe { self.r2r_index_mut(index..).as_mut_ptr().write(byte) }
    }

    #[cfg(not(feature = "r2r_kanit"))]
#[inline]
    pub fn copy_from_slice(&mut self, src: &[u8]) {
        use core::ptr;

        assert_eq!(self.len(), src.len());

        unsafe {
            ptr::copy_nonoverlapping(src.as_ptr(), self.as_mut_ptr(), self.len());
        }
    }

    #[cfg(not(feature = "r2r_kanit"))]
#[inline]
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.0.as_mut_ptr().cast()
    }

    #[cfg(not(feature = "r2r_kanit"))]
#[inline]
    pub unsafe fn as_uninit_slice_mut(&mut self) -> &mut [MaybeUninit<u8>] {
        self.r2r_slice_mut()
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.0.len()
    }
}

#[cfg(not(feature = "rattle"))]
impl fmt::Debug for UninitSlice {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt.debug_struct("UninitSlice[...]").finish()
    }
}

#[cfg(feature = "rattle")]
#[allow(unused_unsafe)]
impl<'r2r> fmt::Debug for UninitSliceRef<'r2r> {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt.debug_struct("UninitSlice[...]").finish()
    }
}

#[cfg(feature = "rattle")]
#[allow(unused_unsafe)]
impl<'r2r> fmt::Debug for UninitSliceMut<'r2r> {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt.debug_struct("UninitSlice[...]").finish()
    }
}

#[cfg(not(feature = "r2r_kanit"))]
impl<'a> From<&'a mut [u8]> for UninitSliceMut<'a> {
    fn from(slice: &'a mut [u8]) -> Self {
        UninitSlice::new(slice)
    }
}

#[cfg(not(feature = "r2r_kanit"))]
impl<'a> From<&'a mut [MaybeUninit<u8>]> for UninitSliceMut<'a> {
    fn from(slice: &'a mut [MaybeUninit<u8>]) -> Self {
        UninitSlice::uninit(slice)
    }
}

#[cfg(not(feature = "rattle"))]
macro_rules! impl_index {
    ($($t:ty),*) => {
        $(
            impl Index<$t> for UninitSlice {
                type Output = UninitSlice;

                #[inline]
                fn index(&self, index: $t) -> UninitSliceRef<'_> {
                    UninitSlice::uninit_ref(&self.0[index])
                }
            }

            impl IndexMut<$t> for UninitSlice {
                #[inline]
                fn index_mut(&mut self, index: $t) -> UninitSliceMut<'_> {
                    UninitSlice::uninit(&mut self.0[index])
                }
            }
        )*
    };
}

#[cfg(not(feature = "rattle"))]
impl_index!(
    Range<usize>,
    RangeFrom<usize>,
    RangeFull,
    RangeInclusive<usize>,
    RangeTo<usize>,
    RangeToInclusive<usize>
);
