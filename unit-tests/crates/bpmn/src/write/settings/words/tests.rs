use super::*;

fn words(text: &str) -> Vec<&str> {
    before_colons(text).collect()
}

#[test]
fn a_word_directly_before_a_colon_is_found_and_no_other() {
    for (text, found) in [
        ("t:Task_1", &["t"][..]),
        ("acme:Kind beta:Kind", &["acme", "beta"]),
        ("a:b:c", &["a", "b"]),
        ("${x > acme:limit(1)}", &["acme"]),
        ("note: see below", &["note"]),
        ("http://example.com/", &["http"]),
        ("é.1:x", &["é.1"]),
        // A digit, a dot and a hyphen are in a name but begin none.
        ("9-beta:x", &["beta"]),
        ("12:30", &[]),
        ("a : b", &[]),
        (":a", &[]),
        ("::", &[]),
        ("a", &[]),
        ("", &[]),
    ] {
        assert_eq!(words(text), found, "{text}");
    }
}

#[test]
fn a_long_value_gives_each_word_once_however_many_colons_it_has() {
    let text = "a:".repeat(100_000);
    assert_eq!(words(&text).len(), 100_000);
    // One run of a million characters that begin no name.
    let text = format!("{}:", "1".repeat(1 << 20));
    assert!(words(&text).is_empty());
}
