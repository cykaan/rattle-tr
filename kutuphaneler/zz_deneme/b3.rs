#![allow(dead_code, unused)]
#![no_std]
use core::borrow::Borrow;
use core::marker::PhantomData;
pub trait Stream { type Token; fn next(&mut self) -> Option<Self::Token>; }
pub trait ParserError<I: Stream>: Sized { fn from_input(i: &I) -> Self; }
pub trait Convert<E> { fn convert(self) -> E; }
pub trait Parser<I, O, E> {
    fn parse_next(&mut self, i: &mut I) -> Result<O, E>;
    fn verify<G, O2>(self, filter: G) -> Verify<Self, G, I, O, O2, E>
    where Self: Sized, G: FnMut(&O2) -> bool, I: Stream, O: Borrow<O2>, O2: ?Sized, E: ParserError<I> {
        Verify { parser: self, filter, marker: PhantomData }
    }
}
pub struct Verify<F, G, I, O, O2: ?Sized, E> { parser: F, filter: G, marker: PhantomData<(I, O, E, PhantomData<O2>)> }
impl<F, G, I, O, O2, E> Parser<I, O, E> for Verify<F, G, I, O, O2, E>
where F: Parser<I, O, E>, G: FnMut(&O2) -> bool, I: Stream, O: Borrow<O2>, O2: ?Sized, E: ParserError<I> {
    fn parse_next(&mut self, i: &mut I) -> Result<O, E> {
        let o = self.parser.parse_next(i)?;
        if (self.filter)(o.borrow()) { Ok(o) } else { Err(E::from_input(i)) }
    }
}
impl<I, O, E, F> Parser<I, O, E> for F where F: FnMut(&mut I) -> Result<O, E>, I: Stream {
    fn parse_next(&mut self, i: &mut I) -> Result<O, E> { self(i) }
}
pub fn trace<I: Stream, O, E: ParserError<I>>(name: impl core::fmt::Display, parser: impl Parser<I, O, E>) -> impl Parser<I, O, E> { parser }
pub fn any<Input, Error>(input: &mut Input) -> Result<<Input as Stream>::Token, Error>
where Input: Stream, Error: ParserError<Input> { input.next().ok_or_else(|| Error::from_input(input)) }
#[derive(Clone)]
pub struct Bits<I>(pub I, pub usize);
impl<I> Stream for Bits<I> where I: Stream<Token = u8> + Clone { type Token = bool; fn next(&mut self) -> Option<bool> { None } }
pub fn bytes<Input, Output, ByteError, BitError, P>(mut parser: P) -> impl Parser<Bits<Input>, Output, BitError>
where ByteError: ParserError<Input> + Convert<BitError>, BitError: ParserError<Bits<Input>>, Bits<Input>: Stream<Token = bool>, Input: Stream<Token = u8> + Clone, P: Parser<Input, Output, ByteError>, {
    trace("b", move |b: &mut Bits<Input>| {
        let Bits(mut input, _) = b.clone();
        match parser.parse_next(&mut input) { Ok(r) => Ok(r), Err(e) => Err(e.convert()) }
    })
}
