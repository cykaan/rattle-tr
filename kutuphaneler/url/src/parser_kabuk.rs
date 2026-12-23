// Copyright 2013-2016 The rust-url developers.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Kabuk: `parser.rs` dosyasının dış kütüphanelere dokunan kısmı. Rattle'da dış kod (FFI) olur;
//! sözleşmesi kanıtsız kabul edilir. `rust2rattle kabukla` üretti.
#![allow(unused_imports)]

use super::*;

impl From<::idna::Errors> for ParseError {
    fn from(_: ::idna::Errors) -> Self {
        Self::IdnaError
    }
}

// Rattle'ın çağırdığı Rust tarafı (rust2rattle kopru).
#[cfg(feature = "kopru")]
#[path = "parser_kabuk_kopru.rs"]
pub mod kopru;
