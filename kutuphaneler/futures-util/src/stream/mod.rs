//! Asynchronous streams.
//!
//! This module contains:
//!
//! - The [`Stream`] trait, for objects that can asynchronously produce a
//!   sequence of values.
//! - The [`StreamExt`] and [`TryStreamExt`] trait, which provides adapters for
//!   chaining and composing streams.
//! - Top-level stream constructors like [`iter`](iter()) which creates a
//!   stream from an iterator.

#[cfg(feature = "alloc")]
pub use futures_core::stream::{BoxStream, LocalBoxStream};
pub use futures_core::stream::{FusedStream, Stream, TryStream};

// Extension traits and combinators

#[allow(clippy::module_inception)]
mod stream;
#[cfg(not(feature = "r2r_kanit"))]
#[allow(unreachable_pub)]
pub use self::stream::NextIfEq;
pub use self::stream::{
    All, Any, Chain, Collect, Concat, Count, Cycle, Enumerate, Filter, FilterMap, FlatMap, Flatten,
    Fold, ForEach, Fuse, Inspect, Map, Next, NextIf, Peek, PeekMut, Peekable, Scan,
    SelectNextSome, Skip, SkipWhile, StreamExt, StreamFuture, Take, TakeUntil, TakeWhile, Then,
    Unzip, Zip,
};

#[cfg(feature = "std")]
pub use self::stream::CatchUnwind;

#[cfg(feature = "alloc")]
pub use self::stream::Chunks;

#[cfg(feature = "alloc")]
pub use self::stream::ReadyChunks;

#[cfg(feature = "sink")]
#[cfg_attr(docsrs, doc(cfg(feature = "sink")))]
pub use self::stream::Forward;

#[cfg(not(feature = "rattle"))] // rattle-tr: kısmi taşıma
#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "alloc")]
pub use self::stream::{
    BufferUnordered, Buffered, FlatMapUnordered, FlattenUnordered, ForEachConcurrent,
};

#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "sink")]
#[cfg_attr(docsrs, doc(cfg(feature = "sink")))]
#[cfg(feature = "alloc")]
pub use self::stream::{ReuniteError, SplitSink, SplitStream};

mod try_stream;
pub use self::try_stream::{
    try_unfold, AndThen, ErrInto, InspectErr, InspectOk, IntoStream, MapErr, MapOk, OrElse, TryAll,
    TryAny, TryCollect, TryConcat, TryFilter, TryFilterMap, TryFlatten, TryFold, TryForEach,
    TryNext, TrySkipWhile, TryStreamExt, TryTakeWhile, TryUnfold,
};

#[cfg(feature = "io")]
#[cfg_attr(docsrs, doc(cfg(feature = "io")))]
#[cfg(feature = "std")]
pub use self::try_stream::IntoAsyncRead;

#[cfg(not(feature = "rattle"))] // rattle-tr: kısmi taşıma
#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "alloc")]
pub use self::try_stream::{
    TryBufferUnordered, TryBuffered, TryFlattenUnordered, TryForEachConcurrent,
};

#[cfg(feature = "alloc")]
pub use self::try_stream::{TryChunks, TryChunksError, TryReadyChunks, TryReadyChunksError};

// Primitive streams

mod iter;
pub use self::iter::{iter, Iter};

mod repeat;
pub use self::repeat::{repeat, Repeat};

mod repeat_with;
pub use self::repeat_with::{repeat_with, RepeatWith};

mod empty;
pub use self::empty::{empty, Empty};

mod once;
pub use self::once::{once, Once};

mod pending;
pub use self::pending::{pending, Pending};

mod poll_fn;
pub use self::poll_fn::{poll_fn, PollFn};

mod poll_immediate;
pub use self::poll_immediate::{poll_immediate, PollImmediate};

mod select;
pub use self::select::{select, Select};

mod select_with_strategy;
pub use self::select_with_strategy::{select_with_strategy, PollNext, SelectWithStrategy};

mod unfold;
pub use self::unfold::{unfold, Unfold};

#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "alloc")]
mod futures_ordered;
#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "alloc")]
pub use self::futures_ordered::FuturesOrdered;

#[cfg(any(target_has_atomic = "ptr", feature = "portable-atomic-alloc"))]
#[cfg(feature = "alloc")]
#[cfg(not(feature = "rattle"))]
pub mod futures_unordered;
#[cfg(any(target_has_atomic = "ptr", feature = "portable-atomic-alloc"))]
#[cfg(feature = "alloc")]
#[doc(inline)]
pub use self::futures_unordered::FuturesUnordered;

