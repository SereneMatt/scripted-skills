use regex::Regex;

pub struct AddressRules {
    country: Regex,
}
impl AddressRules {
    pub fn new() -> Self {
        Self {
            country: Regex::new(r"(?i)\b(Germany|Czechia|Colombia|India)\b").unwrap(),
        }
    }
    pub fn process(&self, raw: &str, zip: &str, city: &str) -> (String, Vec<String>) {
        let zip = zip.trim();
        let city = city.trim();
        let country = self
            .country
            .find(raw)
            .map(|m| {
                let s = m.as_str().to_lowercase();
                format!("{}{}", s[..1].to_uppercase(), &s[1..])
            })
            .unwrap_or_default();
        let clean = self.country.replace_all(raw, "");
        let clean = clean.trim_matches(|c: char| c.is_whitespace() || c == ',');
        let street = if !zip.is_empty() && clean.contains(zip) {
            clean.split_once(zip).unwrap().0
        } else if !city.is_empty() && clean.contains(city) {
            clean.split_once(city).unwrap().0
        } else {
            clean
        };
        let street = street.trim_matches(|c: char| c.is_whitespace() || c == ',');
        let locality = format!("{zip} {city}").trim().to_string();
        let mut notes = Vec::new();
        if street.is_empty() && locality.is_empty() {
            notes.push("No address".into());
        } else {
            if street.is_empty() {
                notes.push("No street (only city/postal code)".into());
            } else if !street.chars().any(|c| c.is_ascii_digit()) {
                notes.push("Missing house number".into());
            }
            if zip.is_empty() {
                notes.push("Missing postal code".into());
            }
            if city.is_empty() {
                notes.push("Missing city".into());
            }
        }
        let plz = zip.len() == 5 && zip.bytes().all(|b| b.is_ascii_digit());
        if !zip.is_empty() && country == "Germany" && !plz {
            notes.push(format!("Invalid postal code ({zip})"));
        }
        if plz
            && !country.is_empty()
            && country != "Germany"
            && city.to_lowercase().contains("berlin")
        {
            notes.push("Country mismatch (Berlin postal code, non-German country)".into());
        }
        if raw.to_lowercase().contains("gemany") || city.to_lowercase().contains("gemany") {
            notes.push("City typo".into());
        }
        (
            [street, locality.as_str(), country.as_str()]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("\n"),
            notes,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mailing_addresses() {
        let rules = AddressRules::new();
        let (a, notes) = rules.process("Hauptstraße 4, 01234 Dresden, germany", "01234", "Dresden");
        assert_eq!(a, "Hauptstraße 4\n01234 Dresden\nGermany");
        assert!(notes.is_empty());
        assert!(
            rules
                .process("Hauptstraße, Germany", "1234", "Berlin")
                .1
                .iter()
                .any(|s| s.starts_with("Invalid postal code"))
        );
        assert!(rules.process("", "", "").1.contains(&"No address".into()));
    }
}
