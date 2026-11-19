//! Phone entry on the login screen: the country list, matching a typed calling
//! code to a country, and grouping the national number as the user types.
//! Pure functions so the behaviour is covered by tests.

pub struct Country {
    pub iso: &'static str,
    pub code: &'static str,
    pub name: &'static str,
    /// Digit groups of the national number, `X` per digit; empty means
    /// groups of three.
    pub pattern: &'static str,
}

const fn c(iso: &'static str, code: &'static str, name: &'static str, pattern: &'static str) -> Country {
    Country { iso, code, name, pattern }
}

/// When several countries share a code, the first one listed is the default.
pub static COUNTRIES: &[Country] = &[
    c("RU", "7", "Россия", "XXX XXX XX XX"),
    c("KZ", "7", "Казахстан", "XXX XXX XX XX"),
    c("BY", "375", "Беларусь", "XX XXX XX XX"),
    c("UA", "380", "Украина", "XX XXX XX XX"),
    c("UZ", "998", "Узбекистан", "XX XXX XX XX"),
    c("KG", "996", "Киргизия", "XXX XXX XXX"),
    c("TJ", "992", "Таджикистан", "XX XXX XXXX"),
    c("TM", "993", "Туркмения", "XX XXXXXX"),
    c("AM", "374", "Армения", "XX XXX XXX"),
    c("AZ", "994", "Азербайджан", "XX XXX XX XX"),
    c("GE", "995", "Грузия", "XXX XXX XXX"),
    c("MD", "373", "Молдова", "XX XXX XXX"),
    c("US", "1", "США", "XXX XXX XXXX"),
    c("CA", "1", "Канада", "XXX XXX XXXX"),
    c("AU", "61", "Австралия", "XXX XXX XXX"),
    c("AT", "43", "Австрия", ""),
    c("AL", "355", "Албания", "XX XXX XXXX"),
    c("DZ", "213", "Алжир", "XXX XX XX XX"),
    c("AO", "244", "Ангола", "XXX XXX XXX"),
    c("AD", "376", "Андорра", "XX XX XX"),
    c("AR", "54", "Аргентина", ""),
    c("AF", "93", "Афганистан", "XXX XXX XXX"),
    c("BD", "880", "Бангладеш", ""),
    c("BH", "973", "Бахрейн", "XXXX XXXX"),
    c("BE", "32", "Бельгия", "XXX XX XX XX"),
    c("BG", "359", "Болгария", ""),
    c("BO", "591", "Боливия", "X XXX XXXX"),
    c("BA", "387", "Босния и Герцеговина", "XX XXX XXX"),
    c("BR", "55", "Бразилия", "XX XXXXX XXXX"),
    c("GB", "44", "Великобритания", "XXXX XXXXXX"),
    c("HU", "36", "Венгрия", "XX XXX XXXX"),
    c("VE", "58", "Венесуэла", "XXX XXX XXXX"),
    c("VN", "84", "Вьетнам", ""),
    c("GH", "233", "Гана", ""),
    c("GT", "502", "Гватемала", "X XXX XXXX"),
    c("DE", "49", "Германия", ""),
    c("GR", "30", "Греция", "XXX XXX XXXX"),
    c("DK", "45", "Дания", "XXXX XXXX"),
    c("DO", "1809", "Доминиканская Республика", "XXX XXXX"),
    c("EG", "20", "Египет", "XX XXXX XXXX"),
    c("IL", "972", "Израиль", "XX XXX XXXX"),
    c("IN", "91", "Индия", "XXXXX XXXXX"),
    c("ID", "62", "Индонезия", ""),
    c("JO", "962", "Иордания", "X XXXX XXXX"),
    c("IQ", "964", "Ирак", "XXX XXX XXXX"),
    c("IR", "98", "Иран", "XXX XXX XXXX"),
    c("IE", "353", "Ирландия", "XX XXX XXXX"),
    c("IS", "354", "Исландия", "XXX XXXX"),
    c("ES", "34", "Испания", "XXX XXX XXX"),
    c("IT", "39", "Италия", "XXX XXX XXXX"),
    c("YE", "967", "Йемен", "XXX XXX XXX"),
    c("KH", "855", "Камбоджа", ""),
    c("CM", "237", "Камерун", "XXXX XXXX"),
    c("QA", "974", "Катар", "XX XXX XXX"),
    c("KE", "254", "Кения", "XXX XXX XXX"),
    c("CY", "357", "Кипр", "XXXX XXXX"),
    c("CN", "86", "Китай", "XXX XXXX XXXX"),
    c("CO", "57", "Колумбия", "XXX XXX XXXX"),
    c("KR", "82", "Корея (Южная)", ""),
    c("KP", "850", "Корея (КНДР)", ""),
    c("CR", "506", "Коста-Рика", "XXXX XXXX"),
    c("CU", "53", "Куба", "XXXX XXXX"),
    c("KW", "965", "Кувейт", "XXXX XXXX"),
    c("LA", "856", "Лаос", ""),
    c("LV", "371", "Латвия", "XXX XXXXX"),
    c("LB", "961", "Ливан", ""),
    c("LY", "218", "Ливия", "XX XXX XXXX"),
    c("LT", "370", "Литва", "XXX XXXXX"),
    c("LI", "423", "Лихтенштейн", ""),
    c("LU", "352", "Люксембург", ""),
    c("MU", "230", "Маврикий", ""),
    c("MK", "389", "Северная Македония", "XX XXX XXX"),
    c("MY", "60", "Малайзия", ""),
    c("MV", "960", "Мальдивы", "XXX XXXX"),
    c("MT", "356", "Мальта", "XX XX XX XX"),
    c("MA", "212", "Марокко", "XX XXX XXXX"),
    c("MX", "52", "Мексика", ""),
    c("MC", "377", "Монако", ""),
    c("MN", "976", "Монголия", "XX XX XXXX"),
    c("MM", "95", "Мьянма", ""),
    c("NP", "977", "Непал", "XX XXXX XXXX"),
    c("NG", "234", "Нигерия", ""),
    c("NL", "31", "Нидерланды", "X XX XX XX XX"),
    c("NZ", "64", "Новая Зеландия", "XXXX XXXX"),
    c("NO", "47", "Норвегия", "XXXX XXXX"),
    c("AE", "971", "ОАЭ", "XX XXX XXXX"),
    c("OM", "968", "Оман", "XXXX XXXX"),
    c("PK", "92", "Пакистан", "XXX XXX XXXX"),
    c("PS", "970", "Палестина", "XXX XX XXXX"),
    c("PA", "507", "Панама", "XXXX XXXX"),
    c("PY", "595", "Парагвай", "XXX XXX XXX"),
    c("PE", "51", "Перу", "XXX XXX XXX"),
    c("PL", "48", "Польша", "XXX XXX XXX"),
    c("PT", "351", "Португалия", "X XXXX XXXX"),
    c("RO", "40", "Румыния", "XXX XXX XXX"),
    c("SA", "966", "Саудовская Аравия", "XX XXX XXXX"),
    c("RS", "381", "Сербия", "XX XXX XXXX"),
    c("SG", "65", "Сингапур", "XXXX XXXX"),
    c("SY", "963", "Сирия", "XXX XXX XXX"),
    c("SK", "421", "Словакия", "XXX XXX XXX"),
    c("SI", "386", "Словения", "XX XXX XXX"),
    c("SD", "249", "Судан", "XX XXX XXXX"),
    c("TH", "66", "Таиланд", "X XXXX XXXX"),
    c("TW", "886", "Тайвань", "XXX XXX XXX"),
    c("TZ", "255", "Танзания", "XX XXX XXXX"),
    c("TN", "216", "Тунис", "XX XXX XXX"),
    c("TR", "90", "Турция", "XXX XXX XXXX"),
    c("UG", "256", "Уганда", "XX XXX XXXX"),
    c("UY", "598", "Уругвай", "X XXX XXXX"),
    c("PH", "63", "Филиппины", "XXX XXX XXXX"),
    c("FI", "358", "Финляндия", ""),
    c("FR", "33", "Франция", "X XX XX XX XX"),
    c("HR", "385", "Хорватия", ""),
    c("ME", "382", "Черногория", ""),
    c("CZ", "420", "Чехия", "XXX XXX XXX"),
    c("CL", "56", "Чили", "X XXXX XXXX"),
    c("CH", "41", "Швейцария", "XX XXX XXXX"),
    c("SE", "46", "Швеция", "XX XXX XXXX"),
    c("LK", "94", "Шри-Ланка", "XX XXX XXXX"),
    c("EC", "593", "Эквадор", "XX XXX XXXX"),
    c("EE", "372", "Эстония", "XXXX XXXX"),
    c("ET", "251", "Эфиопия", "XX XXX XXXX"),
    c("ZA", "27", "ЮАР", "XX XXX XXXX"),
    c("JP", "81", "Япония", "XX XXXX XXXX"),
];

