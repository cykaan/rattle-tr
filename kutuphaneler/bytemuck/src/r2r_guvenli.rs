//! rust2rattle: bytemuck'ın Rattle'daki güvenli karşılığı. Rust derlemesinde bu dosya yoktur.
//!
//! bytemuck bir tipin belleğini başka bir tip gibi gösterir; bu Rattle'da elle kanıt ister. Burada her tip iki şeyi söyler:
//! baytlarını nasıl yazıp okuduğunu (değerle çalışan işlevler: `cast`, `pod_read_unaligned`) ve hangi temel tipten oluştuğunu
//! (`Unit`: `[[f32; 4]; 4]` için `f32`). Başvuruyla çalışan işlevler (`cast_slice`, `bytes_of`) yalnız aynı temel tip arasında
//! çevirir; `&[u32]` → `&[u8]` derlenmez.

use crate::PodCastError;
use core::cell::{Cell, UnsafeCell};
use core::cmp::Reverse;
use core::marker::{PhantomData, PhantomPinned};
use core::mem::{ManuallyDrop, size_of};
use core::num::*;
use core::ptr::NonNull;
use r2r_alloc::vec::Vec;

/// What a type is made of. Under Rattle this is how values and references are converted, without `unsafe`.
pub trait Parts: Copy + 'static {
    /// The type that is left when all arrays are taken apart.
    type Unit: Copy + 'static;
    /// The units of a slice.
    fn units(all: &[Self]) -> &[Self::Unit];
    /// The other way around: `None` if units are left over.
    fn of_units(all: &[Self::Unit]) -> Option<&[Self]>;
    /// Like `units`.
    fn units_mut(all: &mut [Self]) -> &mut [Self::Unit];
    /// Like `of_units`.
    fn of_units_mut(all: &mut [Self::Unit]) -> Option<&mut [Self]>;
    /// Appends the value's bytes, in memory order.
    fn put(&self, out: &mut Vec<u8>);
}

/// A type that can be read from any bytes. `bytes` has as many as the type's size.
pub trait FromParts: Parts {
    /// Reads the value.
    fn get(bytes: &[u8]) -> Self;
}

/// See the original's documentation. Safe here: each type says what its zero is.
pub trait Zeroable: Sized {
    /// The value whose bytes are all zero.
    fn zeroed() -> Self;
}

/// Types of which `Option` is zero when it is `None`.
pub trait ZeroableInOption: Sized {}
impl<T: ZeroableInOption> Zeroable for Option<T> {
    fn zeroed() -> Self {
        None
    }
}

/// See the original's documentation.
pub trait Pod: Zeroable + FromParts {}
/// See the original's documentation.
pub trait AnyBitPattern: Zeroable + FromParts {}
impl<T: Pod> AnyBitPattern for T {}
/// See the original's documentation.
pub trait NoUninit: Parts {}
impl<T: Pod> NoUninit for T {}

macro_rules! whole {
    ($t:ty) => {
        type Unit = $t;
        fn units(all: &[$t]) -> &[$t] {
            all
        }
        fn of_units(all: &[$t]) -> Option<&[$t]> {
            Some(all)
        }
        fn units_mut(all: &mut [$t]) -> &mut [$t] {
            all
        }
        fn of_units_mut(all: &mut [$t]) -> Option<&mut [$t]> {
            Some(all)
        }
    };
}

macro_rules! numbers {
    ($($t:ident $zero:literal)*) => {$(
        impl Parts for $t {
            whole!($t);
            fn put(&self, out: &mut Vec<u8>) {
                out.extend_from_slice(&self.to_ne_bytes());
            }
        }
        impl FromParts for $t {
            fn get(bytes: &[u8]) -> $t {
                let mut own = [0u8; size_of::<$t>()];
                own.copy_from_slice(bytes);
                <$t>::from_ne_bytes(own)
            }
        }
        impl Zeroable for $t {
            fn zeroed() -> $t {
                $zero
            }
        }
        impl Pod for $t {}
    )*};
}
numbers!(u8 0 i8 0 u16 0 i16 0 u32 0 i32 0 u64 0 i64 0 usize 0 isize 0 u128 0 i128 0 f32 0.0 f64 0.0);

