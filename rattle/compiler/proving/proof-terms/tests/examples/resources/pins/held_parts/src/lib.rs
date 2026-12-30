// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Futures that await a type which holds an associated type with a lifetime, so their rules for `Send` ask
//! about that.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub trait Body {
    type Data;
    type Error;
}

pub struct Full<D>(pub D);

impl<D> Body for Full<D> {
    type Data = D;
    type Error = Vec<D>;
}

pub struct Both<X, Y>(pub X, pub Y);

impl<X: Body, Y: Body> Body for Both<X, Y> {
    type Data = (X::Data, Y::Data);
    type Error = Option<Y::Error>;
}

pub struct Collect<T: Body> {
    pub data: Option<T::Data>,
    pub body: T,
    pub error: Option<T::Error>,
}

impl<T: Body> Future for Collect<T> {
    type Output = u8;

    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<u8> {
        Poll::Ready(1)
    }
}

fn collect<T: Body>(body: T) -> Collect<T> {
    Collect { data: None, body, error: None }
}

pub async fn await_a_constant() -> u8 {
    collect(Full(&1u8)).await
}

pub async fn await_both<'a, 'b>(x: &'a u8, y: &'b u16) -> u8 {
    collect(Both(Full(x), Full(y))).await
}

fn sent<F: Future + Send>(future: F) -> F {
    future
}

pub fn send_generic<'a, T: Sync>(x: &'a T) -> impl Future<Output = u8> + Send + use<'a, T> {
    sent(async move { collect(Full(x)).await })
}

pub async fn hold_across(z: u8) -> u8 {
    let held = collect(Full(&z));
    let given = collect(Full(1u8)).await;
    drop(held);
    given
}
