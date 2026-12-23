// Copyright 2016 The rust-url developers.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! `quirks_kabuk.rs`'in Rattle'a dönük yüzü: Rattle'ın `kopru.rt`'den çağırdığı düz fonksiyonlar.
//! rust2rattle kopru üretti; elle değiştirmeyin, kabuk değişince yeniden üretin.

#![allow(dead_code, unused_imports)]

use super::*;

/// Dönen bir metin; Rattle tarafı okuyup kopyalar.
pub struct Metin(String);
pub fn metin_al(m: &Metin) -> &str {
    &m.0
}

/// <https://url.spec.whatwg.org/#dom-url-domaintounicode>
pub fn domain_to_unicode(domain: &str) -> Metin {
    Metin(super::domain_to_unicode(domain))
}
