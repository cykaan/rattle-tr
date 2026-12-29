// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Drops of a `pin` field whose own type has one, where a lifetime of theirs may have ended.

use std::future::Future;
use std::task::{Context, Poll};

pub struct Ref<'a, T> {
    pub pin value: T,
    pub other: &'a u8,
}

pub enum Either<'a, 'b, T, U> {
    Left {
        pin first: Ref<'a, T>,
        rest: Vec<U>,
    },
    Right {
        pin second: Ref<'b, U>,
    },
    Neither,
}

pub struct Both<'a, 'b, T, U> {
    pub pin either: Either<'a, 'b, T, U>,
    pub count: u32,
    pub pin all: Ref<'a, Vec<T>>,
}

pub fn drop_after_its_lifetime<T>(value: T, is_kept: bool) -> Option<T> {
    let mut held;
    let other = 5;
    if is_kept {
        return Some(value);
    }
    held = Either::<T, u8>::Left {
        first: Ref { value, other: &other },
        rest: Vec::new(),
    };
    touch(&pin mut held);
    None
}

fn touch<T>(_held: &pin mut T) {}

pub struct Named<'n, F> {
    pub pin inner: F,
    pub name: &'n str,
}

impl<'n, F: Future> Future for Named<'n, F> {
    type Output = F::Output;

    fn poll(&pin mut self, context: &mut Context<'_>) -> Poll<F::Output> {
        self.inner.poll(context)
    }
}

pub struct Twice<'n, 'm, F> {
    pub pin named: Named<'n, Named<'m, F>>,
    pub polls: u32,
}

impl<'n, 'm, F: Future> Future for Twice<'n, 'm, F> {
    type Output = F::Output;

    fn poll(&pin mut self, context: &mut Context<'_>) -> Poll<F::Output> {
        self.named.poll(context)
    }
}
