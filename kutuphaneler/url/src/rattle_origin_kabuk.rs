// Copyright 2016 The rust-url developers.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

//! Rattle derlemesinde `origin_kabuk.rs`'in yerine geçer: arayüz aynı, içi `kopru.rt` üzerinden Rust
//! tarafına (`origin_kabuk_kopru.rs`) gider. rust2rattle kopru üretti.

#[allow(unused_imports)]
use super::*;
use crate::kopru_origin_kabuk as kopru;
#[allow(unused_imports)]
pub(super) use alloc::borrow::ToOwned;