#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "alloc")]
pub mod select_all;
#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "alloc")]
#[doc(inline)]
pub use self::select_all::{select_all, SelectAll};

#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "alloc")]
mod abortable;
#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "alloc")]
pub use crate::abortable::{AbortHandle, AbortRegistration, Abortable, Aborted};
#[cfg(target_has_atomic = "ptr")]
#[cfg(feature = "alloc")]
pub use abortable::abortable;

// Just a helper function to ensure the streams we're returning all have the
// right implementations.
pub(crate) fn assert_stream<T, S>(stream: S) -> S
where
    S: Stream<Item = T>,
{
    stream
}

/// An unbounded set of futures.
///
/// rust2rattle: özgünündeki ham işaretçili listeler yerine güvenli kod. Eklenen iş önce `&self`'ten yazılabilen bir kez
/// yazılan hücrelerde durur, kümeye `&mut` ile ilk ulaşılınca `settled`'a geçer. Uyanan işler kilitli bir kuyruktadır.
#[cfg(feature = "rattle")]
#[allow(missing_docs)]
pub mod futures_unordered {
    use __r2r_std::collections::VecDeque;
    use __r2r_std::sync::{Mutex, OnceLock, PoisonError};
    use crate::__r2r_opt::{PinOption, of};
    use crate::task::{ArcWake, AtomicWaker, waker};
    use alloc::boxed::Box;
    use alloc::sync::{Arc, Weak};
    use alloc::vec::Vec;
    use core::fmt::{self, Debug};
    use core::iter::FromIterator;
    use core::pin::Pin;
    use core::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release, SeqCst};
    use core::sync::atomic::{AtomicBool, AtomicUsize};
    use futures_core::future::Future;
    use futures_core::stream::{FusedStream, Stream};
    use futures_core::task::{Context, Poll, Waker};
    use futures_task::{FutureObj, LocalFutureObj, LocalSpawn, Spawn, SpawnError};
    use slab::Slab;

    /// Yeri henüz belli olmayan iş.
    const NEW: usize = usize::MAX;
    const FIRST: usize = 8;

    struct Ready {
        waker: AtomicWaker,
        queue: Mutex<VecDeque<Arc<Flag>>>,
    }

    impl Ready {
        fn push(&self, flag: Arc<Flag>) {
            self.queue.lock().unwrap_or_else(PoisonError::into_inner).push_back(flag);
        }

        fn pop(&self) -> Option<Arc<Flag>> {
            self.queue.lock().unwrap_or_else(PoisonError::into_inner).pop_front()
        }
    }

    /// İşin uyandırıcısıyla paylaştığı kısım.
    struct Flag {
        slot: AtomicUsize,
        queued: AtomicBool,
        woken: AtomicBool,
        ready: Weak<Ready>,
    }

    impl ArcWake for Flag {
        fn wake_by_ref(this: &Arc<Self>) {
            let Some(ready) = this.ready.upgrade() else { return };
            this.woken.store(true, Relaxed);
            if !this.queued.swap(true, SeqCst) {
                ready.push(this.clone());
                ready.waker.wake();
            }
        }
    }

    struct Entry<Fut> {
        /// Yalnız `IntoIter` boşaltır.
        future: Pin<Box<PinOption<Fut>>>,
        flag: Arc<Flag>,
        waker: Waker,
    }

    struct Chunk<Fut> {
        slots: Vec<OnceLock<Entry<Fut>>>,
        next: OnceLock<Box<Chunk<Fut>>>,
    }

    /// `&self` ile eklenebilen, yalnız büyüyen dizi: her parça öncekinin iki katı.
    struct Incoming<Fut> {
        len: AtomicUsize,
        first: OnceLock<Box<Chunk<Fut>>>,
    }

    impl<Fut> Incoming<Fut> {
        const fn new() -> Self {
            Self { len: AtomicUsize::new(0), first: OnceLock::new() }
        }

        fn push(&self, entry: Entry<Fut>) {
            let mut at = self.len.fetch_add(1, AcqRel);
            let mut size = FIRST;
            let mut link = &self.first;
            loop {
                let chunk = link.get_or_init(|| {
                    Box::new(Chunk { slots: (0..size).map(|_| OnceLock::new()).collect(), next: OnceLock::new() })
                });
                if at < size {
                    let _ = chunk.slots[at].set(entry);
                    return;
                }
                at -= size;
                size = size.saturating_mul(2);
                link = &chunk.next;
            }
        }

        /// Sırayla içindekiler. Başka bir iş parçacığının o an yazdığı yer bitene kadar beklenir.
        fn get(&self, mut at: usize) -> &Entry<Fut> {
            let mut size = FIRST;
            let mut link = &self.first;
            loop {
                let Some(chunk) = link.get() else {
                    core::hint::spin_loop();
                    continue;
                };
                if at < size {
                    if let Some(entry) = chunk.slots[at].get() {
                        return entry;
                    }
                    core::hint::spin_loop();
                    continue;
                }
                at -= size;
                size = size.saturating_mul(2);
                link = &chunk.next;
            }
        }
    }

    /// A set of futures which may complete in any order.
    #[must_use = "streams do nothing unless polled"]
    pub struct FuturesUnordered<Fut> {
        ready: Arc<Ready>,
        incoming: Incoming<Fut>,
        settled: Slab<Entry<Fut>>,
        is_terminated: AtomicBool,
    }

    impl<Fut> Unpin for FuturesUnordered<Fut> {}

    impl Spawn for FuturesUnordered<FutureObj<'_, ()>> {
        fn spawn_obj(&self, future_obj: FutureObj<'static, ()>) -> Result<(), SpawnError> {
            self.push(future_obj);
            Ok(())
        }
    }

    impl LocalSpawn for FuturesUnordered<LocalFutureObj<'_, ()>> {
        fn spawn_local_obj(&self, future_obj: LocalFutureObj<'static, ()>) -> Result<(), SpawnError> {
            self.push(future_obj);
            Ok(())
        }
    }

    impl<Fut> Default for FuturesUnordered<Fut> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl<Fut> FuturesUnordered<Fut> {
        /// Constructs a new, empty [`FuturesUnordered`].
        pub fn new() -> Self {
            Self {
                ready: Arc::new(Ready { waker: AtomicWaker::new(), queue: Mutex::new(VecDeque::new()) }),
                incoming: Incoming::new(),
                settled: Slab::new(),
                is_terminated: AtomicBool::new(false),
            }
        }

        /// Returns the number of futures contained in the set.
        pub fn len(&self) -> usize {
            self.settled.len() + self.incoming.len.load(Acquire)
        }

        /// Returns `true` if the set contains no futures.
        pub fn is_empty(&self) -> bool {
            self.len() == 0
        }

        /// Push a future into the set.
        pub fn push(&self, future: Fut) {
            let flag = Arc::new(Flag {
                slot: AtomicUsize::new(NEW),
                queued: AtomicBool::new(true),
                woken: AtomicBool::new(false),
                ready: Arc::downgrade(&self.ready),
            });
            self.is_terminated.store(false, Relaxed);
            self.incoming.push(Entry { future: Box::pin(of(Some(future))), waker: waker(flag.clone()), flag: flag.clone() });
            self.ready.push(flag);
        }

        /// Returns an iterator that allows inspecting each future in the set.
        pub fn iter(&self) -> Iter<'_, Fut>
        where
            Fut: Unpin,
        {
            Iter(Pin::new(self).iter_pin_ref())
        }

        /// Returns an iterator that allows inspecting each future in the set.
        pub fn iter_pin_ref(self: Pin<&Self>) -> IterPinRef<'_, Fut> {
            let set = crate::__r2r_pin::get_ref(self);
            IterPinRef { left: set.incoming.len.load(Acquire), incoming: &set.incoming, settled: set.settled.iter() }
        }

        /// Returns an iterator that allows modifying each future in the set.
        pub fn iter_mut(&mut self) -> IterMut<'_, Fut>
        where
            Fut: Unpin,
        {
            IterMut(Pin::new(self).iter_pin_mut())
        }

        /// Returns an iterator that allows modifying each future in the set.
        pub fn iter_pin_mut(self: Pin<&mut Self>) -> IterPinMut<'_, Fut> {
            let set = crate::__r2r_pin::get_unpin(self);
            set.settle();
            IterPinMut { settled: set.settled.iter_mut() }
        }

        /// Clears the set, removing all futures.
        pub fn clear(&mut self) {
            *self = Self::new();
        }

        /// Yeni eklenenleri kalıcı yerlerine alır.
        fn settle(&mut self) {
            if *self.incoming.len.get_mut() == 0 {
                return;
            }
            let mut link = core::mem::replace(&mut self.incoming, Incoming::new()).first.into_inner();
            while let Some(chunk) = link {
                let Chunk { slots, next } = *chunk;
                for entry in slots.into_iter().filter_map(OnceLock::into_inner) {
                    let flag = entry.flag.clone();
                    let slot = self.settled.insert(entry);
                    flag.slot.store(slot, Release);
                }
                link = next.into_inner();
            }
        }
    }

    impl<Fut: Future> Stream for FuturesUnordered<Fut> {
        type Item = Fut::Output;

        fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
            let set = crate::__r2r_pin::get_unpin(self);
            let len = set.len();
            let mut polled = 0;
            let mut yielded = 0;

            set.ready.waker.register(cx.waker());

            loop {
                let Some(flag) = set.ready.pop() else {
                    if set.is_empty() {
                        *set.is_terminated.get_mut() = true;
                        return Poll::Ready(None);
                    }
                    return Poll::Pending;
                };
                if flag.slot.load(Acquire) == NEW {
                    set.settle();
                }
                let slot = flag.slot.load(Acquire);
                // Bitmiş bir işin geç kalmış uyandırması: yerinde artık başkası olabilir.
                let Some(entry) = set.settled.get_mut(slot) else { continue };
                if !Arc::ptr_eq(&entry.flag, &flag) {
                    continue;
                }

                flag.queued.store(false, SeqCst);
                flag.woken.store(false, Relaxed);
                let Some(future) = entry.future.as_mut().as_pin_mut() else { continue };
                let res = future.poll(&mut Context::from_waker(&entry.waker));
                polled += 1;

                match res {
                    Poll::Pending => {
                        yielded += flag.woken.load(Relaxed) as usize;
                        // If a future yields, we respect it and yield here.
                        // If all futures have been polled, we also yield here to
                        // avoid starving other tasks waiting on the executor.
                        if yielded >= 2 || polled == len {
                            cx.waker().wake_by_ref();
                            return Poll::Pending;
                        }
                    }
                    Poll::Ready(output) => {
                        flag.queued.store(true, SeqCst);
                        drop(set.settled.try_remove(slot));
                        return Poll::Ready(Some(output));
                    }
                }
            }
        }

        fn size_hint(&self) -> (usize, Option<usize>) {
            let len = self.len();
            (len, Some(len))
        }
    }

    impl<Fut> Debug for FuturesUnordered<Fut> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "FuturesUnordered {{ ... }}")
        }
    }

    impl<'a, Fut: Unpin> IntoIterator for &'a FuturesUnordered<Fut> {
        type Item = &'a Fut;
        type IntoIter = Iter<'a, Fut>;

        fn into_iter(self) -> Self::IntoIter {
            self.iter()
        }
    }

    impl<'a, Fut: Unpin> IntoIterator for &'a mut FuturesUnordered<Fut> {
        type Item = &'a mut Fut;
        type IntoIter = IterMut<'a, Fut>;

        fn into_iter(self) -> Self::IntoIter {
            self.iter_mut()
        }
    }

    impl<Fut: Unpin> IntoIterator for FuturesUnordered<Fut> {
        type Item = Fut;
        type IntoIter = IntoIter<Fut>;

        fn into_iter(mut self) -> Self::IntoIter {
            self.settle();
            IntoIter { settled: self.settled.into_iter() }
        }
    }

    impl<Fut> FromIterator<Fut> for FuturesUnordered<Fut> {
        fn from_iter<I>(iter: I) -> Self
        where
            I: IntoIterator<Item = Fut>,
        {
            let acc = Self::new();
            for item in iter {
                acc.push(item);
            }
            acc
        }
    }

    impl<Fut: Future> FusedStream for FuturesUnordered<Fut> {
        fn is_terminated(&self) -> bool {
            self.is_terminated.load(Relaxed)
        }
    }

    impl<Fut> Extend<Fut> for FuturesUnordered<Fut> {
        fn extend<I>(&mut self, iter: I)
        where
            I: IntoIterator<Item = Fut>,
        {
            for item in iter {
                self.push(item);
            }
        }
    }

    /// Mutable iterator over all futures in the unordered set.
    pub struct IterPinMut<'a, Fut> {
        settled: slab::IterMut<'a, Entry<Fut>>,
    }

    /// Mutable iterator over all futures in the unordered set.
    pub struct IterMut<'a, Fut: Unpin>(IterPinMut<'a, Fut>);

    /// Immutable iterator over all futures in the unordered set.
    pub struct IterPinRef<'a, Fut> {
        incoming: &'a Incoming<Fut>,
        left: usize,
        settled: slab::Iter<'a, Entry<Fut>>,
    }

    /// Immutable iterator over all the futures in the unordered set.
    pub struct Iter<'a, Fut: Unpin>(IterPinRef<'a, Fut>);

    /// Owned iterator over all futures in the unordered set.
    pub struct IntoIter<Fut: Unpin> {
        settled: slab::IntoIter<Entry<Fut>>,
    }

    impl<Fut: Unpin> Iterator for IntoIter<Fut> {
        type Item = Fut;

        fn next(&mut self) -> Option<Self::Item> {
            let (_, mut entry) = self.settled.next()?;
            crate::__r2r_pin::get_unpin(entry.future.as_mut()).take()
        }

        fn size_hint(&self) -> (usize, Option<usize>) {
            self.settled.size_hint()
        }
    }

    impl<Fut: Unpin> ExactSizeIterator for IntoIter<Fut> {}

    impl<'a, Fut> Iterator for IterPinMut<'a, Fut> {
        type Item = Pin<&'a mut Fut>;

        fn next(&mut self) -> Option<Self::Item> {
            let (_, entry) = self.settled.next()?;
            entry.future.as_mut().as_pin_mut()
        }

        fn size_hint(&self) -> (usize, Option<usize>) {
            self.settled.size_hint()
        }
    }

    impl<Fut> ExactSizeIterator for IterPinMut<'_, Fut> {}

    impl<'a, Fut: Unpin> Iterator for IterMut<'a, Fut> {
        type Item = &'a mut Fut;

        fn next(&mut self) -> Option<Self::Item> {
            self.0.next().map(|x| crate::__r2r_pin::get_unpin(x))
        }

        fn size_hint(&self) -> (usize, Option<usize>) {
            self.0.size_hint()
        }
    }

    impl<Fut: Unpin> ExactSizeIterator for IterMut<'_, Fut> {}

    // `Pin<Box<T>>`'den `Pin<&T>` Rattle'da yalnız `Unpin` ile.
    impl<'a, Fut: Unpin> Iterator for IterPinRef<'a, Fut> {
        type Item = Pin<&'a Fut>;

        fn next(&mut self) -> Option<Self::Item> {
            if self.left > 0 {
                self.left -= 1;
                let full: &PinOption<Fut> = &self.incoming.get(self.left).future;
                return full.as_ref().map(Pin::new);
            }
            let (_, entry) = self.settled.next()?;
            let full: &PinOption<Fut> = &entry.future;
            full.as_ref().map(Pin::new)
        }

        fn size_hint(&self) -> (usize, Option<usize>) {
            let len = self.left + self.settled.len();
            (len, Some(len))
        }
    }

    impl<Fut: Unpin> ExactSizeIterator for IterPinRef<'_, Fut> {}

    impl<'a, Fut: Unpin> Iterator for Iter<'a, Fut> {
        type Item = &'a Fut;

        fn next(&mut self) -> Option<Self::Item> {
            self.0.next().map(|x| crate::__r2r_pin::get_ref(x))
        }

        fn size_hint(&self) -> (usize, Option<usize>) {
            self.0.size_hint()
        }
    }

    impl<Fut: Unpin> ExactSizeIterator for Iter<'_, Fut> {}

    impl<Fut> Debug for IterPinMut<'_, Fut> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("IterPinMut").field("len", &self.len()).finish()
        }
    }

    impl<Fut: Unpin> Debug for IterMut<'_, Fut> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_tuple("IterMut").field(&self.0).finish()
        }
    }

    impl<Fut> Debug for IterPinRef<'_, Fut> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("IterPinRef").field("len", &(self.left + self.settled.len())).finish()
        }
    }

    impl<Fut: Unpin> Debug for Iter<'_, Fut> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_tuple("Iter").field(&self.0).finish()
        }
    }

    impl<Fut: Unpin> Debug for IntoIter<Fut> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("IntoIter").field("len", &self.len()).finish()
        }
    }
}
