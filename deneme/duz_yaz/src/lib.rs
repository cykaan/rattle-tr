//! `dyn`'siz yazma: `Raw` ömürsüz, düz bir yazıcı; `Emit<R>`'nin genel metodu yok. Beklenen: leads_back yok, `dyn` yok.
pub trait Raw: Sized {
    type Error;
    type State;
    fn raw_u8(&mut self, v: u8) -> Result<(), Self::Error>;
    fn raw_none(&mut self) -> Result<(), Self::Error>;
    fn raw_some<T: ?Sized + Emit<Self>>(&mut self, v: &T) -> Result<(), Self::Error>;
    fn raw_seq(&mut self) -> Result<Self::State, Self::Error>;
    fn raw_element<T: ?Sized + Emit<Self>>(&mut self, state: &mut Self::State, v: &T) -> Result<(), Self::Error>;
    fn raw_end(&mut self, state: Self::State) -> Result<(), Self::Error>;
}
pub trait Emit<R: Raw> {
    fn emit_raw(&self, out: &mut R) -> Result<(), R::Error>;
}
impl<T: ?Sized + Serialize, R: Raw> Emit<R> for T {
    fn emit_raw(&self, out: &mut R) -> Result<(), R::Error> {
        self.serialize(Out(out))
    }
}

pub trait Serialize {
    fn serialize<S: Serializer>(&self, to: S) -> Result<(), S::Error>;
}
pub trait Serializer: Sized {
    type Error;
    type Raw: Raw<Error = Self::Error>;
    type Seq: SerializeSeq<Error = Self::Error>;
    fn put_u8(self, v: u8) -> Result<(), Self::Error>;
    fn put_none(self) -> Result<(), Self::Error>;
    fn put_some<T: ?Sized + Emit<Self::Raw>>(self, v: &T) -> Result<(), Self::Error>;
    fn put_seq(self) -> Result<Self::Seq, Self::Error>;
}
pub trait SerializeSeq: Sized {
    type Error;
    type Raw: Raw<Error = Self::Error>;
    fn element<T: ?Sized + Emit<Self::Raw>>(&mut self, v: &T) -> Result<(), Self::Error>;
    fn end(self) -> Result<(), Self::Error>;
}

/// Kullanıcının gördüğü yazıcı: her çağrıyı düz yazıcıya iletir.
pub struct Out<'a, R>(&'a mut R);
pub struct OutSeq<'a, R: Raw> {
    out: &'a mut R,
    state: R::State,
}
impl<'a, R: Raw> Serializer for Out<'a, R> {
    type Error = R::Error;
    type Raw = R;
    type Seq = OutSeq<'a, R>;
    fn put_u8(self, v: u8) -> Result<(), R::Error> {
        self.0.raw_u8(v)
    }
    fn put_none(self) -> Result<(), R::Error> {
        self.0.raw_none()
    }
    fn put_some<T: ?Sized + Emit<R>>(self, v: &T) -> Result<(), R::Error> {
        self.0.raw_some(v)
    }
    fn put_seq(self) -> Result<OutSeq<'a, R>, R::Error> {
        let state = self.0.raw_seq()?;
        Ok(OutSeq { out: self.0, state })
    }
}
impl<'a, R: Raw> SerializeSeq for OutSeq<'a, R> {
    type Error = R::Error;
    type Raw = R;
    fn element<T: ?Sized + Emit<R>>(&mut self, v: &T) -> Result<(), R::Error> {
        self.out.raw_element(&mut self.state, v)
    }
    fn end(self) -> Result<(), R::Error> {
        self.out.raw_end(self.state)
    }
}

impl Serialize for u8 {
    fn serialize<S: Serializer>(&self, to: S) -> Result<(), S::Error> {
        to.put_u8(*self)
    }
}
impl<T: Serialize> Serialize for Option<T> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<(), S::Error> {
        match self {
            Some(it) => to.put_some(it),
            None => to.put_none(),
        }
    }
}
impl<T: Serialize> Serialize for Vec<T> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<(), S::Error> {
        let mut seq = to.put_seq()?;
        for it in self {
            seq.element(it)?;
        }
        seq.end()
    }
}

pub struct Text(pub Vec<u8>);
pub struct Never;
impl Raw for Text {
    type Error = Never;
    type State = bool;
    fn raw_u8(&mut self, v: u8) -> Result<(), Never> {
        self.0.push(v);
        Ok(())
    }
    fn raw_none(&mut self) -> Result<(), Never> {
        self.0.push(b'N');
        Ok(())
    }
    fn raw_some<T: ?Sized + Emit<Self>>(&mut self, v: &T) -> Result<(), Never> {
        v.emit_raw(self)
    }
    fn raw_seq(&mut self) -> Result<bool, Never> {
        self.0.push(b'[');
        Ok(true)
    }
    fn raw_element<T: ?Sized + Emit<Self>>(&mut self, is_first: &mut bool, v: &T) -> Result<(), Never> {
        if !*is_first {
            self.0.push(b',');
        }
        *is_first = false;
        v.emit_raw(self)
    }
    fn raw_end(&mut self, _: bool) -> Result<(), Never> {
        self.0.push(b']');
        Ok(())
    }
}

#[test]
fn nested() {
    let mut text = Text(Vec::new());
    assert!(vec![Some(vec![1u8, 2]), None].emit_raw(&mut text).is_ok());
    assert_eq!(text.0, [b'[', b'[', 1, b',', 2, b']', b',', b'N', b']']);
}