macro_rules! nonzeros {
    ($($t:ident $n:ident)*) => {$(
        impl Parts for $t {
            whole!($t);
            fn put(&self, out: &mut Vec<u8>) {
                self.get().put(out);
            }
        }
        impl NoUninit for $t {}
        impl ZeroableInOption for $t {}
        impl PodInOption for $t {
            fn put_option(it: Option<$t>, out: &mut Vec<u8>) {
                match it {
                    Some(it) => it.get().put(out),
                    None => <$n>::zeroed().put(out),
                }
            }
            fn get_option(bytes: &[u8]) -> Option<$t> {
                <$t>::new(<$n as FromParts>::get(bytes))
            }
        }
        impl checked::CheckedBitPattern for $t {
            type Bits = $n;
            fn is_valid_bit_pattern(bits: &$n) -> bool {
                *bits != 0
            }
            fn from_valid(bits: $n) -> Option<$t> {
                <$t>::new(bits)
            }
        }
    )*};
}
nonzeros!(
    NonZeroU8 u8 NonZeroI8 i8 NonZeroU16 u16 NonZeroI16 i16 NonZeroU32 u32 NonZeroI32 i32 NonZeroU64 u64 NonZeroI64 i64
    NonZeroU128 u128 NonZeroI128 i128 NonZeroUsize usize NonZeroIsize isize
);

/// See the original's documentation. Each type says how its `Option` is read and written.
pub trait PodInOption: ZeroableInOption + Copy + 'static {
    /// Appends the bytes of an `Option`.
    fn put_option(it: Option<Self>, out: &mut Vec<u8>);
    /// Reads an `Option`.
    fn get_option(bytes: &[u8]) -> Option<Self>;
}
impl<T: PodInOption> Parts for Option<T> {
    whole!(Option<T>);
    fn put(&self, out: &mut Vec<u8>) {
        T::put_option(*self, out);
    }
}
impl<T: PodInOption> FromParts for Option<T> {
    fn get(bytes: &[u8]) -> Self {
        T::get_option(bytes)
    }
}
impl<T: PodInOption> Pod for Option<T> {}

impl Parts for bool {
    whole!(bool);
    fn put(&self, out: &mut Vec<u8>) {
        out.push(*self as u8);
    }
}
impl NoUninit for bool {}
impl Zeroable for bool {
    fn zeroed() -> bool {
        false
    }
}
impl Parts for char {
    whole!(char);
    fn put(&self, out: &mut Vec<u8>) {
        (*self as u32).put(out);
    }
}
impl NoUninit for char {}
impl Zeroable for char {
    fn zeroed() -> char {
        '\0'
    }
}

impl Parts for () {
    whole!(());
    fn put(&self, _: &mut Vec<u8>) {}
}
impl FromParts for () {
    fn get(_: &[u8]) {}
}
impl Zeroable for () {
    fn zeroed() {}
}
impl Pod for () {}

impl<T: 'static> Parts for PhantomData<T> {
    whole!(PhantomData<T>);
    fn put(&self, _: &mut Vec<u8>) {}
}
impl<T: 'static> FromParts for PhantomData<T> {
    fn get(_: &[u8]) -> Self {
        PhantomData
    }
}
impl<T> Zeroable for PhantomData<T> {
    fn zeroed() -> Self {
        PhantomData
    }
}
impl<T: 'static> Pod for PhantomData<T> {}
impl Zeroable for PhantomPinned {
    fn zeroed() -> Self {
        PhantomPinned
    }
}

#[cfg(not(feature = "r2r_kanit"))]
impl<T: Pod> Parts for Wrapping<T> {
    whole!(Wrapping<T>);
    fn put(&self, out: &mut Vec<u8>) {
        self.0.put(out);
    }
}

#[cfg(feature = "r2r_kanit")]
impl<T: Pod + 'static> Parts for Wrapping<T> {
    whole!(Wrapping<T>);
    fn put(&self, out: &mut Vec<u8>) {
        self.0.put(out);
    }
}
impl<T: Pod> FromParts for Wrapping<T> {
    fn get(bytes: &[u8]) -> Self {
        Wrapping(T::get(bytes))
    }
}
impl<T: Zeroable> Zeroable for Wrapping<T> {
    fn zeroed() -> Self {
        Wrapping(T::zeroed())
    }
}
impl<T: Pod> Pod for Wrapping<T> {}

