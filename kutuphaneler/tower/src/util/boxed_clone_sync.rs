use super::ServiceExt;
use futures_util::future::BoxFuture;
use std::{
    fmt,
    task::{Context, Poll},
};
use tower_layer::{layer_fn, LayerFn};
use tower_service::Service;

/// A [`Clone`] + [`Send`] + [`Sync`] boxed [`Service`].
///
/// [`BoxCloneSyncService`] turns a service into a trait object, allowing the
/// response future type to be dynamic, and allowing the service to be cloned and shared.
///
/// This is similar to [`BoxCloneService`](super::BoxCloneService) except the resulting
/// service implements [`Sync`].
#[cfg(not(feature = "rattle"))]
pub struct BoxCloneSyncService<T, U, E>(
    Box<
        dyn CloneService<T, Response = U, Error = E, Future = BoxFuture<'static, Result<U, E>>>
            + Send
            + Sync,
    >,
);

#[cfg(not(feature = "rattle"))]
impl<T, U, E> BoxCloneSyncService<T, U, E> {
    /// Create a new `BoxCloneSyncService`.
    pub fn new<S>(inner: S) -> Self
    where
        S: Service<T, Response = U, Error = E> + Clone + Send + Sync + 'static,
        S::Future: Send + 'static,
    {
        let inner = inner.map_future(|f| Box::pin(f) as _);
        BoxCloneSyncService(Box::new(inner))
    }

    /// Returns a [`Layer`] for wrapping a [`Service`] in a [`BoxCloneSyncService`]
    /// middleware.
    ///
    /// [`Layer`]: crate::Layer
    pub fn layer<S>() -> LayerFn<fn(S) -> Self>
    where
        S: Service<T, Response = U, Error = E> + Clone + Send + Sync + 'static,
        S::Future: Send + 'static,
    {
        layer_fn(Self::new)
    }
}

#[cfg(feature = "rattle")]
impl<T: 'static, U: 'static, E: 'static> BoxCloneSyncService<T, U, E> {
    /// Create a new `BoxCloneSyncService`.
    pub fn new<S>(inner: S) -> Self
    where
        S: Service<T, Response = U, Error = E> + Clone + Send + Sync + 'static,
        S::Future: Send + 'static,
    {
        let inner = inner.map_future(|f| Box::pin(f) as _);
        BoxCloneSyncService(Box::new(inner))
    }

    /// Returns a [`Layer`] for wrapping a [`Service`] in a [`BoxCloneSyncService`]
    /// middleware.
    ///
    /// [`Layer`]: crate::Layer
    pub fn layer<S>() -> LayerFn<fn(S) -> Self>
    where
        S: Service<T, Response = U, Error = E> + Clone + Send + Sync + 'static,
        S::Future: Send + 'static,
    {
        layer_fn(Self::new)
    }
}

#[cfg(not(feature = "rattle"))]
impl<T, U, E> Service<T> for BoxCloneSyncService<T, U, E> {
    type Response = U;
    type Error = E;
    type Future = BoxFuture<'static, Result<U, E>>;

    #[inline]
    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), E>> {
        self.0.poll_ready(cx)
    }

    #[inline]
    fn call(&mut self, request: T) -> Self::Future {
        self.0.call(request)
    }
}

#[cfg(not(feature = "rattle"))]
impl<T, U, E> Clone for BoxCloneSyncService<T, U, E> {
    fn clone(&self) -> Self {
        Self(self.0.clone_box())
    }
}

#[cfg(not(feature = "rattle"))]
trait CloneService<R>: Service<R> {
    fn clone_box(
        &self,
    ) -> Box<
        dyn CloneService<R, Response = Self::Response, Error = Self::Error, Future = Self::Future>
            + Send
            + Sync,
    >;
}

#[cfg(not(feature = "rattle"))]
impl<R, T> CloneService<R> for T
where
    T: Service<R> + Send + Sync + Clone + 'static,
{
    fn clone_box(
        &self,
    ) -> Box<
        dyn CloneService<R, Response = T::Response, Error = T::Error, Future = T::Future>
            + Send
            + Sync,
    > {
        Box::new(self.clone())
    }
}

impl<T, U, E> fmt::Debug for BoxCloneSyncService<T, U, E> {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
        fmt.debug_struct("BoxCloneSyncService").finish()
    }
}

#[cfg(feature = "rattle")]
use std::future::Future;
#[cfg(feature = "rattle")]
use std::pin::Pin;

// rust2rattle: kopyalayan trait kendi `dyn`'ini değil `BoxCloneSyncService`'i döndürür.
#[cfg(feature = "rattle")]
type Response<U, E> = Pin<Box<dyn Future<Output = Result<U, E>> + Send>>;

/// A [`Clone`] + [`Send`] boxed [`Service`].
#[cfg(feature = "rattle")]
pub struct BoxCloneSyncService<T, U, E>(Box<dyn CloneService<T, U, E> + Send + Sync>);

#[cfg(feature = "rattle")]
trait CloneService<T, U, E> {
    fn ready_box(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), E>>;
    fn call_box(&mut self, request: T) -> Response<U, E>;
    fn clone_box(&self) -> BoxCloneSyncService<T, U, E>;
}

#[cfg(feature = "rattle")]
impl<S, T, U, E> CloneService<T, U, E> for S
where
    S: Service<T, Response = U, Error = E, Future = Response<U, E>> + Clone + Send + Sync + 'static,
    T: 'static,
    U: 'static,
    E: 'static,
{
    fn ready_box(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), E>> {
        self.poll_ready(cx)
    }

    fn call_box(&mut self, request: T) -> Response<U, E> {
        self.call(request)
    }

    fn clone_box(&self) -> BoxCloneSyncService<T, U, E> {
        BoxCloneSyncService(Box::new(self.clone()))
    }
}

#[cfg(feature = "rattle")]
impl<T, U, E> Service<T> for BoxCloneSyncService<T, U, E> {
    type Response = U;
    type Error = E;
    type Future = Response<U, E>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), E>> {
        (*self.0).ready_box(cx)
    }

    fn call(&mut self, request: T) -> Self::Future {
        (*self.0).call_box(request)
    }
}

#[cfg(feature = "rattle")]
impl<T, U, E> Clone for BoxCloneSyncService<T, U, E> {
    fn clone(&self) -> Self {
        (*self.0).clone_box()
    }
}
