use super::*;
use crate::test_support::scale_reads;

const ROOT: &str = concat!(
    r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0" "#,
    r#"xmlns:ooo="http://openoffice.org/2004/office" office:version="1.4""#
);

const OFFICE: &str = r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0""#;
const CONFIG: &str = r#"xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0""#;

/// The settings `inner`, whose first element has the attributes `more`, as they stand in a file whose root declares what `root` says.
struct Case {
    what: &'static str,
    root: &'static str,
    more: &'static str,
    inner: String,
    scale: Option<Scale>,
}

fn settings(inner: &str) -> String {
    format!("<office:document-settings {ROOT}><office:settings>{inner}</office:settings></office:document-settings>")
}

/// A set of the items `items`, each with its name and its number.
fn set(name: &str, items: &[(&str, &str)]) -> String {
    let items: String = items
        .iter()
        .map(|(name, number)| format!(r#"<config:config-item config:name="{name}" config:type="int">{number}</config:config-item>"#))
        .collect();
    format!(r#"<config:config-item-set config:name="{name}">{items}</config:config-item-set>"#)
}

fn said(part: &str) -> Option<Scale> {
    scale_in(part.as_bytes(), &Limits::default(), &mut Work::default())
}

fn made(part: &str, scale: Option<Scale>) -> Option<String> {
    let made = saying(part.as_bytes(), scale, &Limits::default(), &mut Work::default()).unwrap();
    made.map(|made| String::from_utf8(made).unwrap())
}

#[test]
fn the_scale_is_the_two_items_of_the_configuration() {
    let of =
        |paper: &str, drawing: &str| said(&settings(&set(SET, &[("ScaleNumerator", paper), ("IsSnapToGrid", "7"), ("ScaleDenominator", drawing)])));
    assert_eq!(of("1", "50"), Scale::of(1.0, 50.0));
    assert_eq!(of(" 2 ", "50"), Scale::of(1.0, 25.0));
    for (paper, drawing) in [("1", "1"), ("0", "5"), ("-1", "5"), ("one", "5"), ("", "5")] {
        assert_eq!(of(paper, drawing), None, "{paper} to {drawing}");
    }
    assert_eq!(said(&settings(&set("ooo:view-settings", &[("ScaleNumerator", "1"), ("ScaleDenominator", "50")]))), None, "items of another set");
    assert_eq!(said(&settings(&set(SET, &[("ScaleDenominator", "50")]))), None, "one item alone");
    assert_eq!(said("no markup"), None);
}

#[test]
fn a_scale_is_put_where_the_settings_have_a_place_for_it() {
    let scale = Scale::of(1.0, 50.0);
    let both = [("ScaleNumerator", "1"), ("ScaleDenominator", "50")];
    let whole = settings(&set(SET, &both));
    let flat = |inner: &str| format!("<office:document {ROOT}><office:meta/>{inner}<office:body/></office:document>");
    let empty = |name: &str| format!(r#"<config:config-item-set config:name="{name}"/>"#);
    for (part, wanted) in [
        (settings(&set(SET, &[("ScaleNumerator", "1"), ("ScaleDenominator", "10")])), Some(whole.clone())),
        (settings(&set(SET, &[("ScaleNumerator", "1")])), Some(whole.clone())),
        (settings(&set(SET, &[])), Some(whole.clone())),
        (settings(&empty(SET)), Some(whole.clone())),
        (settings(&set("other", &[])), None),
        (settings(""), None),
        (format!("<office:document-settings {ROOT}><office:settings/></office:document-settings>"), None),
        (format!("<office:document-settings {ROOT}></office:document-settings>"), None),
        (format!("<office:document-settings {ROOT}/>"), None),
        (format!("<document-settings xmlns=\"{}\"/>", crate::ns::OFFICE), None),
        (flat(""), None),
        (flat("<office:settings/>"), None),
        (format!("<office:document {ROOT}><office:body/></office:document>"), None),
    ] {
        let made = made(&part, scale).unwrap();
        if let Some(wanted) = wanted {
            assert_eq!(made, wanted, "{part}");
        }
        assert_eq!(said(&made), scale, "{made}");
        assert_eq!(super::super::settings_saying(made.as_bytes(), scale, &Limits::default(), &mut Work::default()).unwrap(), None, "said already");
    }
    // In a flat drawing the settings follow the metadata.
    assert!(made(&flat(""), scale).unwrap().contains("<office:meta/><office:settings><config:config-item-set "));
}

#[test]
fn a_drawing_of_one_to_one_says_so_only_in_place_of_a_scale() {
    let part = |paper: &str, drawing: &str| settings(&set(SET, &[("ScaleNumerator", paper), ("Other", "3"), ("ScaleDenominator", drawing)]));
    assert_eq!(made(&part("1", "50"), None), Some(part("1", "1")));
    assert_eq!(made(&part("1", "1"), None), None);
    assert_eq!(made(&settings(""), None), None);
}

/// The prefixes of a set are its own: another producer may bind any.
#[test]
fn the_items_put_into_a_set_have_its_prefix() {
    let part = format!(
        r#"<o:document-settings xmlns:o="{}" xmlns:c="urn:oasis:names:tc:opendocument:xmlns:config:1.0"><o:settings><c:config-item-set c:name="{SET}"></c:config-item-set></o:settings></o:document-settings>"#,
        crate::ns::OFFICE
    );
    let made = made(&part, Scale::of(1.0, 5.0)).unwrap();
    assert!(made.contains(r#"<c:config-item c:name="ScaleDenominator" c:type="int">5</c:config-item></c:config-item-set>"#), "{made}");
    assert_eq!(said(&made), Scale::of(1.0, 5.0));
}

#[test]
fn a_held_item_that_is_no_number_is_not_parsed_again() {
    let items = 1_000;
    let long = format!("{}&amp;", "x".repeat(1024 * 1024));
    let mut all = vec![("ScaleNumerator", long.as_str())];
    all.extend(vec![("ScaleNumerator", "y"); items]);
    let part = settings(&set(SET, &all));
    let mut work = Work::default();
    assert_eq!(scale_in(part.as_bytes(), &Limits::default(), &mut work), None);
    assert!(work.xml_events <= 3 * 1_001 + 64, "{} events for {} items", work.xml_events, items + 1);
}

#[test]
fn the_first_number_of_the_items_is_kept() {
    let part = settings(&set(SET, &[("ScaleNumerator", "x"), ("ScaleNumerator", "2"), ("ScaleNumerator", "3"), ("ScaleDenominator", "10")]));
    assert_eq!(said(&part), Scale::of(2.0, 10.0));
}

#[test]
fn the_first_item_is_kept_when_no_item_is_a_number() {
    let part = settings(&set(SET, &[("ScaleNumerator", "x"), ("ScaleNumerator", "y"), ("ScaleDenominator", "1")]));
    let expected = settings(&set(SET, &[("ScaleNumerator", "1"), ("ScaleNumerator", "y"), ("ScaleDenominator", "1")]));
    assert_eq!(made(&part, None), Some(expected));
}

/// Settings that say 1 to 50, or nothing.
fn cases() -> Vec<Case> {
    let both = |paper, drawing| [("ScaleNumerator", paper), ("ScaleDenominator", drawing)];
    let plain = set(SET, &both("1", "50"));
    let declared = |tag: &str| plain.replace(&format!("<{tag} "), &format!("<{tag} {CONFIG} "));
    let other = concat!(
        r#"<c:config-item-set xmlns:c="urn:oasis:names:tc:opendocument:xmlns:config:1.0" c:name="ooo:configuration-settings">"#,
        r#"<c:config-item c:name="ScaleNumerator">1</c:config-item><c:config-item c:name="ScaleDenominator">50</c:config-item></c:config-item-set>"#
    );
    let first = |drawing| set(SET, &[("ScaleDenominator", drawing), ("ScaleNumerator", "1"), ("ScaleDenominator", "50")]);
    let fifty = Scale::of(1.0, 50.0);
    let case = |what, root, more, inner, scale| Case { what, root, more, inner, scale };
    vec![
        case("declared on the root", CONFIG, "", plain.clone(), fifty),
        case("declared on the settings", "", CONFIG, plain.clone(), fifty),
        case("declared on the set", "", "", declared("config:config-item-set"), fifty),
        case("declared on the items alone", "", "", declared("config:config-item"), None),
        case("another prefix", "", "", other.to_owned(), fifty),
        case("a prefix out of scope", "", "", format!("<x {CONFIG}/>{plain}"), None),
        case("a prefix that is hidden", CONFIG, r#"xmlns:config="urn:other""#, plain.clone(), None),
        case("two sets", CONFIG, "", set(SET, &[]) + &plain, fifty),
        case("an item in each of two sets", CONFIG, "", set(SET, &[("ScaleDenominator", "50")]) + &set(SET, &both("1", "20")), fifty),
        case("a set in another", CONFIG, "", set("views", &[]).replace("></", &format!(">{plain}</")), fifty),
        case("another set", CONFIG, "", set("views", &both("1", "50")), None),
        case("a first item that is no number", CONFIG, "", first("x"), fifty),
        case("a first item below 0", CONFIG, "", first("-1"), None),
        case("a reference", CONFIG, "", set(SET, &both("1", "&#53;0")), fifty),
        case("a comment", CONFIG, "", set(SET, &both(" 1 ", "5<!-- of 100 -->0")), fifty),
        case("no number", CONFIG, "", set(SET, &both("1", "")), None),
        case("nothing", CONFIG, "", String::new(), None),
    ]
}

/// **The scale by which the lengths of a file are changed is the one that its pages are given**, wherever the prefixes are declared and however the items are put. A flat drawing is looked through as
/// text, and the read has its tree: the two find the same. What stands after the first settings of a flat drawing says nothing, such as another drawing in the drawing.
#[test]
fn the_lengths_and_the_pages_are_given_one_scale() {
    let limits = Limits::default();
    for Case { what, root, more, inner, scale } in cases() {
        let part = format!("<office:document-settings {OFFICE} {root}><office:settings {more}>{inner}</office:settings></office:document-settings>");
        assert_eq!(scale_of_settings(part.as_bytes(), &limits), scale, "{what}, as the pages are given it: {part}");
        assert_eq!(said(&part), scale, "{what}: {part}");
        let later = format!("<office:settings {CONFIG}>{}</office:settings>", set(SET, &[("ScaleNumerator", "1"), ("ScaleDenominator", "7")]));
        let flat = format!(
            "<office:document {OFFICE} {root}><office:meta/><office:settings {more}>{inner}</office:settings>{later}<office:body><office:document>{later}</office:document></office:body></office:document>"
        );
        assert_eq!(said(&flat), scale, "{what} in a flat drawing: {flat}");
        // The scale that is put there is found by both.
        let new = Scale::of(1.0, 20.0);
        let made = made(&part, new).unwrap();
        assert_eq!((said(&made), scale_of_settings(made.as_bytes(), &limits)), (new, new), "{what}: {made}");
    }
}

/// The first item of a name that is a number counts, else the first: what the lengths are changed by, and what a save writes into.
#[test]
fn the_first_item_that_is_a_number_counts() {
    let part =
        |[first, second]: [&str; 2]| settings(&set(SET, &[("ScaleNumerator", "1"), ("ScaleDenominator", first), ("ScaleDenominator", second)]));
    let fifty = Scale::of(1.0, 50.0);
    for (what, held, scale, written) in [
        ("a number first", ["20", "30"], Scale::of(1.0, 20.0), ["50", "30"]),
        ("a number second", ["x", "20"], Scale::of(1.0, 20.0), ["x", "50"]),
        ("no number", ["x", "y"], None, ["50", "y"]),
    ] {
        assert_eq!(said(&part(held)), scale, "{what}");
        assert_eq!(made(&part(held), fifty), Some(part(written)), "{what}");
    }
}

/// **A first item that is long and no number is read once**, however many of its name follow: each later one is compared with what was found of the first, and its text is not read again. A long text
/// that begins with plain characters is not read to its end at all.
#[test]
fn a_long_first_item_that_is_no_number_is_read_once() {
    for (start, most) in [("x", 1 << 16), ("&amp;", usize::MAX)] {
        let long = format!("{start}{}", "x".repeat(1 << 20));
        let items: Vec<(&str, &str)> =
            std::iter::once(("ScaleNumerator", long.as_str())).chain(std::iter::repeat_n(("ScaleNumerator", "y"), 1000)).collect();
        let part = settings(&set(SET, &items));
        let (scale, read) = scale_reads::of(|| said(&part));
        assert_eq!(scale, None, "{start}");
        assert!(read <= part.len().min(most), "{start}: {read} bytes of text read for a number, of a part of {}", part.len());
    }
}

/// A text of more than 4,096 bytes is longer than a number: it is none, for the lengths of a file and for its pages alike. The bytes are those of the text, without the markup and references in it.
#[test]
fn a_text_longer_than_a_number_is_none() {
    let limits = Limits::default();
    let fifty = Scale::of(1.0, 50.0);
    let zeros = |count: usize| "0".repeat(count) + "50";
    for (what, text, scale) in [
        ("4,096 bytes", zeros(4094), fifty),
        ("4,097 bytes", zeros(4095), None),
        ("4,097 bytes with blanks", " ".repeat(4095) + "50", None),
        ("4,097 bytes before a comment", zeros(4095) + "<!---->", None),
        ("a long comment", format!("<!--{}-->50", "x".repeat(9000)), fifty),
        ("4,096 bytes with a reference", format!("&#48;{}", zeros(4093)), fifty),
        ("4,097 bytes with a reference", format!("&#48;{}", zeros(4094)), None),
        ("line ends of two bytes", "\r\n".repeat(3000) + "50", fifty),
    ] {
        let part = settings(&set(SET, &[("ScaleNumerator", "1"), ("ScaleDenominator", &text)]));
        assert_eq!((said(&part), scale_of_settings(part.as_bytes(), &limits)), (scale, scale), "{what}");
    }
}
