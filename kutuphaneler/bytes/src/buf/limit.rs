use crate::buf::{UninitSlice, UninitSliceMut};
use crate::BufMut;

use core::cmp;

/// A `BufMut` adapter which limits the amount of bytes that can be written
/// to an underlying buffer.
#[derive(Debug)]
pub struct Limit<T> {
    inner: T,
    limit: usize,
}

pub(super) fn new<T>(inner: T, limit: usize) -> Limit<T> {
    Limit { inner, limit }
}

impl<T> Limit<T> {
    /// Consumes this `Limit`, returning the underlying value.
    pub fn into_inner(self) -> T {
        self.inner
    }

    /// Gets a reference to the underlying `BufMut`.
    ///
    /// It is inadvisable to directly write to the underlying `BufMut`.
    pub fn get_ref(&self) -> &T {
        &self.inner
    }

    /// Gets a mutable reference to the underlying `BufMut`.
    ///
    /// It is inadvisable to directly write to the underlying `BufMut`.
    pub fn get_mut(&mut self) -> &mut T {
        &mut self.inner
    }

    /// Returns the maximum number of bytes that can be written
    ///
    /// # Note
    ///
    /// If the inner `BufMut` has fewer bytes than indicated by this method then
    /// that is the actual number of available bytes.
    pub fn limit(&self) -> usize {
        self.limit
    }

    /// Sets the maximum number of bytes that can be written.
    ///
    /// # Note
    ///
    /// If the inner `BufMut` has fewer bytes than `lim` then that is the actual
    /// number of available bytes.
    pub fn set_limit(&mut self, lim: usize) {
        self.limit = lim
    }
}

unsafe impl<T: BufMut> BufMut for Limit<T> {
    fn remaining_mut(&self) -> usize {
        cmp::min(self.inner.remaining_mut(), self.limit)
    }

    #[cfg(not(feature = "r2r_kanit"))]
fn chunk_mut(&mut self) -> UninitSliceMut<'_> {
        #[allow(unused_mut)] // rattle-tr: Rattle'da bağ bir yapı
        let mut bytes = self.inner.chunk_mut();
        let end = cmp::min(bytes.len(), self.limit);
        bytes.r2r_into_index_mut(..end)
    }

    #[cfg(not(feature = "r2r_kanit"))]
unsafe fn advance_mut(&mut self, cnt: usize) {
        assert!(cnt <= self.limit);
        self.inner.advance_mut(cnt);
        self.limit -= cnt;
    }

    #[cfg(feature = "r2r_kanit")]
    #[inline]
    fn r2r_put_part(&mut self, src: &[u8]) -> usize {
let end = cmp::min(src.len(), self.limit);
let cnt = self.inner.r2r_put_part(&src[..end]);
self.limit -= cnt;
cnt
}
}
