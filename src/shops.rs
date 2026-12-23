//! Shops by country. `{q}` is replaced with the search text.

pub struct Country {
    /// ISO code, also the Google country code in lower case.
    pub code: &'static str,
    pub language: &'static str,
    pub currency: &'static str,
    pub shops: &'static [(&'static str, &'static str)],
}

pub const COUNTRIES: &[Country] = &[
    Country { code: "PL", language: "pl", currency: "PLN", shops: &[
        ("Ceneo", "https://www.ceneo.pl/;szukaj-{q}"),
        ("Allegro", "https://allegro.pl/listing?string={q}"),
        ("Amazon.pl", "https://www.amazon.pl/s?k={q}"),
        ("x-kom", "https://www.x-kom.pl/szukaj?q={q}"),
        ("Media Expert", "https://www.mediaexpert.pl/search?query%5Bquerystring%5D={q}"),
        ("RTV Euro AGD", "https://www.euro.com.pl/search.bhtml?keyword={q}"),
        ("Empik", "https://www.empik.com/szukaj/produkt?q={q}"),
    ]},
    Country { code: "FR", language: "fr", currency: "EUR", shops: &[
        ("Idealo", "https://www.idealo.fr/prechcat.html?q={q}"),
        ("leDénicheur", "https://ledenicheur.fr/search?search={q}"),
        ("Amazon.fr", "https://www.amazon.fr/s?k={q}"),
        ("Fnac", "https://www.fnac.com/SearchResult/ResultList.aspx?Search={q}"),
        ("Darty", "https://www.darty.com/nav/recherche?text={q}"),
        ("Boulanger", "https://www.boulanger.com/resultats?tr={q}"),
        ("Cdiscount", "https://www.cdiscount.com/search/10/{q}.html"),
    ]},
    Country { code: "PT", language: "pt", currency: "EUR", shops: &[
        ("KuantoKusta", "https://www.kuantokusta.pt/search?q={q}"),
        ("Worten", "https://www.worten.pt/search?query={q}"),
        ("Fnac", "https://www.fnac.pt/SearchResult/ResultList.aspx?Search={q}"),
        ("PCDIGA", "https://www.pcdiga.com/search?query={q}"),
        ("Amazon.es", "https://www.amazon.es/s?k={q}"),
    ]},
    Country { code: "ES", language: "es", currency: "EUR", shops: &[
        ("Idealo", "https://www.idealo.es/resultados.html?q={q}"),
        ("Amazon.es", "https://www.amazon.es/s?k={q}"),
        ("PcComponentes", "https://www.pccomponentes.com/search/?query={q}"),
        ("El Corte Inglés", "https://www.elcorteingles.es/search-nwx/?s={q}"),
    ]},
    Country { code: "DE", language: "de", currency: "EUR", shops: &[
        ("Idealo", "https://www.idealo.de/preisvergleich/MainSearchProductCategory.html?q={q}"),
        ("Geizhals", "https://geizhals.de/?fs={q}"),
        ("Amazon.de", "https://www.amazon.de/s?k={q}"),
        ("MediaMarkt", "https://www.mediamarkt.de/de/search.html?query={q}"),
    ]},
    Country { code: "UA", language: "uk", currency: "UAH", shops: &[
        ("Hotline", "https://hotline.ua/ua/sr/?q={q}"),
        ("Rozetka", "https://rozetka.com.ua/ua/search/?text={q}"),
        ("E-Katalog", "https://ek.ua/ek-list.php?search_={q}"),
    ]},
];

pub fn country(code: &str) -> &'static Country {
    COUNTRIES.iter().find(|c| c.code == code).unwrap_or(&COUNTRIES[0])
}

pub fn encode(q: &str) -> String {
    let mut out = String::new();
    for b in q.trim().bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => out.push(b as char),
            _ => out += &format!("%{b:02X}"),
        }
    }
    out
}

/// Shops of the country plus Google Shopping.
pub fn links(country: &Country, query: &str) -> Vec<(&'static str, String)> {
    let q = encode(query);
    let google = format!("https://www.google.com/search?tbm=shop&gl={}&hl={}&q={q}", country.code.to_lowercase(), country.language);
    let mut all = vec![("Google Shopping", google)];
    all.extend(country.shops.iter().map(|(name, url)| (*name, url.replace("{q}", &q))));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shop_has_a_search_link() {
        for c in COUNTRIES {
            assert!(c.shops.len() >= 3);
            assert!(c.shops.iter().all(|(_, u)| u.starts_with("https://") && u.matches("{q}").count() == 1));
        }
        assert_eq!(links(country("PL"), "żelazko 2&x")[1].1, "https://www.ceneo.pl/;szukaj-%C5%BCelazko%202%26x");
    }
}
