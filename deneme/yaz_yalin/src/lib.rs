//! yaz_ozu + hız kısa yolu: yalın değer `dyn`'den kendisi geçer, ötekiler `Item::Other(&dyn Emit)`. Beklenen: geçer.
pub struct Stop;

pub trait Serialize {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error>;
    fn plain_value(&self) -> Option<Plain<'_>> {
        None
    }
}
pub trait Serializer: Sized {
    type Ok;
    type Error;
    fn is_stop(stop: Stop) -> Self::Error;
    fn put_u8(self, v: u8) -> Result<Self::Ok, Self::Error>;
    fn put_some<T: ?Sized + Emit>(self, v: &T) -> Result<Self::Ok, Self::Error>;
}
#[derive(Clone, Copy)]
pub enum Plain<'a> {
    Byte(u8),
    Text(&'a str),
}
pub enum Item<'a> {
    Plain(Plain<'a>),
    Other(&'a dyn Emit),
}
impl<'a> Serialize for Plain<'a> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        match self {
            Plain::Byte(v) => to.put_u8(*v),
            Plain::Text(v) => to.put_u8(v.len() as u8),
        }
    }
    fn plain_value(&self) -> Option<Plain<'_>> {
        Some(*self)
    }
}

pub trait Emit {
    fn plain(&self) -> Option<Plain<'_>>;
    fn emit(&self, out: &mut dyn Sink) -> Result<(), Stop>;
}
pub trait Sink {
    fn byte(&mut self, v: u8) -> Result<(), Stop>;
    fn some(&mut self, v: Item<'_>) -> Result<(), Stop>;
}

impl<T: ?Sized + Serialize> Emit for T {
    fn plain(&self) -> Option<Plain<'_>> {
        self.plain_value()
    }
    fn emit(&self, out: &mut dyn Sink) -> Result<(), Stop> {
        self.serialize(ToSink { out })
    }
}
struct Ref<'a, T: ?Sized>(&'a T);
impl<'a, T: ?Sized + Emit> Emit for Ref<'a, T> {
    fn plain(&self) -> Option<Plain<'_>> {
        self.0.plain()
    }
    fn emit(&self, out: &mut dyn Sink) -> Result<(), Stop> {
        self.0.emit(out)
    }
}
struct ToSink<'a> {
    out: &'a mut dyn Sink,
}
impl<'a> Serializer for ToSink<'a> {
    type Ok = ();
    type Error = Stop;
    fn is_stop(stop: Stop) -> Stop {
        stop
    }
    fn put_u8(self, v: u8) -> Result<(), Stop> {
        self.out.byte(v)
    }
    fn put_some<T: ?Sized + Emit>(self, v: &T) -> Result<(), Stop> {
        match v.plain() {
            Some(it) => self.out.some(Item::Plain(it)),
            None => self.out.some(Item::Other(&Ref(v))),
        }
    }
}
struct Machine<S: Serializer> {
    start: Option<S>,
    done: Option<Result<S::Ok, S::Error>>,
}
impl<S: Serializer> Sink for Machine<S> {
    fn byte(&mut self, v: u8) -> Result<(), Stop> {
        let Some(to) = self.start.take() else { return Err(Stop) };
        self.done = Some(to.put_u8(v));
        Ok(())
    }
    fn some(&mut self, v: Item<'_>) -> Result<(), Stop> {
        let Some(to) = self.start.take() else { return Err(Stop) };
        self.done = Some(match v {
            Item::Plain(it) => to.put_some(&it),
            Item::Other(it) => to.put_some(it),
        });
        Ok(())
    }
}
pub fn emit_to<T: ?Sized + Emit, S: Serializer>(v: &T, to: S) -> Result<S::Ok, S::Error> {
    let mut machine = Machine { start: Some(to), done: None };
    match v.emit(&mut machine) {
        Ok(()) => match machine.done {
            Some(it) => it,
            None => Err(S::is_stop(Stop)),
        },
        Err(stop) => Err(S::is_stop(stop)),
    }
}

impl Serialize for u8 {
    fn plain_value(&self) -> Option<Plain<'_>> {
        Some(Plain::Byte(*self))
    }
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.put_u8(*self)
    }
}
impl<T: Serialize> Serialize for Option<T> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        match self {
            Some(it) => to.put_some(it),
            None => to.put_u8(0),
        }
    }
}
pub struct Text<'a>(pub &'a mut Vec<u8>);
impl<'a> Serializer for Text<'a> {
    type Ok = ();
    type Error = Stop;
    fn is_stop(stop: Stop) -> Stop {
        stop
    }
    fn put_u8(self, v: u8) -> Result<(), Stop> {
        self.0.push(v);
        Ok(())
    }
    fn put_some<T: ?Sized + Emit>(self, v: &T) -> Result<(), Stop> {
        self.0.push(b'S');
        emit_to(v, self)
    }
}

#[test]
fn nested() {
    let mut text = Vec::new();
    assert!(Some(Some(7u8)).serialize(Text(&mut text)).is_ok());
    assert_eq!(text, [b'S', b'S', 7]);
}