impl<T: Parts, const N: usize> Parts for [T; N] {
    type Unit = T::Unit;
    fn units(all: &[[T; N]]) -> &[T::Unit] {
        T::units(all.as_flattened())
    }
    fn of_units(all: &[T::Unit]) -> Option<&[[T; N]]> {
        let all = T::of_units(all)?;
        if N == 0 {
            return if all.is_empty() { Some(&[]) } else { None };
        }
        let (arrays, rest) = all.as_chunks::<N>();
        if rest.is_empty() { Some(arrays) } else { None }
    }
    fn units_mut(all: &mut [[T; N]]) -> &mut [T::Unit] {
        T::units_mut(all.as_flattened_mut())
    }
    fn of_units_mut(all: &mut [T::Unit]) -> Option<&mut [[T; N]]> {
        let all = T::of_units_mut(all)?;
        if N == 0 {
            return if all.is_empty() { Some(&mut []) } else { None };
        }
        let (arrays, rest) = all.as_chunks_mut::<N>();
        if rest.is_empty() { Some(arrays) } else { None }
    }
    fn put(&self, out: &mut Vec<u8>) {
        for it in self {
            it.put(out);
        }
    }
}
impl<T: FromParts, const N: usize> FromParts for [T; N] {
    fn get(bytes: &[u8]) -> [T; N] {
        let size = size_of::<T>();
        core::array::from_fn(|i| T::get(&bytes[i * size..][..size]))
    }
}
impl<T: Zeroable, const N: usize> Zeroable for [T; N] {
    fn zeroed() -> [T; N] {
        core::array::from_fn(|_| T::zeroed())
    }
}
impl<T: Pod, const N: usize> Pod for [T; N] {}

macro_rules! wrapped {
    ($($t:ident)*) => {$(
        impl<T: Zeroable> Zeroable for $t<T> {
            fn zeroed() -> Self {
                $t::new(T::zeroed())
            }
        }
    )*};
}
wrapped!(ManuallyDrop UnsafeCell Cell);
impl<T: Zeroable> Zeroable for Reverse<T> {
    fn zeroed() -> Self {
        Reverse(T::zeroed())
    }
}
impl<T> Zeroable for *mut T {
    fn zeroed() -> Self {
        core::ptr::null_mut()
    }
}
impl<T> Zeroable for *const T {
    fn zeroed() -> Self {
        core::ptr::null()
    }
}

macro_rules! tuples {
    ($(($($t:ident)*))*) => {$(
        impl<$($t: Zeroable),*> Zeroable for ($($t,)*) {
            fn zeroed() -> Self {
                ($($t::zeroed(),)*)
            }
        }
    )*};
}
tuples!((A) (A B) (A B C) (A B C D) (A B C D E) (A B C D E F) (A B C D E F G) (A B C D E F G H));

impl<T> ZeroableInOption for NonNull<T> {}
impl<T> ZeroableInOption for &T {}
impl<T> ZeroableInOption for &mut T {}
macro_rules! functions {
    ($(($($t:ident)*))*) => {$(
        impl<$($t,)* R> ZeroableInOption for fn($($t),*) -> R {}
    )*};
}
functions!(() (A) (A B) (A B C) (A B C D) (A B C D E) (A B C D E F) (A B C D E F G) (A B C D E F G H) (A B C D E F G H I) (A B C D E F G H I J) (A B C D E F G H I J K) (A B C D E F G H I J K L) (A B C D E F G H I J K L M));

