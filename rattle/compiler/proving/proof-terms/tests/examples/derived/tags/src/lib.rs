// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Derived drops of types with a parameter that no dropped field has, inside other types.

use std::marker::PhantomData;

pub struct Tagged<T, R> {
    pub item: T,
    tag: PhantomData<R>,
}

pub struct Held<'a, R>(pub Tagged<&'a mut u8, R>);

pub struct Beside<'a, R>(Tagged<&'a mut u8, R>, u8);

pub struct Pointing<T, R> {
    item: T,
    from: *const R,
}

pub struct Twice<'a, R>(Pointing<Pointing<&'a mut u8, R>, u8>);

pub enum Either<T, R> {
    Item(T),
    Tag(PhantomData<R>),
}

pub struct Chosen<'a, R>(Either<&'a mut u8, R>);

/// Here `R` is dropped.
pub struct Mixed<'a, R>(Tagged<&'a mut u8, R>, Tagged<Option<R>, R>);
