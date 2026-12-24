//! accept.rs'in özü: `'de` alan, birbirini anan `dyn`'ler ve onları taşıyan bir enum. Beklenen: leads_back yok.
pub struct Halt;

pub trait Deserialize<'de>: Sized {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, Halt>;
}
pub trait Deserializer<'de>: Sized {
    fn any<V: Accept<'de>>(self, visitor: V) -> Result<V::Value, Halt>;
}
pub trait SeqAccess<'de> {
    fn next<T: Deserialize<'de>>(&mut self) -> Result<Option<T>, Halt>;
}
pub trait Visitor<'de>: Sized {
    type Value;
    fn visit_u8(self, _v: u8) -> Result<Self::Value, Halt> {
        Err(Halt)
    }
    fn visit_seq<A: SeqAccess<'de>>(self, _seq: A) -> Result<Self::Value, Halt> {
        Err(Halt)
    }
}

pub enum Call<'a, 'de> {
    Byte(u8),
    Seq(&'a mut (dyn AnySeq<'de> + 'a)),
}
pub trait Accept<'de>: Sized {
    type Value;
    fn accept(self, call: Call<'_, 'de>) -> Result<Self::Value, Halt>;
}
pub trait AnyVisitor<'de> {
    fn visit(&mut self, call: Call<'_, 'de>) -> Result<(), Halt>;
}
pub trait AnySeed<'de> {
    fn seed(&mut self, from: &mut dyn AnyDeserializer<'de>) -> Result<(), Halt>;
}
pub trait AnyDeserializer<'de> {
    fn ask(&mut self, visitor: &mut dyn AnyVisitor<'de>) -> Result<(), Halt>;
}
pub trait AnySeq<'de> {
    fn next(&mut self, seed: &mut dyn AnySeed<'de>) -> Result<bool, Halt>;
}

impl<'de, V: Visitor<'de>> Accept<'de> for V {
    type Value = V::Value;
    fn accept(self, call: Call<'_, 'de>) -> Result<V::Value, Halt> {
        match call {
            Call::Byte(v) => self.visit_u8(v),
            Call::Seq(it) => self.visit_seq(From(it)),
        }
    }
}
struct Made<V, T> {
    visitor: Option<V>,
    value: Option<T>,
}
impl<'de, V: Accept<'de>> AnyVisitor<'de> for Made<V, V::Value> {
    fn visit(&mut self, call: Call<'_, 'de>) -> Result<(), Halt> {
        let Some(it) = self.visitor.take() else { return Err(Halt) };
        self.value = Some(it.accept(call)?);
        Ok(())
    }
}
struct Seed<T>(Option<T>);
impl<'de, T: Deserialize<'de>> AnySeed<'de> for Seed<T> {
    fn seed(&mut self, from: &mut dyn AnyDeserializer<'de>) -> Result<(), Halt> {
        self.0 = Some(T::deserialize(From(from))?);
        Ok(())
    }
}
struct Held<D>(Option<D>);
impl<'de, D: Deserializer<'de>> AnyDeserializer<'de> for Held<D> {
    fn ask(&mut self, visitor: &mut dyn AnyVisitor<'de>) -> Result<(), Halt> {
        let Some(it) = self.0.take() else { return Err(Halt) };
        it.any(Into(visitor))
    }
}
struct HeldSeq<A>(A);
pub struct Filled<'a, 'de>(&'a mut (dyn AnySeed<'de> + 'a));
impl<'de, A: SeqAccess<'de> + Fills<'de>> AnySeq<'de> for HeldSeq<A> {
    fn next(&mut self, seed: &mut dyn AnySeed<'de>) -> Result<bool, Halt> {
        self.0.fill(Filled(seed))
    }
}
/// `next_element_seed`'in yerini tutar.
pub trait Fills<'de> {
    fn fill(&mut self, seed: Filled<'_, 'de>) -> Result<bool, Halt>;
}

