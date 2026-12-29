// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Impls of `Unpin` whose bounds name a lifetime of a `pin` field.

use std::future::Future;
use std::mem;
use std::pin::Pin;

pub struct Ref<'a, T> {
    pub value: T,
    pub other: &'a u8,
}

pub struct Held<'a, 'b, T> {
    pub first: u8,
    pub pin inner: Ref<'a, T>,
    pub last: &'b u8,
}

impl<'a, 'b, T> Unpin for Held<'a, 'b, T> where Ref<'a, T>: Unpin {}

pub struct Shared<'a, T> {
    pub count: usize,
    pub pin of: &'a T,
}

impl<'a, T> Unpin for Shared<'a, T> where &'a T: Unpin {}

pub struct Waiting {
    pub pin on: Pin<Box<dyn Future<Output = u8> + 'static>>,
    pub polls: u32,
}

impl Unpin for Waiting where Pin<Box<dyn Future<Output = u8> + 'static>>: Unpin {}

pub fn exchange<T: Unpin>(place: &pin mut T, new: T) -> T {
    mem::replace(&mut *place, new)
}

pub fn exchange_held<'a, 'b>(
    place: &pin mut Held<'a, 'b, u32>,
    new: Held<'a, 'b, u32>,
) -> Held<'a, 'b, u32> {
    exchange(place, new)
}

pub fn exchange_any<'a, 'b, T: Unpin>(
    place: &pin mut Held<'a, 'b, T>,
    new: Held<'a, 'b, T>,
) -> Held<'a, 'b, T> {
    exchange(place, new)
}

pub fn exchange_shared<'a, T>(place: &pin mut Shared<'a, T>, new: Shared<'a, T>) -> usize {
    exchange(place, new).count
}

pub fn exchange_waiting(place: &pin mut Waiting, new: Waiting) -> u32 {
    exchange(place, new).polls
}
