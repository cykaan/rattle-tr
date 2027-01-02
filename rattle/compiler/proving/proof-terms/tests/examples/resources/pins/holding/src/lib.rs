// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Dropping another crate's type while it is pinned, when that hides its `pin` field.

use private::{Nested, OfSource, Source, Wrapped};
use std::pin::Pin;

pub struct Whole<F> {
    pin inner: Wrapped<F>,
}

pub struct First<F> {
    pin inner: Nested<F, u8>,
}

pub struct Second<F> {
    pin inner: Nested<u8, F>,
}

pub struct Item<S: Source> {
    pin inner: OfSource<S>,
}

pub fn boxed<F>(it: F) {
    let _pinned = Box::pin(Wrapped::new(it));
}

/// This one shows what it holds to be `Unpin`.
pub fn pinned(it: &mut Wrapped<u8>) -> Pin<&mut Wrapped<u8>> {
    Pin::new(it)
}
