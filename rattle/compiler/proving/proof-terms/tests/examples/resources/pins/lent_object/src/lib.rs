// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! Methods that take `&self`, through a `Pin<Box<dyn Trait>>`.

use std::fmt::Display;
use std::pin::Pin;

pub trait Body {
    fn size(&self) -> u8;
    fn name(&self) -> &str;
    fn advance(self: Pin<&mut Self>) -> u8;
}

pub struct Boxed {
    inner: Pin<Box<dyn Body + Send + 'static>>,
    other: Option<Pin<Box<dyn Body>>>,
}

fn size_of(body: &dyn Body) -> u8 {
    body.size()
}

impl Boxed {
    pub fn size(&self) -> u8 {
        self.inner.size()
    }

    pub fn size_by_deref(&self) -> u8 {
        (*self.inner).size()
    }

    pub fn size_by_reference(&self) -> u8 {
        size_of(&*self.inner)
    }

    pub fn name(&self) -> &str {
        self.inner.name()
    }

    pub fn other_size(&self) -> u8 {
        match &self.other {
            Some(body) => body.size(),
            None => 0,
        }
    }

    pub fn advance(&mut self) -> bool {
        let before = self.inner.size();
        let given = self.inner.as_mut().advance();
        given == before && self.inner.size() == before
    }
}

pub fn text_of(value: &Pin<Box<dyn Display>>) -> String {
    value.to_string()
}
