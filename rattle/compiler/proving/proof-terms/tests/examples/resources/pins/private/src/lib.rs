// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Types with a private `pin` field, for `holding`.

pub trait Source {
    type Item;
}

pub struct Wrapped<F> {
    pin inner: F,
}

pub struct Nested<T, F> {
    item: T,
    pin inner: Wrapped<F>,
}

pub struct OfSource<S: Source> {
    pin item: S::Item,
}

impl<F> Wrapped<F> {
    pub fn new(inner: F) -> Self {
        Wrapped { inner }
    }
}