include!(concat!(env!("OUT_DIR"), "/flags.rs"));

pub fn by_iso(iso: &str) -> Option<&'static Country> {
    COUNTRIES.iter().find(|c| c.iso == iso)
}

pub fn digits(s: &str) -> String {
    s.chars().filter(char::is_ascii_digit).collect()
}

/// Longest calling code that `d` starts with; `d` holds digits only.
fn longest_prefix(d: &str) -> Option<&'static str> {
    COUNTRIES
        .iter()
        .map(|c| c.code)
        .filter(|code| d.starts_with(code))
        .max_by_key(|code| code.len())
}

/// Result of editing the calling-code field.
#[derive(Debug, PartialEq, Eq)]
pub struct CodeSplit {
    /// What stays in the code field.
    pub code: String,
    /// Digits that belong to the national number (pasted full numbers, or
    /// typing past a complete code); the UI moves them and the focus over.
    pub rest: String,
    /// True when the code is complete and no longer code could follow.
    pub complete: bool,
}

/// Splits what the user typed in the code field (`+7977...`, `380`, ...).
pub fn split_code(input: &str) -> CodeSplit {
    let d = digits(input);
    let longer_possible = |p: &str| COUNTRIES.iter().any(|c| c.code.len() > p.len() && c.code.starts_with(p));
    let exact = COUNTRIES.iter().any(|c| c.code == d);
    if exact && !longer_possible(&d) {
        return CodeSplit { code: d, rest: String::new(), complete: true };
    }
    if exact || longer_possible(&d) || d.len() <= 1 {
        return CodeSplit { code: d, rest: String::new(), complete: false };
    }
    match longest_prefix(&d) {
        Some(code) => CodeSplit {
            code: code.to_string(),
            rest: d[code.len()..].to_string(),
            complete: true,
        },
        // Unknown code: keep at most four digits, like Telegram's field.
        None => CodeSplit { code: d.chars().take(4).collect(), rest: String::new(), complete: false },
    }
}

