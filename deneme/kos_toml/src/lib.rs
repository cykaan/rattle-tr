//! toml'u kullanan küçük program: çevrilen kod Rattle'da yalnız derleniyor mu, doğru da çalışıyor mu?
pub fn yeniden_yaz(metin: &str) -> Result<String, String> {
    let t: toml::Table = toml::from_str(metin).map_err(|e| e.to_string())?;
    toml::to_string(&t).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gidip_gelir() {
        let metin = "ad = \"brug\"\npuan = [1, 2.5, true]\n\n[ev]\ntarih = 2026-12-22T21:00:00Z\n";
        assert_eq!(yeniden_yaz(metin).unwrap(), metin);
    }

    #[test]
    fn bozuk_girdi_hata_verir() {
        assert!(yeniden_yaz("a = [1, 2").is_err());
    }
}