/// See the original's documentation. Each type says how it is converted.
pub trait Contiguous: Copy + 'static {
    /// The integer that the type is.
    type Int: Copy + Ord;
    /// The largest value.
    const MAX_VALUE: Self::Int;
    /// The smallest value.
    const MIN_VALUE: Self::Int;
    /// The value, if the integer is within bounds.
    fn from_integer(value: Self::Int) -> Option<Self>;
    /// The value's integer.
    fn into_integer(self) -> Self::Int;
}
macro_rules! contiguous {
    ($($t:ident)*) => {$(
        impl Contiguous for $t {
            type Int = $t;
            const MAX_VALUE: $t = <$t>::MAX;
            const MIN_VALUE: $t = <$t>::MIN;
            fn from_integer(value: $t) -> Option<$t> {
                Some(value)
            }
            fn into_integer(self) -> $t {
                self
            }
        }
    )*};
}
contiguous!(u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize);
macro_rules! contiguous_nonzero {
    ($($t:ident $n:ident)*) => {$(
        impl Contiguous for $t {
            type Int = $n;
            const MAX_VALUE: $n = <$n>::MAX;
            const MIN_VALUE: $n = 1;
            fn from_integer(value: $n) -> Option<$t> {
                <$t>::new(value)
            }
            fn into_integer(self) -> $n {
                self.get()
            }
        }
    )*};
}
contiguous_nonzero!(NonZeroU8 u8 NonZeroU16 u16 NonZeroU32 u32 NonZeroU64 u64 NonZeroU128 u128 NonZeroUsize usize);
impl Contiguous for bool {
    type Int = u8;
    const MAX_VALUE: u8 = 1;
    const MIN_VALUE: u8 = 0;
    fn from_integer(value: u8) -> Option<bool> {
        match value {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
    fn into_integer(self) -> u8 {
        self as u8
    }
}

#[cold]
fn stop<E: core::fmt::Display>(what: &str, err: E) -> ! {
    panic!("{what}>{err}")
}

fn open<T, E: core::fmt::Display>(what: &str, it: Result<T, E>) -> T {
    match it {
        Ok(it) => it,
        Err(err) => stop(what, err),
    }
}

/// See the original's documentation.
pub fn try_cast<A: NoUninit, B: AnyBitPattern>(a: A) -> Result<B, PodCastError> {
    if size_of::<A>() != size_of::<B>() {
        return Err(PodCastError::SizeMismatch);
    }
    let mut bytes = Vec::with_capacity(size_of::<A>());
    a.put(&mut bytes);
    Ok(B::get(&bytes))
}
/// See the original's documentation.
pub fn cast<A: NoUninit, B: AnyBitPattern>(a: A) -> B {
    open("cast", try_cast(a))
}
/// See the original's documentation.
pub fn try_pod_read_unaligned<T: AnyBitPattern>(bytes: &[u8]) -> Result<T, PodCastError> {
    if bytes.len() != size_of::<T>() {
        return Err(PodCastError::SizeMismatch);
    }
    Ok(T::get(bytes))
}
/// See the original's documentation.
pub fn pod_read_unaligned<T: AnyBitPattern>(bytes: &[u8]) -> T {
    open("pod_read_unaligned", try_pod_read_unaligned(bytes))
}
/// See the original's documentation.
pub fn write_zeroes<T: Zeroable>(target: &mut T) {
    *target = T::zeroed();
}
/// See the original's documentation.
pub fn fill_zeroes<T: Zeroable>(slice: &mut [T]) {
    for it in slice {
        *it = T::zeroed();
    }
}

fn slice<A: Parts, B: Parts<Unit = A::Unit>>(a: &[A]) -> Result<&[B], PodCastError> {
    B::of_units(A::units(a)).ok_or(PodCastError::OutputSliceWouldHaveSlop)
}
fn slice_mut<A: Parts, B: Parts<Unit = A::Unit>>(a: &mut [A]) -> Result<&mut [B], PodCastError> {
    B::of_units_mut(A::units_mut(a)).ok_or(PodCastError::OutputSliceWouldHaveSlop)
}
fn only<A: Parts, B: Parts<Unit = A::Unit>>(a: &[A]) -> Result<&B, PodCastError> {
    match slice::<A, B>(a) {
        Ok([it]) => Ok(it),
        _ => Err(PodCastError::SizeMismatch),
    }
}
fn only_mut<A: Parts, B: Parts<Unit = A::Unit>>(a: &mut [A]) -> Result<&mut B, PodCastError> {
    match slice_mut::<A, B>(a) {
        Ok([it]) => Ok(it),
        _ => Err(PodCastError::SizeMismatch),
    }
}

/// See the original's documentation.
pub fn bytes_of<T: NoUninit + Parts<Unit = u8>>(t: &T) -> &[u8] {
    T::units(core::slice::from_ref(t))
}
/// See the original's documentation.
pub fn bytes_of_mut<T: NoUninit + AnyBitPattern + Parts<Unit = u8>>(t: &mut T) -> &mut [u8] {
    T::units_mut(core::slice::from_mut(t))
}
/// See the original's documentation.
pub fn try_from_bytes<T: AnyBitPattern + Parts<Unit = u8>>(s: &[u8]) -> Result<&T, PodCastError> {
    only(s)
}
/// See the original's documentation.
pub fn from_bytes<T: AnyBitPattern + Parts<Unit = u8>>(s: &[u8]) -> &T {
    open("from_bytes", try_from_bytes(s))
}
/// See the original's documentation.
pub fn try_from_bytes_mut<T: NoUninit + AnyBitPattern + Parts<Unit = u8>>(s: &mut [u8]) -> Result<&mut T, PodCastError> {
    only_mut(s)
}
/// See the original's documentation.
pub fn from_bytes_mut<T: NoUninit + AnyBitPattern + Parts<Unit = u8>>(s: &mut [u8]) -> &mut T {
    open("from_bytes_mut", try_from_bytes_mut(s))
}
/// See the original's documentation.
pub fn try_cast_ref<A: NoUninit, B: AnyBitPattern + Parts<Unit = A::Unit>>(a: &A) -> Result<&B, PodCastError> {
    only(core::slice::from_ref(a))
}
/// See the original's documentation.
pub fn cast_ref<A: NoUninit, B: AnyBitPattern + Parts<Unit = A::Unit>>(a: &A) -> &B {
    open("cast_ref", try_cast_ref(a))
}
/// See the original's documentation.
pub fn try_cast_mut<A: NoUninit + AnyBitPattern, B: NoUninit + AnyBitPattern + Parts<Unit = A::Unit>>(a: &mut A) -> Result<&mut B, PodCastError> {
    only_mut(core::slice::from_mut(a))
}
/// See the original's documentation.
pub fn cast_mut<A: NoUninit + AnyBitPattern, B: NoUninit + AnyBitPattern + Parts<Unit = A::Unit>>(a: &mut A) -> &mut B {
    open("cast_mut", try_cast_mut(a))
}
/// See the original's documentation.
pub fn try_cast_slice<A: NoUninit, B: AnyBitPattern + Parts<Unit = A::Unit>>(a: &[A]) -> Result<&[B], PodCastError> {
    slice(a)
}
/// See the original's documentation.
pub fn cast_slice<A: NoUninit, B: AnyBitPattern + Parts<Unit = A::Unit>>(a: &[A]) -> &[B] {
    open("cast_slice", try_cast_slice(a))
}
/// See the original's documentation.
pub fn try_cast_slice_mut<A: NoUninit + AnyBitPattern, B: NoUninit + AnyBitPattern + Parts<Unit = A::Unit>>(a: &mut [A]) -> Result<&mut [B], PodCastError> {
    slice_mut(a)
}
/// See the original's documentation.
pub fn cast_slice_mut<A: NoUninit + AnyBitPattern, B: NoUninit + AnyBitPattern + Parts<Unit = A::Unit>>(a: &mut [A]) -> &mut [B] {
    open("cast_slice_mut", try_cast_slice_mut(a))
}

/// See the original's documentation.
pub mod checked {
    use super::{AnyBitPattern, NoUninit, Parts, open};
    use crate::PodCastError;

    /// See the original's documentation. Each type says how it is made from its bits.
    pub trait CheckedBitPattern: Copy {
        /// The type that any bits are fine for.
        type Bits: AnyBitPattern;
        /// Whether the bits are a value.
        fn is_valid_bit_pattern(bits: &Self::Bits) -> bool;
        /// The value, or `None` if the bits are none.
        fn from_valid(bits: Self::Bits) -> Option<Self>;
    }
    impl<T: AnyBitPattern> CheckedBitPattern for T {
        type Bits = T;
        fn is_valid_bit_pattern(_: &T) -> bool {
            true
        }
        fn from_valid(bits: T) -> Option<T> {
            Some(bits)
        }
    }
    impl CheckedBitPattern for char {
        type Bits = u32;
        fn is_valid_bit_pattern(bits: &u32) -> bool {
            char::from_u32(*bits).is_some()
        }
        fn from_valid(bits: u32) -> Option<char> {
            char::from_u32(bits)
        }
    }
    impl CheckedBitPattern for bool {
        type Bits = u8;
        fn is_valid_bit_pattern(bits: &u8) -> bool {
            *bits < 2
        }
        fn from_valid(bits: u8) -> Option<bool> {
            match bits {
                0 => Some(false),
                1 => Some(true),
                _ => None,
            }
        }
    }

    /// See the original's documentation.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum CheckedCastError {
        /// An error occurred during a true-[`Pod`](crate::Pod) cast.
        PodCastError(PodCastError),
        /// The bits are no value of the type.
        InvalidBitPattern,
    }
    impl core::fmt::Display for CheckedCastError {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            write!(f, "{:?}", self)
        }
    }
    impl From<PodCastError> for CheckedCastError {
        fn from(err: PodCastError) -> CheckedCastError {
            CheckedCastError::PodCastError(err)
        }
    }

