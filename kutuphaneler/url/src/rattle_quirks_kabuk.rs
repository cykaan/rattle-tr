// Copyright 2016 The rust-url developers.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Rattle derlemesinde `quirks_kabuk.rs`'in yerine geçer: arayüz aynı, içi `kopru.rt` üzerinden Rust
//! tarafına (`quirks_kabuk_kopru.rs`) gider. rust2rattle kopru üretti.

#[allow(unused_imports)]
use super::*;
use crate::kopru_quirks_kabuk as kopru;
#[allow(unused_imports)]
pub(super) use alloc::string::ToString;

/// <https://url.spec.whatwg.org/#dom-url-domaintounicode>
pub fn domain_to_unicode(domain: &str) -> String {
    kopru::metin_al(&kopru::domain_to_unicode(domain)).to_string()
}
