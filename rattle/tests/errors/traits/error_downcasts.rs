// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

// An error downcasts only to a type with no parameter, and only from a `dyn Error + 'static`.

use std::error::Error;
use std::fmt;

fn generic_target(error: &(dyn Error + 'static)) -> bool {
    error.is::<Box<fmt::Error>>()
}

fn parameter<T: Error + 'static>(error: &(dyn Error + 'static)) -> bool {
    error.is::<T>()
}

fn borrowed<'a>(error: &'a (dyn Error + 'a)) -> bool {
    error.is::<fmt::Error>()
}

#[derive(Debug)]
struct Lent<'a>(&'a str);

impl fmt::Display for Lent<'_> {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

impl Error for Lent<'_> {}

fn lent_target(error: &(dyn Error + 'static)) -> bool {
    error.is::<Lent<'static>>()
}

fn main() {}