    /// See the original's documentation.
    pub fn try_cast<A: NoUninit, B: CheckedBitPattern>(a: A) -> Result<B, CheckedCastError> {
        B::from_valid(super::try_cast(a)?).ok_or(CheckedCastError::InvalidBitPattern)
    }
    /// See the original's documentation.
    pub fn cast<A: NoUninit, B: CheckedBitPattern>(a: A) -> B {
        open("cast", try_cast(a))
    }
    /// See the original's documentation.
    pub fn try_pod_read_unaligned<T: CheckedBitPattern>(bytes: &[u8]) -> Result<T, CheckedCastError> {
        T::from_valid(super::try_pod_read_unaligned(bytes)?).ok_or(CheckedCastError::InvalidBitPattern)
    }
    /// See the original's documentation.
    pub fn pod_read_unaligned<T: CheckedBitPattern>(bytes: &[u8]) -> T {
        open("pod_read_unaligned", try_pod_read_unaligned(bytes))
    }
    // Aynı temel tipten gelen her değer zaten geçerlidir; ayrıca bakmaya gerek yok.
    /// See the original's documentation.
    pub fn try_cast_ref<A: NoUninit, B: CheckedBitPattern + Parts<Unit = A::Unit>>(a: &A) -> Result<&B, CheckedCastError> {
        Ok(super::only(core::slice::from_ref(a))?)
    }
    /// See the original's documentation.
    pub fn cast_ref<A: NoUninit, B: CheckedBitPattern + Parts<Unit = A::Unit>>(a: &A) -> &B {
        open("cast_ref", try_cast_ref(a))
    }
    /// See the original's documentation.
    pub fn try_cast_slice<A: NoUninit, B: CheckedBitPattern + Parts<Unit = A::Unit>>(a: &[A]) -> Result<&[B], CheckedCastError> {
        Ok(super::slice(a)?)
    }
    /// See the original's documentation.
    pub fn cast_slice<A: NoUninit, B: CheckedBitPattern + Parts<Unit = A::Unit>>(a: &[A]) -> &[B] {
        open("cast_slice", try_cast_slice(a))
    }
    /// See the original's documentation.
    pub fn try_cast_mut<A: NoUninit + AnyBitPattern, B: CheckedBitPattern + NoUninit + Parts<Unit = A::Unit>>(a: &mut A) -> Result<&mut B, CheckedCastError> {
        Ok(super::only_mut(core::slice::from_mut(a))?)
    }
    /// See the original's documentation.
    pub fn cast_mut<A: NoUninit + AnyBitPattern, B: CheckedBitPattern + NoUninit + Parts<Unit = A::Unit>>(a: &mut A) -> &mut B {
        open("cast_mut", try_cast_mut(a))
    }
    /// See the original's documentation.
    pub fn try_cast_slice_mut<A: NoUninit + AnyBitPattern, B: CheckedBitPattern + NoUninit + Parts<Unit = A::Unit>>(a: &mut [A]) -> Result<&mut [B], CheckedCastError> {
        Ok(super::slice_mut(a)?)
    }
    /// See the original's documentation.
    pub fn cast_slice_mut<A: NoUninit + AnyBitPattern, B: CheckedBitPattern + NoUninit + Parts<Unit = A::Unit>>(a: &mut [A]) -> &mut [B] {
        open("cast_slice_mut", try_cast_slice_mut(a))
    }
    /// See the original's documentation.
    pub fn try_from_bytes<T: CheckedBitPattern + Parts<Unit = u8>>(s: &[u8]) -> Result<&T, CheckedCastError> {
        Ok(super::only(s)?)
    }
    /// See the original's documentation.
    pub fn from_bytes<T: CheckedBitPattern + Parts<Unit = u8>>(s: &[u8]) -> &T {
        open("from_bytes", try_from_bytes(s))
    }
    /// See the original's documentation.
    pub fn try_from_bytes_mut<T: CheckedBitPattern + NoUninit + Parts<Unit = u8>>(s: &mut [u8]) -> Result<&mut T, CheckedCastError> {
        Ok(super::only_mut(s)?)
    }
    /// See the original's documentation.
    pub fn from_bytes_mut<T: CheckedBitPattern + NoUninit + Parts<Unit = u8>>(s: &mut [u8]) -> &mut T {
        open("from_bytes_mut", try_from_bytes_mut(s))
    }
}