/// The country to show for a code and the national digits typed so far.
pub fn country_for(code: &str, national: &str) -> Option<&'static Country> {
    match code {
        // +7 6xx / 7xx are Kazakh numbers.
        "7" if national.starts_with('6') || national.starts_with('7') => by_iso("KZ"),
        _ => COUNTRIES.iter().find(|c| c.code == code),
    }
}

/// Groups national digits by the country's pattern; extra digits past the
/// pattern are appended as typed so nothing the user entered is lost.
pub fn format_national(pattern: &str, d: &str) -> String {
    let pattern = if pattern.is_empty() { "XXX XXX XXX XXX XXX" } else { pattern };
    let mut out = String::new();
    let mut ds = d.chars();
    let mut pending_sep = String::new();
    for p in pattern.chars() {
        if p == 'X' {
            match ds.next() {
                Some(ch) => {
                    out.push_str(&pending_sep);
                    pending_sep.clear();
                    out.push(ch);
                }
                None => return out,
            }
        } else {
            pending_sep.push(p);
        }
    }
    out.extend(ds);
    out
}

/// Placeholder for the number field, e.g. `000 000 00 00`.
pub fn placeholder(pattern: &str) -> String {
    if pattern.is_empty() {
        "Номер телефона".into()
    } else {
        pattern.replace('X', "0")
    }
}

