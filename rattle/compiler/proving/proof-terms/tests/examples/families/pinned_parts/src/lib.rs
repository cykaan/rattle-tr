// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A struct or an enum with a `pin` field, beside one whose type a bound gives.

pub trait Source {
    type Item;
}

pub struct Buffered<S: Source> {
    pub pin source: S,
    pub next: Option<S::Item>,
}

pub struct Pinned<S: Source> {
    pub pin item: S::Item,
}

pub enum Step<S: Source> {
    Running { pin source: S, last: S::Item },
    Done(S::Item),
    Empty,
}

pub struct Nested<S: Source> {
    pub pin inner: Buffered<S>,
    pub last: S::Item,
}
