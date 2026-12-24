#![allow(unused)]
use crate::lib::*;

use crate::de::{
    Deserialize, Deserializer, EnumAccess, Error, MapAccess, SeqAccess, VariantAccess, Visitor,
};
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct IgnoredAny;




