//! Ölçü (u_2): `dyn`'siz okuma: `Raw<'de>` ömürsüz okuyucu; `Accept` ve `Grab`'in genel metodu yok. Beklenen: leads_back yok.
pub trait Raw<'de>: Sized {
    type Error;
    type State;
    fn wrong() -> Self::Error;
    fn raw_any<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Self::Error>;
    fn raw_next<T: Grab<'de, Self>>(&mut self, state: &mut Self::State, seed: T) -> Result<Option<T::Value>, Self::Error>;
}
pub enum Take<'a, 'de> {
    U8(u8),
    Str(&'a str),
    De(&'de u8),
}
#[derive(Clone, Copy)]
pub enum Into {
    Some,
    Newtype,
}
#[derive(Clone, Copy)]
pub enum Of {
    Seq,
    Map,
}
pub trait Accept<'de, R: Raw<'de>>: Sized {
    type Value;
    fn take(self, v: Take<'_, 'de>) -> Result<Self::Value, R::Error>;
    fn take_from(self, from: &mut R, of: Into) -> Result<Self::Value, R::Error>;
    fn take_all(self, from: &mut R, state: R::State, of: Of) -> Result<Self::Value, R::Error>;
    fn take_lent(self, from: &mut R, state: &mut R::State, of: Of) -> Result<Self::Value, R::Error>;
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
    fn d0<V: Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, Self::Error>;
    fn d1<V: Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, Self::Error>;
    fn d2<V: Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, Self::Error>;
    fn d3<V: Accept<'de, Self::Raw>>(self, visitor: V) -> Result<V::Value, Self::Error>;
}
pub trait SeqAccess<'de> {
    type Error: Error;
    fn next<T: Seed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, Self::Error>;
}
pub trait EnumAccess<'de>: Sized {
    type Error: Error;
    type Variant: VariantAccess<'de, Error = Self::Error>;
    fn variant<T: Seed<'de>>(self, seed: T) -> Result<(T::Value, Self::Variant), Self::Error>;
}
pub trait VariantAccess<'de>: Sized {
    type Error: Error;
    type Raw: Raw<'de, Error = Self::Error>;
    fn unit(self) -> Result<(), Self::Error>;
    fn newtype<T: Seed<'de>>(self, seed: T) -> Result<T::Value, Self::Error>;
    fn tuple<V: Accept<'de, Self::Raw>>(self, len: usize, visitor: V) -> Result<V::Value, Self::Error>;
}
impl<'a, 'de, R: Raw<'de>> EnumAccess<'de> for FromSeq<'a, 'de, R>
where
    R::Error: Error,
{
    type Error = R::Error;
    type Variant = Self;
    fn variant<T: Seed<'de>>(self, _seed: T) -> Result<(T::Value, Self), R::Error> {
        Err(R::Error::wrong())
    }
}
impl<'a, 'de, R: Raw<'de>> VariantAccess<'de> for FromSeq<'a, 'de, R>
where
    R::Error: Error,
{
    type Error = R::Error;
    type Raw = R;
    fn unit(self) -> Result<(), R::Error> {
        Ok(())
    }
    fn newtype<T: Seed<'de>>(self, seed: T) -> Result<T::Value, R::Error> {
        seed.deserialize(From(self.from))
    }
    fn tuple<V: Accept<'de, R>>(self, _len: usize, visitor: V) -> Result<V::Value, R::Error> {
        self.from.raw_any(visitor)
    }
}
pub trait Visitor<'de>: Sized {
    type Value;
    fn visit_u8<E: Error>(self, _v: u8) -> Result<Self::Value, E> {
        Err(E::wrong())
    }
    fn visit_some<D: Deserializer<'de>>(self, _from: D) -> Result<Self::Value, D::Error> {
        Err(D::Error::wrong())
    }
    fn visit_enum<A: EnumAccess<'de>>(self, _it: A) -> Result<Self::Value, A::Error> {
        Err(A::Error::wrong())
    }
    fn visit0<E: Error>(self, _v: u8) -> Result<Self::Value, E> {
        Err(E::wrong())
    }
    fn visit1<E: Error>(self, _v: u8) -> Result<Self::Value, E> {
        Err(E::wrong())
    }
    fn visit2<E: Error>(self, _v: u8) -> Result<Self::Value, E> {
        Err(E::wrong())
    }
    fn visit3<E: Error>(self, _v: u8) -> Result<Self::Value, E> {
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
    fn take(self, v: Take<'_, 'de>) -> Result<V::Value, R::Error> {
        match v {
            Take::U8(v) => self.visit_u8(v),
            Take::Str(_) => self.visit_u8(0),
            Take::De(v) => self.visit_u8(*v),
        }
    }
    fn take_from(self, from: &mut R, of: Into) -> Result<V::Value, R::Error> {
        match of {
            Into::Some => self.visit_some(From(from)),
            Into::Newtype => self.visit_some(From(from)),
        }
    }
    fn take_all(self, from: &mut R, state: R::State, of: Of) -> Result<V::Value, R::Error> {
        match of {
            Of::Seq => self.visit_seq(FromSeq { from, state }),
            Of::Map => self.visit_seq(FromSeq { from, state }),
        }
    }
    fn take_lent(self, from: &mut R, state: &mut R::State, _of: Of) -> Result<V::Value, R::Error> {
        self.visit_seq(Lent { from, state })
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
pub struct Lent<'a, 'de, R: Raw<'de>> {
    from: &'a mut R,
    state: &'a mut R::State,
}
impl<'a, 'de, R: Raw<'de>> SeqAccess<'de> for Lent<'a, 'de, R>
where
    R::Error: Error,
{
    type Error = R::Error;
    fn next<T: Seed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, R::Error> {
        self.from.raw_next(self.state, seed)
    }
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
    fn d0<V: Accept<'de, R>>(self, visitor: V) -> Result<V::Value, R::Error> {
        self.0.raw_any(visitor)
    }
    fn d1<V: Accept<'de, R>>(self, visitor: V) -> Result<V::Value, R::Error> {
        self.0.raw_any(visitor)
    }
    fn d2<V: Accept<'de, R>>(self, visitor: V) -> Result<V::Value, R::Error> {
        self.0.raw_any(visitor)
    }
    fn d3<V: Accept<'de, R>>(self, visitor: V) -> Result<V::Value, R::Error> {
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
    fn raw_any<V: Accept<'de, Self>>(&mut self, visitor: V) -> Result<V::Value, Bad> {
        let first = self.first()?;
        if first == b'[' { visitor.take_all(self, (), Of::Seq) } else { visitor.take(Take::U8(first)) }
    }
    fn raw_next<T: Grab<'de, Self>>(&mut self, _: &mut (), seed: T) -> Result<Option<T::Value>, Bad> {
        if self.0.first() == Some(&b']') {
            self.first()?;
            return Ok(None);
        }
        Ok(Some(seed.grab(self)?))
    }
}

#[test]
fn nested() {
    let mut text = Bytes(&[b'[', b'[', 1, 2, b']', b'[', b']', b']']);
    assert_eq!(All(All(Byte)).grab(&mut text), Ok(vec![vec![1, 2], vec![]]));
}
