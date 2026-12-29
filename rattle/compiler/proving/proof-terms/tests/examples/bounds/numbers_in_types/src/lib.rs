// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A number in types, whose impls each ask for bounds of the number inside.

use std::marker::PhantomData;

pub trait Digit: Clone + Default + 'static {
    fn digit() -> u32;
}

#[derive(Clone, Default)]
pub struct Zero;

#[derive(Clone, Default)]
pub struct One;

impl Digit for Zero {
    fn digit() -> u32 {
        0
    }
}

impl Digit for One {
    fn digit() -> u32 {
        1
    }
}

pub trait Number: Clone + Default + 'static {
    fn number() -> u32;
}

#[derive(Clone, Default)]
pub struct End;

#[derive(Clone, Default)]
pub struct Bits<N, D> {
    parts: PhantomData<(N, D)>,
}

impl Number for End {
    fn number() -> u32 {
        0
    }
}

impl<N: Number, D: Digit> Number for Bits<N, D> {
    fn number() -> u32 {
        N::number().wrapping_mul(2).wrapping_add(D::digit())
    }
}

pub trait Join<M>: Number {
    type Joined: Number;
    fn join(self, other: M) -> Self::Joined;
}

impl<M: Number> Join<M> for End {
    type Joined = M;
    fn join(self, other: M) -> M {
        other
    }
}

impl<N: Join<M>, D: Digit, M: Number> Join<M> for Bits<N, D> {
    type Joined = Bits<N::Joined, D>;
    fn join(self, _: M) -> Self::Joined {
        Bits::default()
    }
}

pub trait Mix<M>: Number {
    type Mixed: Number;
    fn mix(self, other: M) -> Self::Mixed;
}

impl<M: Number> Mix<M> for End {
    type Mixed = M;
    fn mix(self, other: M) -> M {
        other
    }
}

impl<N: Mix<M> + Join<M>, D: Digit, M: Number> Mix<M> for Bits<N, D> {
    type Mixed = Bits<N::Mixed, D>;
    fn mix(self, _: M) -> Self::Mixed {
        Bits::default()
    }
}

pub fn mixed<N: Mix<M> + Join<M>, M: Number>(number: N, other: M) -> u32 {
    let mixed = number.clone().mix(other.clone());
    let joined = number.join(other);
    drop((mixed, joined));
    N::Mixed::number()
}

type Large =
    Bits<Bits<Bits<Bits<Bits<Bits<Bits<Bits<End, One>, Zero>, One>, Zero>, One>, Zero>, One>, Zero>;

pub fn mixed_large(number: Large, other: Large) -> u32 {
    mixed(number, other)
}
