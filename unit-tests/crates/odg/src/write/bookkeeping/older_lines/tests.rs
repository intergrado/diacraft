use super::*;

const PROPERTIES: &str = "<style:graphic-properties fo:wrap-option=\"no-wrap\"/>";

/// A styles part whose `office:styles` holds `common`.
fn part(common: &str) -> String {
    format!(
        "<office:document-styles xmlns:office=\"{OFFICE}\" xmlns:style=\"{STYLE}\" xmlns:fo=\"{FO}\"><office:styles>{common}</office:styles></office:document-styles>"
    )
}

fn default_style(inner: &str) -> String {
    format!("<style:default-style style:family=\"graphic\">{inner}</style:default-style>")
}

fn stated(part: &str) -> Option<String> {
    let mut work = WriteWork::default();
    state_no_wrap(part.as_bytes(), &Limits::default(), &mut work).unwrap().map(|bytes| String::from_utf8(bytes).unwrap())
}

#[test]
fn properties_that_say_nothing_get_the_attribute() {
    let before = part(&default_style("<style:graphic-properties fo:clip=\"none\"/><style:text-properties/>"));
    let after = part(&default_style("<style:graphic-properties fo:clip=\"none\" fo:wrap-option=\"no-wrap\"/><style:text-properties/>"));
    assert_eq!(stated(&before), Some(after));
    assert_eq!(
        stated(&part(&default_style("<style:graphic-properties />"))),
        Some(part(&default_style("<style:graphic-properties fo:wrap-option=\"no-wrap\" />")))
    );
}

#[test]
fn a_value_that_is_no_word_is_written_over() {
    let before = part(&default_style("<style:graphic-properties fo:wrap-option='none'/>"));
    assert_eq!(stated(&before), Some(part(&default_style("<style:graphic-properties fo:wrap-option='no-wrap'/>"))));
}

#[test]
fn a_style_that_says_a_word_stays() {
    for word in ["wrap", "no-wrap"] {
        let says = format!("<style:graphic-properties fo:wrap-option=\"{word}\"/>");
        assert_eq!(stated(&part(&default_style(&says))), None, "{word}");
        let second = format!("<style:graphic-properties/>{says}");
        assert_eq!(stated(&part(&default_style(&second))), None, "{word} second");
    }
}

#[test]
fn a_style_with_no_properties_gains_them_first() {
    let before = part(&default_style("<style:text-properties/>"));
    assert_eq!(stated(&before), Some(part(&default_style(&format!("{PROPERTIES}<style:text-properties/>")))));
    let empty = part("<style:default-style style:family=\"graphic\"/>");
    assert_eq!(stated(&empty), Some(part(&default_style(PROPERTIES))));
}

#[test]
fn other_styles_stay() {
    assert_eq!(stated(&part("<style:default-style style:family=\"paragraph\"/>")), None);
    assert_eq!(stated(&part("<style:style style:name=\"standard\" style:family=\"graphic\"/>")), None);
    assert_eq!(stated(&part("")), None);
    let outside = format!(
        "<office:document-styles xmlns:office=\"{OFFICE}\" xmlns:style=\"{STYLE}\"><office:automatic-styles><style:default-style style:family=\"graphic\"/></office:automatic-styles></office:document-styles>"
    );
    assert_eq!(stated(&outside), None);
}

#[test]
fn fo_is_declared_where_it_names_nothing_and_left_where_it_names_something_else() {
    let root = |extra: &str| {
        format!(
            "<office:document xmlns:office=\"{OFFICE}\" xmlns:s=\"{STYLE}\"{extra}><office:styles><s:default-style s:family=\"graphic\"><s:graphic-properties/></s:default-style></office:styles></office:document>"
        )
    };
    let made = stated(&root("")).unwrap();
    assert!(made.contains(&format!("<s:graphic-properties xmlns:fo=\"{FO}\" fo:wrap-option=\"no-wrap\"/>")), "{made}");
    assert_eq!(stated(&root(" xmlns:fo=\"urn:other\"")), None);
}

#[test]
fn a_binding_that_has_gone_out_of_scope_is_not_used() {
    let before = part(&default_style("<style:text-properties xmlns:fo=\"urn:other\"/>"));
    assert_eq!(stated(&before), Some(part(&default_style(&format!("{PROPERTIES}<style:text-properties xmlns:fo=\"urn:other\"/>")))));
}

#[test]
fn a_part_that_no_splice_can_be_made_in_stays() {
    let mut utf16 = vec![0xFF, 0xFE];
    utf16.extend(part(&default_style("")).encode_utf16().flat_map(u16::to_le_bytes));
    let mut work = WriteWork::default();
    assert_eq!(state_no_wrap(&utf16, &Limits::default(), &mut work).unwrap(), None);
    assert_eq!(stated("<office:document-styles>"), None);
}
