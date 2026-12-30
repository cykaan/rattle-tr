use crate::BodyExt as _;

use bytes::Buf;
use http_body::{Body, Frame, SizeHint};
use std::{
    fmt,
    pin::Pin,
    task::{Context, Poll},
};

#[cfg(not(feature = "rattle"))]
/// A boxed [`Body`] trait object.
pub struct BoxBody<D, E> {
    inner: Pin<Box<dyn Body<Data = D, Error = E> + Send + Sync + 'static>>,
}

#[cfg(feature = "rattle")]
# [doc = " A boxed [`Body`] trait object."] pub struct BoxBody < D , E > { inner : Box < dyn R2rPinnedBody < Data = D , Error = E > + Send + Sync + 'static > , }

// rust2rattle: Rattle'da `Pin<Box<dyn Body>>`'nin `&self` alan yöntemi yok; değer kendi kutusunda sabitli kalır.
#[cfg(feature = "rattle")]
trait R2rPinnedBody {
    type Data;
    type Error;
    fn poll_frame (& mut self , cx : & mut Context < '_ > ,) -> Poll < Option < Result < Frame < Self :: Data > , Self :: Error > > >;
    fn is_end_stream (& self) -> bool;
    fn size_hint (& self) -> SizeHint;
}

#[cfg(feature = "rattle")]
struct R2rHeldBody<R2rB>(Pin < Box < R2rB > >);

#[cfg(feature = "rattle")]
impl<R2rB: Body> R2rPinnedBody for R2rHeldBody<R2rB> {
    type Data = R2rB::Data;
    type Error = R2rB::Error;
    fn poll_frame (& mut self , cx : & mut Context < '_ > ,) -> Poll < Option < Result < Frame < Self :: Data > , Self :: Error > > > {
        self.0.as_mut().poll_frame(cx)
    }
    fn is_end_stream (& self) -> bool {
        self.0.is_end_stream()
    }
    fn size_hint (& self) -> SizeHint {
        self.0.size_hint()
    }
}

#[cfg(not(feature = "rattle"))]
/// A boxed [`Body`] trait object that is !Sync.
pub struct UnsyncBoxBody<D, E> {
    inner: Pin<Box<dyn Body<Data = D, Error = E> + Send + 'static>>,
}

#[cfg(feature = "rattle")]
# [doc = " A boxed [`Body`] trait object that is !Sync."] pub struct UnsyncBoxBody < D , E > { inner : Box < dyn R2rPinnedBody < Data = D , Error = E > + Send + 'static > , }

#[cfg(not(feature = "rattle"))]
impl<D, E> BoxBody<D, E> {
    /// Create a new `BoxBody`.
    pub fn new<B>(body: B) -> Self
    where
        B: Body<Data = D, Error = E> + Send + Sync + 'static,
        D: Buf,
    {
        Self {
            inner: Box::pin(body),
        }
    }
}

#[cfg(all(feature = "rattle", not(feature = "r2r_kanit")))]
impl < D , E > BoxBody < D , E > { # [doc = " Create a new `BoxBody`."] pub fn new < B > (body : B) -> Self where B : Body < Data = D , Error = E > + Send + Sync + 'static , D : Buf , { Self { inner : Box :: new (R2rHeldBody (Box :: pin (body))) , } } }

#[cfg(feature = "r2r_kanit")]
impl < D : 'static , E : 'static > BoxBody < D , E > { # [doc = " Create a new `BoxBody`."] pub fn new < B > (body : B) -> Self where B : Body < Data = D , Error = E > + Send + Sync + 'static , D : Buf , { Self { inner : Box :: new (R2rHeldBody (Box :: pin (body))) , } } }

impl<D, E> fmt::Debug for BoxBody<D, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BoxBody").finish()
    }
}

#[cfg(not(feature = "rattle"))]
impl<D, E> Body for BoxBody<D, E>
where
    D: Buf,
{
    type Data = D;
    type Error = E;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        self.inner.as_mut().poll_frame(cx)
    }

