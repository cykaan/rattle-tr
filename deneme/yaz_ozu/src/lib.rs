//! emit.rs'in özü: birbirini anan iki `dyn` ve her `Serialize`'a uygulanan `Emit`. Beklenen: leads_back yok.
pub struct Stop;

pub trait Serialize {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error>;
}
pub trait Serializer: Sized {
    type Ok;
    type Error;
    fn is_stop(stop: Stop) -> Self::Error;
    fn put_u8(self, v: u8) -> Result<Self::Ok, Self::Error>;
    fn put_some<T: ?Sized + Emit>(self, v: &T) -> Result<Self::Ok, Self::Error>;
}
pub trait Emit {
    fn emit(&self, out: &mut dyn Sink) -> Result<(), Stop>;
}
pub trait Sink {
    fn byte(&mut self, v: u8) -> Result<(), Stop>;
    fn some(&mut self, v: &dyn Emit) -> Result<(), Stop>;
}

impl<T: ?Sized + Serialize> Emit for T {
    fn emit(&self, out: &mut dyn Sink) -> Result<(), Stop> {
        self.serialize(ToSink { out })
    }
}
struct Ref<'a, T: ?Sized>(&'a T);
impl<'a, T: ?Sized + Emit> Emit for Ref<'a, T> {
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
        self.out.some(&Ref(v))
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
    fn some(&mut self, v: &dyn Emit) -> Result<(), Stop> {
        let Some(to) = self.start.take() else { return Err(Stop) };
        self.done = Some(to.put_some(v));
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
