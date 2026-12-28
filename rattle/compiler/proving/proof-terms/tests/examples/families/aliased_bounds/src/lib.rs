// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! An alias is the same type as when it is written out, however many types its bounds go through.

use core::marker::PhantomData;

pub struct Yes;
pub struct Zero;
pub struct Next<N>(PhantomData<N>);
pub struct Pair<A, B>(PhantomData<(A, B)>);

pub trait Counts {
    type Twice;
    type Done;
}

impl Counts for Zero {
    type Twice = Zero;
    type Done = Yes;
}

impl<N: Counts> Counts for Next<N> {
    type Twice = Pair<N::Twice, N::Twice>;
    type Done = N::Done;
}

pub trait Sizes: Counts {
    type Of<T>;
}

impl<N: Counts> Sizes for Next<N> {
    type Of<T> = (T, Next<N::Twice>);
}

pub trait Small {}
impl<N: Counts<Done = Yes>> Small for N {}

pub trait Fits: Sizes + Small {}
impl<N: Sizes + Small> Fits for N {}

pub trait Kind {
    type At: Default;
}
pub struct Eager;
impl Kind for Eager {
    type At = ();
}

pub trait Has {
    type Kind: Kind;
}
pub struct Core(pub u64);
impl Has for Core {
    type Kind = Eager;
}

type Seven = Next<Next<Next<Next<Next<Next<Next<Zero>>>>>>>;

pub struct Buffer<N: Fits, K: Kind> {
    size: PhantomData<N>,
    kind: K,
}
impl<N: Fits, K: Kind> Drop for Buffer<N, K> {
    fn drop(&mut self) {}
}

pub type Of<S> = Buffer<Seven, <S as Has>::Kind>;

pub struct Aliased {
    buffer: Of<Core>,
}
impl Drop for Aliased {
    fn drop(&mut self) {}
}

pub struct Written {
    buffer: Buffer<Seven, <Core as Has>::Kind>,
}
impl Drop for Written {
    fn drop(&mut self) {}
}
