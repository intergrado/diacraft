use super::*;

/// An export as the system writes it: a header, a property list and a dictionary with keys and values in turn.
fn export_of(dictionary: &str) -> String {
    let doctype = r#"<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">"#;
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n{doctype}\n<plist version=\"1.0\">\n{dictionary}\n</plist>\n")
}

#[test]
fn each_key_of_an_export_has_its_value_as_written() {
    let export = export_of(
        "<dict>\n\t<key>NSNavLastRootDirectory</key>\n\t<string>~/Documents &amp; Drawings</string>\n\t<key>NSWindow Frame NSNavPanelAutosaveName</key>\n\t\
         <string>1 2 800 600</string>\n\t<key>expanded</key>\n\t<true/>\n\t<key>recent</key>\n\t<array>\n\t\t<integer>1</integer>\n\t</array>\n</dict>",
    );
    let values = values_of(export.as_bytes()).unwrap();
    let read: Vec<(&str, &str)> = values.iter().map(|(key, value)| (key.as_str(), value.as_str())).collect();
    assert_eq!(
        read,
        [
            ("NSNavLastRootDirectory", "<string>~/Documents &amp; Drawings</string>"),
            ("NSWindow Frame NSNavPanelAutosaveName", "<string>1 2 800 600</string>"),
            ("expanded", "<true/>"),
            ("recent", "<array>\n\t\t<integer>1</integer>\n\t</array>"),
        ]
    );
}

#[test]
fn a_store_with_nothing_has_no_keys() {
    assert_eq!(values_of(export_of("<dict/>").as_bytes()).unwrap(), Values::new());
}

#[test]
fn what_is_not_a_dictionary_of_keys_and_values_is_refused_in_words() {
    for (text, words) in [
        (export_of("<array/>"), "holds no dictionary"),
        (export_of("<dict><string>x</string></dict>"), "not keys and values in turn"),
        (export_of("<dict><key>a</key></dict>"), "not keys and values in turn"),
        ("not a property list".to_owned(), "could not be read"),
    ] {
        let refused = values_of(text.as_bytes()).unwrap_err();
        assert!(refused.contains(words), "{text}: {refused}");
    }
}
