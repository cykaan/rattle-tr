//! Aynısı, `'de`'yi anan bir sarmalayıcıyla. Beklenen: geçer.
use std::fmt::{self, Display, Formatter};

pub trait Expected {
    fn show(&self, f: &mut Formatter) -> fmt::Result;
}

pub trait Error: Sized {
    fn custom<T: Display>(message: T) -> Self;
    fn wrong(expected: &dyn Expected) -> Self;
}

impl<'de, T: Visitor<'de>> Expected for T {
    fn show(&self, f: &mut Formatter) -> fmt::Result {
        self.expecting(f)
    }
}

pub struct Named<'a, 'de, T> {
    visitor: &'a T,
    lifetime: std::marker::PhantomData<&'de ()>,
}
impl<'a, 'de, T: Visitor<'de>> Named<'a, 'de, T> {
    fn new(visitor: &'a T) -> Self {
        Named { visitor, lifetime: std::marker::PhantomData }
    }
}
impl<'a, 'de, T: Visitor<'de>> Expected for Named<'a, 'de, T> {
    fn show(&self, f: &mut Formatter) -> fmt::Result {
        self.visitor.expecting(f)
    }
}

pub trait Visitor<'de>: Sized {
    type Value;
    fn expecting(&self, f: &mut Formatter) -> fmt::Result;
    fn visit_unit<E: Error>(self) -> Result<Self::Value, E> {
        Err(E::wrong(&Named::new(&self)))
    }
    fn visit_str<E: Error>(self, _v: &'de str) -> Result<Self::Value, E> {
        Err(E::wrong(&Named::new(&self)))
    }
}

pub struct Word;
impl<'de> Visitor<'de> for Word {
    type Value = &'de str;
    fn expecting(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str("a word")
    }
    fn visit_str<E: Error>(self, v: &'de str) -> Result<&'de str, E> {
        if v.is_empty() { Err(E::wrong(&self)) } else { Ok(v) }
    }
}