struct Into<T>(T);
struct From<T>(T);
impl<'a, 'de> Accept<'de> for Into<&'a mut (dyn AnyVisitor<'de> + 'a)> {
    type Value = ();
    fn accept(self, call: Call<'_, 'de>) -> Result<(), Halt> {
        self.0.visit(call)
    }
}
impl<'a, 'de> Deserializer<'de> for From<&'a mut (dyn AnyDeserializer<'de> + 'a)> {
    fn any<V: Accept<'de>>(self, visitor: V) -> Result<V::Value, Halt> {
        let mut made = Made::<V, V::Value> { visitor: Some(visitor), value: None };
        self.0.ask(&mut made)?;
        made.value.ok_or(Halt)
    }
}
impl<'a, 'de> SeqAccess<'de> for From<&'a mut (dyn AnySeq<'de> + 'a)> {
    fn next<T: Deserialize<'de>>(&mut self) -> Result<Option<T>, Halt> {
        let mut seed = Seed::<T>(None);
        if self.0.next(&mut seed)? { Ok(seed.0) } else { Ok(None) }
    }
}

struct Byte;
impl<'de> Visitor<'de> for Byte {
    type Value = u8;
    fn visit_u8(self, v: u8) -> Result<u8, Halt> {
        Ok(v)
    }
}
impl<'de> Deserialize<'de> for u8 {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<u8, Halt> {
        from.any(Byte)
    }
}
struct All<T>(std::marker::PhantomData<T>);
impl<'de, T: Deserialize<'de>> Visitor<'de> for All<T> {
    type Value = Vec<T>;
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Vec<T>, Halt> {
        let mut all = Vec::new();
        while let Some(it) = seq.next()? {
            all.push(it);
        }
        Ok(all)
    }
}
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Vec<T> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Vec<T>, Halt> {
        from.any(All(std::marker::PhantomData))
    }
}

/// Biçim: `[` dizi açar, `]` kapatır, başka bayt değerdir.
pub struct Bytes<'b, 'de>(pub &'b mut &'de [u8]);
impl<'b, 'de> Bytes<'b, 'de> {
    fn first(&self) -> Result<u8, Halt> {
        self.0.first().copied().ok_or(Halt)
    }
    fn skip(&mut self) {
        let rest: &'de [u8] = *self.0;
        *self.0 = if rest.is_empty() { rest } else { &rest[1..] };
    }
}
impl<'b, 'de> Deserializer<'de> for Bytes<'b, 'de> {
    fn any<V: Accept<'de>>(mut self, visitor: V) -> Result<V::Value, Halt> {
        let first = self.first()?;
        self.skip();
        if first == b'[' {
            visitor.accept(Call::Seq(&mut HeldSeq(self)))
        } else {
            visitor.accept(Call::Byte(first))
        }
    }
}
impl<'b, 'de> SeqAccess<'de> for Bytes<'b, 'de> {
    fn next<T: Deserialize<'de>>(&mut self) -> Result<Option<T>, Halt> {
        let mut seed = Seed::<T>(None);
        if self.fill(Filled(&mut seed))? { Ok(seed.0) } else { Ok(None) }
    }
}
impl<'b, 'de> Fills<'de> for Bytes<'b, 'de> {
    fn fill(&mut self, seed: Filled<'_, 'de>) -> Result<bool, Halt> {
        if self.first()? == b']' {
            self.skip();
            return Ok(false);
        }
        seed.0.seed(&mut Held(Some(Bytes(&mut *self.0))))?;
        Ok(true)
    }
}

#[test]
fn nested() {
    let mut text: &[u8] = &[b'[', b'[', 1, 2, b']', b'[', b']', b']'];
    let all = <Vec<Vec<u8>>>::deserialize(Bytes(&mut text)).ok();
    assert_eq!(all, Some(vec![vec![1, 2], vec![]]));
}
