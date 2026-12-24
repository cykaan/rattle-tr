//! serde_json'ı kullanan küçük program: çevrilen kod Rattle'da yalnız derleniyor mu, doğru da çalışıyor mu?
use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};
use serde::ser::{Serialize, SerializeStruct, Serializer};
use std::fmt;

#[derive(PartialEq, Debug)]
pub struct Kisi {
    pub ad: String,
    pub yas: u32,
    pub puan: Vec<i64>,
}

impl Serialize for Kisi {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut y = s.serialize_struct("Kisi", 3)?;
        y.serialize_field("ad", &self.ad)?;
        y.serialize_field("yas", &self.yas)?;
        y.serialize_field("puan", &self.puan)?;
        y.end()
    }
}

struct KisiOku;

impl<'de> Visitor<'de> for KisiOku {
    type Value = Kisi;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("kisi")
    }
    fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Kisi, A::Error> {
        let mut k = Kisi { ad: String::new(), yas: 0, puan: Vec::new() };
        while let Some(ad) = m.next_key::<String>()? {
            if ad == "ad" {
                k.ad = m.next_value()?;
            } else if ad == "yas" {
                k.yas = m.next_value()?;
            } else {
                k.puan = m.next_value()?;
            }
        }
        Ok(k)
    }
}

impl<'de> Deserialize<'de> for Kisi {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Kisi, D::Error> {
        d.deserialize_map(KisiOku)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const METIN: &str = "{\"ad\":\"Brug \\\"tavşan\\\"\",\"yas\":7,\"puan\":[1,-2,9007199254740993]}";

    fn ornek() -> Kisi {
        Kisi { ad: String::from("Brug \"tavşan\""), yas: 7, puan: vec![1, -2, 9007199254740993] }
    }

    #[test]
    fn yazar() {
        assert_eq!(serde_json::to_string(&ornek()).unwrap(), METIN);
    }

    #[test]
    fn okur() {
        let k: Kisi = serde_json::from_str(METIN).unwrap();
        assert!(k == ornek());
    }

    #[test]
    fn deger_gidip_gelir() {
        let v: serde_json::Value = serde_json::from_str("{\"a\":[1.5,true,null,\"x\"],\"b\":{\"c\":-3}}").unwrap();
        assert_eq!(v.to_string(), "{\"a\":[1.5,true,null,\"x\"],\"b\":{\"c\":-3}}");
    }

    #[test]
    fn bozuk_girdi_hata_verir() {
        let e = serde_json::from_str::<Kisi>("{\"yas\":-1}").unwrap_err();
        assert_eq!(e.to_string(), "invalid value: integer `-1`, expected u32 at line 1 column 9");
    }
}
