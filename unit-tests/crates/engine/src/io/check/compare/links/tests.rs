//! What the check asks a file for of the links of a text.

use std::sync::Arc;

use diacraft_doc::{Document, Text, TextPart};

use super::Class;

/// A link on `words` to `address`.
fn link(address: &str, words: &str) -> String {
    format!(r#"<text:a xlink:type="simple" xlink:href="{address}">{words}</text:a>"#)
}

/// The flat drawing of one rectangle with the paragraphs `text`.
fn drawing(text: &str) -> Document {
    let flat = format!(
        concat!(
            r#"<?xml version="1.0" encoding="UTF-8"?>"#,
            r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
            r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" "#,
            r#"xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
            r#"xmlns:xlink="http://www.w3.org/1999/xlink" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.graphics">"#,
            r#"<office:automatic-styles><style:page-layout style:name="PM0"><style:page-layout-properties fo:page-width="21cm" fo:page-height="29.7cm"/>"#,
            r#"</style:page-layout></office:automatic-styles><office:master-styles><style:master-page style:name="Default" style:page-layout-name="PM0"/>"#,
            r#"</office:master-styles><office:body><office:drawing><draw:page draw:name="page1" draw:master-page-name="Default">"#,
            r#"<draw:rect draw:name="A" svg:width="4cm" svg:height="2cm" svg:x="1cm" svg:y="2cm">{text}</draw:rect></draw:page>"#,
            r#"</office:drawing></office:body></office:document>"#
        ),
        text = text
    );
    diacraft_odg::read(flat.as_bytes(), &diacraft_odg::Limits::default()).expect("the drawing is read").0
}

/// `doc` with the text of its shape changed.
fn with_text(doc: &Document, change: impl FnOnce(&mut Text)) -> Document {
    let mut doc = doc.clone();
    let shape = doc.pages.get_mut(0).and_then(|page| Arc::make_mut(page).shapes.get_mut(0)).unwrap();
    change(Arc::make_mut(Arc::make_mut(shape).text.as_mut().unwrap()));
    doc
}

/// `doc` with the held style of its link run given the attributes `attrs`.
fn with_link_held(doc: &Document, attrs: &[(&str, &str)]) -> Document {
    with_text(doc, |text| {
        let held = !attrs.is_empty();
        for paragraph in &mut text.ext.make_mut().odf.paragraphs {
            for run in &mut paragraph.runs {
                if run.element.is_some() {
                    run.style.held = if held {
                        vec![diacraft_doc::HeldStyleValue {
                            group: diacraft_doc::TextGroup::Style,
                            stamp: None,
                            attrs: diacraft_doc::RawAttrs::from_pairs(attrs.iter().copied()),
                            kept: diacraft_doc::Passthrough::new(),
                        }]
                    } else {
                        Vec::new()
                    };
                }
            }
        }
    })
}

/// `doc` with the characters `now` typed in its shape: the links stand where that edit leaves them.
fn typed(doc: &Document, now: &str) -> Document {
    with_text(doc, |text| {
        let before = text.clone();
        text.parts = vec![TextPart::Chars(Arc::from(now))];
        let links = diacraft_odg::links_after(&before, text, &mut 0);
        text.ext.make_mut().odf.links = links;
    })
}

/// How many links the check counts as lost when the drawing `before` is in the file as `after`: an `.odg`, or a file that holds the drawing's own text.
fn lost(before: &Document, after: &Document, odg: bool) -> u64 {
    let budget = super::super::budget(before, after);
    let mut walk = super::super::Compare::new(before, after, false, budget);
    if odg {
        walk = walk.for_odg_model();
    }
    assert_eq!(walk.run(), Ok(()));
    walk.tally.count(Class::Hyperlinks)
}

/// An `.odg` has each link where an edit left it: in the paragraph, on the characters and with the address that the drawing says. One whose words were taken out is not asked for.
#[test]
fn an_odg_is_asked_for_each_link_where_the_drawing_has_it() {
    let page = || link("p", "this page");
    let read = drawing(&format!("<text:p>See {} first</text:p>", page()));
    let moved = typed(&read, "Now see this page first");
    for (file, count) in [
        (format!("<text:p>Now see {} first</text:p>", page()), 0),
        (format!("<text:p>Now see this {} first</text:p>", link("p", "page")), 1),
        (format!("<text:p>Now see {} first</text:p>", link("q", "this page")), 1),
        ("<text:p>Now see this page first</text:p>".to_owned(), 1),
    ] {
        assert_eq!(lost(&moved, &drawing(&file), true), count, "{file}");
    }
    assert_eq!(lost(&typed(&read, "See first"), &drawing("<text:p>See first</text:p>"), true), 0, "its words were taken out");
    let divided = typed(&read, "See this\npage first");
    let (this, rest) = (link("p", "this"), link("p", "page"));
    for (file, count) in [
        (format!("<text:p>See {this}</text:p><text:p>{rest} first</text:p>"), 0),
        (format!("<text:p>See {this}</text:p><text:p>page first</text:p>"), 1),
        ("<text:p>See this</text:p><text:p>page first</text:p>".to_owned(), 2),
    ] {
        assert_eq!(lost(&divided, &drawing(&file), true), count, "{file}");
    }
}

/// A held value of a link's style is part of what is asked of the file, as the look of any run is.
#[test]
fn a_held_value_of_a_links_style_that_is_lost_is_told() {
    let read = drawing(&format!("<text:p>See {} first</text:p>", link("p", "this page")));
    let bold = with_link_held(&read, &[("fo:font-weight", "bold")]);
    let italic = with_link_held(&read, &[("fo:font-style", "italic")]);
    assert_eq!(lost(&bold, &read, true), 1, "a held value of a link's style is lost");
    assert_eq!(lost(&bold, &italic, true), 1, "a link's held style differs");
    assert_eq!(lost(&bold, &bold, true), 0, "the same held style");
}

/// The name of a link's element is no part of what it is asked for by: the later parts of a divided link have none.
#[test]
fn a_link_without_its_name_is_the_same_link() {
    let named = link("p", "this page").replace("<text:a ", r#"<text:a xml:id="i1" "#);
    let (with, without) = (drawing(&format!("<text:p>See {named}</text:p>")), drawing(&format!("<text:p>See {}</text:p>", link("p", "this page"))));
    assert_eq!((lost(&with, &without, true), lost(&without, &with, true)), (0, 0));
}

/// A file that holds the drawing's own text is asked for the list of the places of its links, as it is.
#[test]
fn a_file_of_the_drawings_own_text_is_asked_for_the_places_of_its_links() {
    let read = drawing(&format!("<text:p>See {} first</text:p>", link("p", "this page")));
    assert_eq!(lost(&read, &read, false), 0);
    let divided = typed(&read, "See this\npage first");
    assert_eq!(lost(&divided, &divided, false), 0);
    let without_the_list = with_text(&divided, |text| text.ext.make_mut().odf.links = None);
    assert_eq!(lost(&divided, &without_the_list, false), 2);
    let with_places =
        |change: fn(&mut diacraft_doc::OdfLinks)| with_text(&divided, |text| change(Arc::make_mut(text.ext.make_mut().odf.links.as_mut().unwrap())));
    assert_eq!(lost(&divided, &with_places(|links| links.places.truncate(1)), false), 1);
    assert_eq!(lost(&divided, &with_places(|links| links.places[1].to = 3), false), 1);
    assert_eq!(lost(&divided, &with_places(|links| links.lost = 1), false), 1, "another list");
}
