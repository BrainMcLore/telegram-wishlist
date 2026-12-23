//! Reading and showing prices in the formats used by different countries.

use std::collections::BTreeMap;

pub const CURRENCIES: [&str; 6] = ["EUR", "PLN", "UAH", "USD", "GBP", "CZK"];

/// Currencies the user can count everything in.
pub const MAIN: [&str; 4] = ["PLN", "USD", "UAH", "EUR"];

pub fn symbol(code: &str) -> &str {
    match code {
        "EUR" => "€",
        "PLN" => "zł",
        "UAH" => "₴",
        "USD" => "$",
        "GBP" => "£",
        "CZK" => "Kč",
        other => other,
    }
}

fn detect_currency(s: &str) -> Option<&'static str> {
    let low = s.to_lowercase();
    [
        ("€", "EUR"), ("eur", "EUR"), ("zł", "PLN"), ("pln", "PLN"), ("₴", "UAH"), ("грн", "UAH"),
        ("uah", "UAH"), ("£", "GBP"), ("gbp", "GBP"), ("kč", "CZK"), ("czk", "CZK"), ("$", "USD"), ("usd", "USD"),
    ]
    .into_iter()
    .find(|(mark, _)| low.contains(mark))
    .map(|(_, code)| code)
}

/// "1 299,00 zł", "€1,299.00", "1.299 €", "12.99" -> amount
pub fn parse_amount(s: &str) -> Option<f64> {
    let start = s.find(|c: char| c.is_ascii_digit())?;
    let mut num = String::new();
    for c in s[start..].chars() {
        match c {
            '0'..='9' | '.' | ',' => num.push(c),
            ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}' | '\'' => {}
            _ => break,
        }
    }
    let num = num.trim_end_matches(['.', ',']);
    // The last separator is decimal unless it groups thousands: exactly three digits after it.
    let decimal = num.rfind(['.', ',']).filter(|&i| {
        let sep = num[i..].chars().next().unwrap_or('.');
        let mixed = num.contains('.') && num.contains(',');
        let repeated = num.matches(sep).count() > 1;
        !repeated && (mixed || num.len() - i - 1 != 3 || num.starts_with('0'))
    });
    let digits = |s: &str| s.chars().filter(char::is_ascii_digit).collect::<String>();
    let text = match decimal {
        Some(i) => format!("{}.{}", digits(&num[..i]), digits(&num[i..])),
        None => digits(num),
    };
    text.parse().ok().filter(|v: &f64| v.is_finite() && *v < 1e9)
}

pub fn parse_price(s: &str) -> Option<(f64, Option<&'static str>)> {
    Some((parse_amount(s)?, detect_currency(s)))
}

pub fn format(amount: f64, code: &str) -> String {
    let cents = (amount * 100.0).round() as i64;
    let whole = (cents / 100).to_string();
    let mut out = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push('\u{a0}');
        }
        out.push(c);
    }
    if cents % 100 != 0 {
        out += &format!(",{:02}", cents % 100);
    }
    format!("{out}\u{a0}{}", symbol(code))
}

/// `rates` holds units per one euro.
pub fn convert(amount: f64, from: &str, to: &str, rates: &BTreeMap<String, f64>) -> Option<f64> {
    let rate = |c: &str| if c == "EUR" { Some(1.0) } else { rates.get(c).copied().filter(|r| *r > 0.0) };
    if from == to { Some(amount) } else { Some(amount / rate(from)? * rate(to)?) }
}

/// "≈ 258 €" for a price in another currency.
pub fn about(amount: f64, from: &str, to: &str, rates: &BTreeMap<String, f64>) -> Option<String> {
    let value = convert(amount, from, to, rates).filter(|_| from != to)?;
    Some(format!("≈\u{a0}{}", format(if value < 100.0 { value } else { value.round() }, to)))
}

/// Sums prices in `target`. Currencies without a rate are kept separate.
pub fn total<'a>(
    prices: impl Iterator<Item = (f64, &'a str)>,
    target: &str,
    rates: &BTreeMap<String, f64>,
) -> String {
    let mut sums = BTreeMap::<String, f64>::new();
    for (amount, code) in prices {
        let (amount, code) = convert(amount, code, target, rates).map_or((amount, code), |a| (a, target));
        *sums.entry(code.into()).or_default() += amount;
    }
    let main = sums.remove(target).unwrap_or(0.0);
    let mut parts = Vec::new();
    if main > 0.0 || sums.is_empty() {
        parts.push(format(main.round(), target));
    }
    parts.extend(sums.iter().map(|(c, v)| format(v.round(), c)));
    parts.join(" + ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_local_formats() {
        for (text, amount, code) in [
            ("1 299,00 zł", 1299.0, Some("PLN")),
            ("1\u{202f}299,99\u{a0}€", 1299.99, Some("EUR")),
            ("€1,299.00", 1299.0, Some("EUR")),
            ("1.299 €", 1299.0, Some("EUR")),
            ("1.299,5 €", 1299.5, Some("EUR")),
            ("13 999 грн", 13999.0, Some("UAH")),
            ("12.99", 12.99, None),
            ("1,234,567", 1234567.0, None),
            ("od 49,90 zł", 49.9, Some("PLN")),
            ("$0.999", 0.999, Some("USD")),
        ] {
            assert_eq!(parse_price(text), Some((amount, code)), "{text}");
        }
        assert_eq!(parse_price("brak"), None);
    }

    #[test]
    fn shows_the_price_in_the_main_currency() {
        let rates = BTreeMap::from([("PLN".to_string(), 4.0), ("UAH".to_string(), 48.0)]);
        assert_eq!(about(1099.0, "PLN", "EUR", &rates).as_deref(), Some("≈\u{a0}275\u{a0}€"));
        assert_eq!(about(10.0, "PLN", "EUR", &rates).as_deref(), Some("≈\u{a0}2,50\u{a0}€"));
        assert_eq!(about(4.0, "PLN", "UAH", &rates).as_deref(), Some("≈\u{a0}48\u{a0}₴"));
        assert_eq!(about(5.0, "EUR", "EUR", &rates), None);
        assert_eq!(about(5.0, "USD", "EUR", &rates), None);
    }

    #[test]
    fn totals_convert_or_stay_separate() {
        let rates = BTreeMap::from([("PLN".to_string(), 4.0)]);
        let prices = [(10.0, "EUR"), (40.0, "PLN"), (500.0, "UAH")];
        assert_eq!(total(prices.into_iter(), "EUR", &rates), "20\u{a0}€ + 500\u{a0}₴");
        assert_eq!(total(prices.into_iter(), "UAH", &rates), "500\u{a0}₴ + 10\u{a0}€ + 40\u{a0}zł");
        assert_eq!(format(1234567.5, "PLN"), "1\u{a0}234\u{a0}567,50\u{a0}zł");
    }
}