    fn is_end_stream(&self) -> bool {
        self.inner.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.inner.size_hint()
    }
}

#[cfg(feature = "rattle")]
impl < D , E > Body for BoxBody < D , E > where D : Buf , { type Data = D ; type Error = E ; fn poll_frame (mut self : Pin < & mut Self > , cx : & mut Context < '_ > ,) -> Poll < Option < Result < Frame < Self :: Data > , Self :: Error > > > { self . inner . poll_frame (cx) } fn is_end_stream (& self) -> bool { self . inner . is_end_stream () } fn size_hint (& self) -> SizeHint { self . inner . size_hint () } }

#[cfg(not(feature = "r2r_kanit"))]
impl<D, E> Default for BoxBody<D, E>
where
    D: Buf + 'static,
{
    fn default() -> Self {
        BoxBody::new(crate::Empty::new().map_err(|err| match err {}))
    }
}

#[cfg(feature = "r2r_kanit")]
impl < D : 'static , E : 'static > Default for BoxBody < D , E > where D : Buf + 'static , { fn default () -> Self { BoxBody :: new (crate :: Empty :: new () . map_err (| err | match err { })) } }

// === UnsyncBoxBody ===
#[cfg(not(feature = "rattle"))]
impl<D, E> UnsyncBoxBody<D, E> {
    /// Create a new `UnsyncBoxBody`.
    pub fn new<B>(body: B) -> Self
    where
        B: Body<Data = D, Error = E> + Send + 'static,
        D: Buf,
    {
        Self {
            inner: Box::pin(body),
        }
    }
}

#[cfg(all(feature = "rattle", not(feature = "r2r_kanit")))]
impl < D , E > UnsyncBoxBody < D , E > { # [doc = " Create a new `UnsyncBoxBody`."] pub fn new < B > (body : B) -> Self where B : Body < Data = D , Error = E > + Send + 'static , D : Buf , { Self { inner : Box :: new (R2rHeldBody (Box :: pin (body))) , } } }

#[cfg(feature = "r2r_kanit")]
impl < D : 'static , E : 'static > UnsyncBoxBody < D , E > { # [doc = " Create a new `UnsyncBoxBody`."] pub fn new < B > (body : B) -> Self where B : Body < Data = D , Error = E > + Send + 'static , D : Buf , { Self { inner : Box :: new (R2rHeldBody (Box :: pin (body))) , } } }

impl<D, E> fmt::Debug for UnsyncBoxBody<D, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UnsyncBoxBody").finish()
    }
}

#[cfg(not(feature = "rattle"))]
impl<D, E> Body for UnsyncBoxBody<D, E>
where
    D: Buf,
{
    type Data = D;
    type Error = E;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        self.inner.as_mut().poll_frame(cx)
    }

    fn is_end_stream(&self) -> bool {
        self.inner.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.inner.size_hint()
    }
}

#[cfg(feature = "rattle")]
impl < D , E > Body for UnsyncBoxBody < D , E > where D : Buf , { type Data = D ; type Error = E ; fn poll_frame (mut self : Pin < & mut Self > , cx : & mut Context < '_ > ,) -> Poll < Option < Result < Frame < Self :: Data > , Self :: Error > > > { self . inner . poll_frame (cx) } fn is_end_stream (& self) -> bool { self . inner . is_end_stream () } fn size_hint (& self) -> SizeHint { self . inner . size_hint () } }

#[cfg(not(feature = "r2r_kanit"))]
impl<D, E> Default for UnsyncBoxBody<D, E>
where
    D: Buf + 'static,
{
    fn default() -> Self {
        UnsyncBoxBody::new(crate::Empty::new().map_err(|err| match err {}))
    }
}

#[cfg(feature = "r2r_kanit")]
impl < D : 'static , E : 'static > Default for UnsyncBoxBody < D , E > where D : Buf + 'static , { fn default () -> Self { UnsyncBoxBody :: new (crate :: Empty :: new () . map_err (| err | match err { })) } }
