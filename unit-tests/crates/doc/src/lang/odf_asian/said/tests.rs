use super::Said;

/// The language that the attributes `attrs` of one style say of Asian letters.
fn said(attrs: &[(&str, &str)]) -> Option<String> {
    Said::of(attrs.iter().copied())?.language()
}

#[test]
fn only_japanese_chinese_and_korean_of_the_asian_triplet_are_languages_here() {
    assert_eq!(said(&[("style:language-asian", "zh"), ("style:country-asian", "TW")]).as_deref(), Some("zh-TW"));
    assert_eq!(said(&[("style:language-asian", "ja"), ("style:country-asian", "none")]).as_deref(), Some("ja"));
    assert_eq!(said(&[("style:language-asian", "zh"), ("style:rfc-language-tag-asian", "zh-Hant-HK")]).as_deref(), Some("zh-Hant-HK"));
    for none in ["zxx", "none", "en", "de_DE", ""] {
        assert_eq!(said(&[("style:language-asian", none), ("style:country-asian", "CN")]), None, "{none}");
    }
    assert_eq!(said(&[("fo:language", "ja"), ("style:country-asian", "JP")]), None, "the Latin triplet and a country alone say nothing");
}
