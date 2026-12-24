//! Ölçü: `duz_oku`, 32 okuma ve 0 teslim metodu fazlasıyla.
pub trait Raw<'de>: Sized {
    type Error;
    type State;
    fn wrong() -> Self::Error;
    fn raw_any<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any0<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any1<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any2<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any3<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any4<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any5<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any6<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any7<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any8<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any9<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any10<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any11<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any12<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any13<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any14<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any15<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any16<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any17<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any18<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any19<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any20<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any21<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any22<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any23<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any24<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any25<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any26<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any27<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any28<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any29<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any30<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_any31<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_next<T: Grab<'de, Self>>(&mut self, state: &mut Self::State, seed: T) -> Result<Option<T::Value>, Self::Error>;
}
pub trait Accept<'de, R: Raw<'de>>: Sized {
    type Value;
    fn take_u8(self, v: u8) -> Result<Self::Value, R::Error>;
    fn take_seq(self, from: &mut R, state: R::State) -> Result<Self::Value, R::Error>;
}
pub trait Grab<'de, R: Raw<'de>>: Sized {
    type Value;
    fn grab(self, from: &mut R) -> Result<Self::Value, R::Error>;
}

pub trait Error: Sized {
    fn wrong() -> Self;
}
pub trait Seed<'de>: Sized {
    type Value;
    fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<Self::Value, D::Error>;
}
pub trait Deserializer<'de>: Sized {
    type Error: Error;
    type Raw: Raw<'de, Error = Self::Error>;
    fn any<V: Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, Self::Error>;
}
pub trait SeqAccess<'de> {
    type Error: Error;
    fn next<T: Seed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, Self::Error>;
}
pub trait Visitor<'de>: Sized {
    type Value;
    fn visit_u8<E: Error>(self, _v: u8) -> Result<Self::Value, E> {
        Err(E::wrong())
    }
    fn visit_seq<A: SeqAccess<'de>>(self, _seq: A) -> Result<Self::Value, A::Error> {
        Err(A::Error::wrong())
    }
}

impl<'de, V: Visitor<'de>, R: Raw<'de>> Accept<'de, R> for V
where
    R::Error: Error,
{
    type Value = V::Value;
    fn take_u8(self, v: u8) -> Result<V::Value, R::Error> {
        self.visit_u8(v)
    }
    fn take_seq(self, from: &mut R, state: R::State) -> Result<V::Value, R::Error> {
        self.visit_seq(FromSeq { from, state })
    }
}
impl<'de, T: Seed<'de>, R: Raw<'de>> Grab<'de, R> for T
where
    R::Error: Error,
{
    type Value = T::Value;
    fn grab(self, from: &mut R) -> Result<T::Value, R::Error> {
        self.deserialize(From(from))
    }
}

pub struct From<'a, R>(&'a mut R);
pub struct FromSeq<'a, 'de, R: Raw<'de>> {
    from: &'a mut R,
    state: R::State,
}
impl<'a, 'de, R: Raw<'de>> Deserializer<'de> for From<'a, R>
where
    R::Error: Error,
{
    type Error = R::Error;
    type Raw = R;
    fn any<V: Accept<'de, R>>(self, visitor: V) -> Result<V::Value, R::Error> {
        self.0.raw_any(visitor)
    }
}
impl<'a, 'de, R: Raw<'de>> SeqAccess<'de> for FromSeq<'a, 'de, R>
where
    R::Error: Error,
{
    type Error = R::Error;
    fn next<T: Seed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, R::Error> {
        self.from.raw_next(&mut self.state, seed)
    }
}

#[derive(Clone)]
pub struct Byte;
impl<'de> Visitor<'de> for Byte {
    type Value = u8;
    fn visit_u8<E: Error>(self, v: u8) -> Result<u8, E> {
        Ok(v)
    }
}
impl<'de> Seed<'de> for Byte {
    type Value = u8;
    fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<u8, D::Error> {
        from.any(self)
    }
}
#[derive(Clone)]
pub struct All<T>(T);
impl<'de, T: Seed<'de> + Clone> Visitor<'de> for All<T> {
    type Value = Vec<T::Value>;
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Vec<T::Value>, A::Error> {
        let mut all = Vec::new();
        while let Some(it) = seq.next(self.0.clone())? {
            all.push(it);
        }
        Ok(all)
    }
}
impl<'de, T: Seed<'de> + Clone> Seed<'de> for All<T> {
    type Value = Vec<T::Value>;
    fn deserialize<D: Deserializer<'de>>(self, from: D) -> Result<Vec<T::Value>, D::Error> {
        from.any(self)
    }
}

/// `[` dizi açar, `]` kapatır, başka bayt değerdir.
pub struct Bytes<'de>(pub &'de [u8]);
#[derive(Debug, PartialEq)]
pub struct Bad;
impl Error for Bad {
    fn wrong() -> Bad {
        Bad
    }
}
impl<'de> Bytes<'de> {
    fn first(&mut self) -> Result<u8, Bad> {
        match self.0.split_first() {
            Some((first, rest)) => {
                self.0 = rest;
                Ok(*first)
            }
            None => Err(Bad),
        }
    }
}
impl<'de> Raw<'de> for Bytes<'de> {
    type Error = Bad;
    type State = ();
    fn wrong() -> Bad {
        Bad
    }
    fn raw_any0<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any1<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any2<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any3<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any4<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any5<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any6<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any7<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any8<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any9<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any10<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any11<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any12<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any13<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any14<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any15<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any16<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any17<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any18<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any19<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any20<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any21<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any22<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any23<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any24<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any25<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any26<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any27<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any28<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any29<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any30<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any31<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        self.raw_any(visitor)
    }
    fn raw_any<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        let first = self.first()?;
        if first == b'[' { visitor.take_seq(self, ()) } else { visitor.take_u8(first) }
    }
    fn raw_next<T: Grab<'de, Self>>(&mut self, _: &mut (), seed: T) -> Result<Option<T::Value>, Bad> {
        if self.0.first() == Some(&b']') {
            self.first()?;
            return Ok(None);
        }
        Ok(Some(seed.grab(self)?))
    }
}

