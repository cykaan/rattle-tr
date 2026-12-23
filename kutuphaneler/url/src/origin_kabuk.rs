// Copyright 2016 The rust-url developers.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Kabuk: `origin.rs` dosyasının dış kütüphanelere dokunan kısmı. Rattle'da dış kod (FFI) olur;
//! sözleşmesi kanıtsız kabul edilir. `rust2rattle kabukla` üretti.
#![allow(unused_imports)]

use super::*;
pub(super) use alloc::borrow::ToOwned;

impl Origin {
    /// <https://html.spec.whatwg.org/multipage/#unicode-serialisation-of-an-origin>
    pub fn unicode_serialization(&self) -> String {
        match *self {
            Self::Opaque(_) => "null".to_owned(),
            Self::Tuple(ref scheme, ref host, port) => {
                let host = match *host {
                    Host::Domain(ref domain) => {
                        let (domain, _errors) = idna::domain_to_unicode(domain);
                        Host::Domain(domain)
                    }
                    _ => host.clone(),
                };
                if default_port(scheme) == Some(port) {
                    format!("{scheme}://{host}")
                } else {
                    format!("{scheme}://{host}:{port}")
                }
            }
        }
    }
}

// Rattle'ın çağırdığı Rust tarafı (rust2rattle kopru).
#[cfg(feature = "kopru")]
#[path = "origin_kabuk_kopru.rs"]
pub mod kopru;
