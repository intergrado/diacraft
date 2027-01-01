use super::*;

#[test]
fn every_code_of_the_tables_is_in_the_list_of_currencies() {
    for pair in REGIONS.split_whitespace() {
        let (region, code) = pair.split_once(':').unwrap_or_else(|| panic!("{pair} is no pair"));
        assert_eq!(region.len(), 2, "{pair}");
        assert!(currency_by_code(code).is_some(), "{pair}");
    }
    for (_, code) in OWN_SIGNS {
        assert!(currency_by_code(code).is_some(), "{code}");
    }
    for (_, users, other) in SHARED_SIGNS {
        assert!(users.split(' ').chain(other).all(|code| currency_by_code(code).is_some()), "{users}");
    }
}

#[test]
fn a_locale_says_the_currency_of_its_region() {
    let code = |locale: &str| of_locale(locale).map(|currency| currency.code);
    assert_eq!(code("de_DE.UTF-8"), Some("EUR"));
    assert_eq!(code("en-US"), Some("USD"));
    assert_eq!(code("sr_latn_rs"), Some("RSD"));
    // The euro since 1 January 2026.
    assert_eq!(code("bg_BG.UTF-8"), Some("EUR"));
    for none in ["C", "POSIX", "en", "eo", "", "en-001"] {
        assert_eq!(code(none), None, "{none}");
    }
}
