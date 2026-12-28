// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A type whose field is of a generic associated type, by an alias that reaches its argument through a trait. In that
//! trait's impls, the argument's witness is found as if the type were written out.

use core::ops::Deref;

pub trait Size {
    type Of<T>;

    fn all<T>(of: &Self::Of<T>) -> &[T];
}

pub struct Four;

impl Size for Four {
    type Of<T> = [T; 4];

    fn all<T>(of: &[T; 4]) -> &[T] {
        of
    }
}

pub struct Array<T, N: Size> {
    pub of: N::Of<T>,
}

impl<T, N: Size> Deref for Array<T, N> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        N::all(&self.of)
    }
}

pub type BlockOf<T: Hash> = Array<u8, <T as Hash>::Block>;

pub trait Hash: Sized {
    type Block: Size;

    fn count(block: &BlockOf<Self>) -> usize;

    fn count_by_default(block: &BlockOf<Self>) -> usize {
        block.len()
    }
}

impl Hash for u8 {
    type Block = Four;

    fn count(block: &BlockOf<Self>) -> usize {
        block.len()
    }
}

/// Its argument is another impl's.
impl Hash for u16 {
    type Block = <u8 as Hash>::Block;

    fn count(block: &BlockOf<Self>) -> usize {
        block.len()
    }
}

pub struct Twice<T>(pub T);

/// Its argument is a parameter's.
impl<T: Hash> Hash for Twice<T> {
    type Block = T::Block;

    fn count(block: &BlockOf<Self>) -> usize {
        block.len()
    }
}

pub type Pair<T: Hash> = (BlockOf<T>, BlockOf<Twice<T>>);

pub fn count_both(pair: &Pair<u8>) -> usize {
    let first = <u8 as Hash>::count(&pair.0);
    first.max(<Twice<u8> as Hash>::count_by_default(&pair.1))
}
