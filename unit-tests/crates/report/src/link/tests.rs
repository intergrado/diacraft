use super::*;

fn address_of(link: Option<&Link>) -> Option<&str> {
    match link?.target() {
        Target::Address(address) => Some(address),
        Target::Anchor(_) => None,
    }
}

#[test]
fn an_address_of_a_followed_scheme_is_a_link_in_any_letter_case_with_its_ends_cleared() {
    for (text, expected) in [
        ("HTTPS://a.b", "HTTPS://a.b"),
        (" mailto:a@b.c ", "mailto:a@b.c"),
        ("http://a.b/c?d=1#e", "http://a.b/c?d=1#e"),
        ("Ftp://a.b", "Ftp://a.b"),
        ("ftps://a.b", "ftps://a.b"),
        ("\u{0}\t https://a.b/it's \u{85}\n", "https://a.b/it's"),
        ("https://é.example/ü", "https://é.example/ü"),
    ] {
        let link = Link::address(text);
        assert_eq!(address_of(link.as_ref()), Some(expected), "{text:?}");
    }
}

#[test]
fn any_other_text_is_no_link() {
    let too_long = format!("https://{}", "a".repeat(8_185));
    assert_eq!(too_long.len(), 8_193);
    for text in [
        "JaVaScript:x",
        "java\tscript:x",
        "ht\ttps://a.b",
        "data:text/html,x",
        "file:///x",
        "//a.b",
        "https://",
        "mailto:",
        "",
        "   ",
        "a.b",
        "https ://a.b",
        "https://a.b c",
        "https://a.b\u{a0}c",
        "https://a.b\u{1}c",
        "https://a.b\"c",
        "https://a.b<c",
        "https://a.b>c",
        "https://a.b\\c",
        "https://a.b`c",
        "https://a.b/\u{fffe}c",
        "https://a.b/\u{ffff}",
        "httpsé://a.b",
        &too_long,
    ] {
        assert_eq!(Link::address(text), None, "{text:?}");
    }
}

#[test]
fn the_longest_address_is_8192_bytes() {
    let longest = format!("https://{}", "a".repeat(8_184));
    assert_eq!(longest.len(), 8_192);
    assert_eq!(address_of(Link::address(&longest).as_ref()), Some(longest.as_str()));
}

#[test]
fn an_anchor_link_goes_to_its_anchor() {
    let anchor = Anchor::new("r", &[3, 17]);
    assert_eq!(Link::anchor(anchor.clone()).target(), Target::Anchor(&anchor));
}
