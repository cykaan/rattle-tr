//! Implementations of `io::Write` to transparently handle base64.
mod encoder;
mod encoder_string_writer;

pub use self::{
    encoder::EncoderWriter,
    encoder_string_writer::{EncoderStringWriter, StrConsumer},
};

#[cfg(all(test, not(feature = "rattle")))] // rattle-tr: Rattle'da olmayan test bağımlılığı
mod encoder_tests;
