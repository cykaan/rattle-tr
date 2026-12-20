//! Implementations of `io::Read` to transparently decode base64.
mod decoder;
pub use self::decoder::DecoderReader;

#[cfg(all(test, not(feature = "rattle")))] // rattle-tr: Rattle'da olmayan test bağımlılığı
mod decoder_tests;