/// National digits after an edit of the formatted number field. Deleting a
/// separator (which formatting would put straight back) deletes the digit
/// before it instead, so Backspace never gets stuck.
pub fn edited_national(old: &str, new: &str) -> String {
    let (od, nd) = (digits(old), digits(new));
    if nd != od || new.chars().count() >= old.chars().count() {
        return nd;
    }
    let p = old.chars().zip(new.chars()).take_while(|(a, b)| a == b).count();
    let before = old.chars().take(p).filter(char::is_ascii_digit).count();
    if before == 0 {
        return nd;
    }
    nd.chars()
        .enumerate()
        .filter(|(i, _)| *i != before - 1)
        .map(|(_, c)| c)
        .collect()
}

/// Countries whose name or code matches a search query, in list order.
pub fn search(query: &str) -> Vec<&'static Country> {
    let q = query.trim().trim_start_matches('+').to_lowercase();
    if q.is_empty() {
        return COUNTRIES.iter().collect();
    }
    let mut v: Vec<&Country> = COUNTRIES
        .iter()
        .filter(|c| c.name.to_lowercase().contains(&q) || c.code.starts_with(&q) || c.iso.eq_ignore_ascii_case(&q))
        .collect();
    // Names that start with the query first.
    v.sort_by_key(|c| !c.name.to_lowercase().starts_with(&q));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_country_has_a_flag() {
        for c in COUNTRIES {
            assert!(flag_svg(c.iso).is_some(), "{}", c.iso);
        }
    }

    #[test]
    fn isos_are_unique() {
        for (i, a) in COUNTRIES.iter().enumerate() {
            assert!(COUNTRIES[i + 1..].iter().all(|b| b.iso != a.iso), "{}", a.iso);
            assert!(a.code.chars().all(|c| c.is_ascii_digit()), "{}", a.iso);
        }
    }

    #[test]
    fn code_field_splits_pasted_numbers() {
        assert_eq!(
            split_code("+7 977 947 25 13"),
            CodeSplit { code: "7".into(), rest: "9779472513".into(), complete: true }
        );
        assert_eq!(
            split_code("+380501234567"),
            CodeSplit { code: "380".into(), rest: "501234567".into(), complete: true }
        );
    }

    #[test]
    fn code_field_waits_while_a_longer_code_is_possible() {
        // 3 → 30/31/33/34/36/39/35x/37x/38x...
        assert!(!split_code("3").complete);
        assert!(!split_code("37").complete);
        assert!(split_code("375").complete);
        assert!(split_code("7").complete);
        // 1 could still become 1809.
        assert!(!split_code("1").complete);
        assert_eq!(split_code("+1 202").code, "1");
        assert_eq!(split_code("+1 202").rest, "202");
    }

    #[test]
    fn country_detection() {
        assert_eq!(country_for("7", "977").unwrap().iso, "RU");
        assert_eq!(country_for("7", "701").unwrap().iso, "KZ");
        assert_eq!(country_for("380", "").unwrap().iso, "UA");
        assert!(country_for("999", "").is_none());
    }

    #[test]
    fn formatting() {
        let ru = by_iso("RU").unwrap().pattern;
        assert_eq!(format_national(ru, "977"), "977");
        assert_eq!(format_national(ru, "9779"), "977 9");
        assert_eq!(format_national(ru, "9779472513"), "977 947 25 13");
        assert_eq!(format_national(ru, "97794725139"), "977 947 25 139");
        assert_eq!(format_national("", "1234567"), "123 456 7");
        assert_eq!(placeholder(ru), "000 000 00 00");
    }

    #[test]
    fn backspace_over_a_separator_removes_a_digit() {
        assert_eq!(edited_national("977 9", "977"), "977");
        // Cursor after the space in "977 947", Backspace deletes the space.
        assert_eq!(edited_national("977 947", "977947"), "97947");
        assert_eq!(edited_national("977", "9771"), "9771");
    }

    #[test]
    fn search_by_name_and_code() {
        assert_eq!(search("каз")[0].iso, "KZ");
        assert_eq!(search("+380")[0].iso, "UA");
        assert_eq!(search("").len(), COUNTRIES.len());
    }
}
