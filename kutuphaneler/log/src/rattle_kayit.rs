//! rattle-tr: küresel kaydedicinin Rattle sürümü.
//!
//! Asıl `log`, kaydediciyi bir `static mut` ile bir `AtomicUsize` durum bayrağında tutuyor; Rattle'da
//! `static mut` yok. Burada aynı davranış `OnceLock` ile: kaydedici en çok bir kez kurulur, kurulmadan
//! önce `logger()` hiçbir şey yapmayan kaydediciyi verir, ikinci kurma `SetLoggerError` döner ve
//! `make_logger` yalnız kurma gerçekten olacaksa çağrılır (`set_boxed_logger`'ın kutusu boşa sızmaz).

use crate::{Log, NopLogger, SetLoggerError};
use std::sync::OnceLock;

static LOGGER: OnceLock<&'static dyn Log> = OnceLock::new();

pub(crate) fn set_logger_inner<F>(make_logger: F) -> Result<(), SetLoggerError>
where
    F: FnOnce() -> &'static dyn Log,
{
    let mut kuruldu = false;
    LOGGER.get_or_init(|| {
        kuruldu = true;
        make_logger()
    });
    if kuruldu {
        Ok(())
    } else {
        Err(SetLoggerError(()))
    }
}

pub(crate) fn logger() -> &'static dyn Log {
    match LOGGER.get() {
        Some(logger) => *logger,
        None => {
            static NOP: NopLogger = NopLogger;
            &NOP
        }
    }
}
