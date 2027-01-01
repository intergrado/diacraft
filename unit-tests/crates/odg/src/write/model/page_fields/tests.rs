//! Which fields are given the number of their page or of the pages, and what stays round them.
//!
//! The reader leaves the placeholder of a field on a master page as it is, and works out that of a field on a page. So the same markup on both gives what an earlier DiaCraft read of a page and what a read gives
//! today, each with the stamps of its characters: [`earlier`] puts the shapes of the master page on the page.

use diacraft_doc::{Master, OdfLinkPlace, OdfLinks};

use super::*;
use crate::Limits;

/// The field of a page's number and the one of the count of the pages, with the words that LibreOffice writes.
const NUMBER: &str = "<text:page-number>&lt;number&gt;</text:page-number>";
const COUNT: &str = "<text:page-count>&lt;count&gt;</text:page-count>";

/// How many pages the drawing has.
const PAGES: usize = 12;

/// The drawing of [`PAGES`] pages whose master page and whose last page hold a text box with the paragraphs `words`.
fn read(words: &str) -> Document {
    let shape = format!(
        r#"<draw:g><draw:frame svg:x="2cm" svg:y="2cm" svg:width="9cm" svg:height="3cm"><draw:text-box>{words}</draw:text-box></draw:frame></draw:g>"#
    );
    let empty = r#"<draw:page draw:master-page-name="M"/>"#.repeat(PAGES - 1);
    let file = format!(
        concat!(
            r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
            r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
            r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" "#,
            r#"xmlns:xlink="http://www.w3.org/1999/xlink" office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3">"#,
            r#"<office:automatic-styles><style:style style:name="T1" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"#,
            r#"</office:automatic-styles><office:master-styles><style:master-page style:name="M">{shape}</style:master-page></office:master-styles>"#,
            r#"<office:body><office:drawing>{empty}<draw:page draw:master-page-name="M">{shape}</draw:page></office:drawing></office:body></office:document>"#
        ),
        shape = shape,
        empty = empty
    );
    crate::read(file.as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("not read: {e}")).0
}

/// The place of the last page that is no background page.
fn last_page(doc: &Document) -> usize {
    doc.pages.iter().rposition(|page| !page.background).unwrap()
}

/// `today` as an earlier DiaCraft read it: the last page holds the placeholders too.
fn earlier(today: &Document) -> Document {
    let mut doc = today.clone();
    let shapes = doc.pages.iter().find(|page| page.background).unwrap().shapes.clone();
    let at = last_page(&doc);
    Arc::make_mut(doc.pages.get_mut(at).unwrap()).shapes = shapes;
    doc
}

/// The text box in the group of the last page.
fn text_box(doc: &Document) -> &Shape {
    doc.pages.get(last_page(doc)).unwrap().shapes.get(0).unwrap().children.get(0).unwrap()
}

/// The same, to change.
fn text_box_mut(doc: &mut Document) -> &mut Shape {
    let at = last_page(doc);
    shape_mut(&mut Arc::make_mut(doc.pages.get_mut(at).unwrap()).shapes, &[0, 0]).unwrap()
}

/// The characters of the text box's text.
fn words(doc: &Document) -> String {
    let parts = &text_box(doc).text.as_ref().unwrap().parts;
    parts.iter().map(|part| if let TextPart::Chars(shown) | TextPart::Fld { text: shown, .. } = part { &**shown } else { "" }).collect()
}

/// A field shows what a read of the file gives today, and so does all that is held of its text: the spans, the links and the elements with their attributes, before the field, round it and after it.
#[test]
fn a_page_field_of_an_earlier_read_is_as_a_read_has_it_today() {
    let bold = |inner: &str| format!(r#"<text:span text:style-name="T1">{inner}</text:span>"#);
    let link = |inner: &str| format!(r#"<text:a xlink:type="simple" xlink:href="https://example.com/">{inner}</text:a>"#);
    for (paragraphs, shown) in [
        (format!("<text:p>{NUMBER}</text:p>"), "12"),
        (format!("<text:p>{COUNT}{NUMBER}</text:p>"), "1212"),
        (format!("<text:p>Sheet {} of {COUNT}, {}</text:p>", bold(NUMBER), bold("bold")), "Sheet 12 of 12, bold"),
        (format!("<text:p>{} in {}</text:p>", link(NUMBER), link("a book")), "12 in a book"),
        (format!("<text:p>One</text:p><text:p>{} two</text:p><text:p>three {NUMBER}</text:p>", bold(&link(NUMBER))), "One\n12 two\nthree 12"),
        (
            format!(
                r#"<text:p><text:bookmark text:name="b"/><text:page-number text:page-adjust="0">&lt;number&gt;</text:page-number><text:bookmark text:name="c"/>, {COUNT}</text:p>"#
            ),
            "12, 12",
        ),
        (
            format!(r#"<text:p>{NUMBER}<text:tab/>{}<text:date text:fixed="true">Monday</text:date> {}</text:p>"#, bold(""), bold(COUNT)),
            "12\tMonday 12",
        ),
    ] {
        let today = read(&paragraphs);
        let old = earlier(&today);
        assert!(words(&old).contains('<'), "the premise: {paragraphs}");
        let is = with_page_fields_worked_out(&old).unwrap_or_else(|| panic!("nothing worked out: {paragraphs}"));
        assert_eq!(words(&is), shown, "{paragraphs}");
        let (is, today, old) = (text_box(&is), text_box(&today), text_box(&old));
        assert_eq!(is.text, today.text, "{paragraphs}");
        let fields = |shape: &Shape| shape.sheet.sections.iter().find(|section| section.name.as_str() == "Field").cloned();
        assert_eq!(fields(is), fields(today), "{paragraphs}");
        assert_eq!((&is.sheet.cells, is.sheet.sections.len()), (&old.sheet.cells, old.sheet.sections.len()), "{paragraphs}");
    }
}

/// The background page keeps its placeholder, and so does the drawing where no page has one.
#[test]
fn a_field_of_a_background_page_and_other_words_stay() {
    let fixed = r#"<text:p><text:page-number style:num-format="i">xii</text:page-number> &lt;number&gt; <text:file-name>&lt;file&gt;</text:file-name></text:p>"#;
    assert!(with_page_fields_worked_out(&read(&format!("<text:p>{NUMBER}</text:p>"))).is_none(), "a read of today");
    assert!(with_page_fields_worked_out(&earlier(&read(fixed))).is_none(), "other words");
    let old = earlier(&read(&format!("<text:p>{NUMBER}</text:p>")));
    let is = with_page_fields_worked_out(&old).unwrap();
    let background = |doc: &Document| doc.pages.iter().find(|page| page.background).cloned();
    assert_eq!(background(&is), background(&old));
    assert!(with_page_fields_worked_out(&is).is_none(), "worked out once");
}

/// The row of the field says what the field is. A row with no formula leaves the words, and a value that is not the placeholder is left.
#[test]
fn the_row_of_the_field_says_which_words_it_shows() {
    let old = earlier(&read(&format!("<text:p>{NUMBER}</text:p>")));
    let with = |change: &dyn Fn(&mut diacraft_doc::Row)| {
        let mut doc = old.clone();
        let sections = &mut Arc::make_mut(&mut text_box_mut(&mut doc).sheet).sections;
        let at = sections.iter().position(|section| section.name.as_str() == "Field").unwrap();
        change(Arc::make_mut(Arc::make_mut(sections.get_mut(at).unwrap()).rows.get_mut(0).unwrap()));
        with_page_fields_worked_out(&doc)
    };
    let value = |doc: &Document| {
        let field = text_box(doc).sheet.sections.iter().find(|section| section.name.as_str() == "Field").unwrap().rows.first().unwrap().clone();
        field.cells.get("Value").unwrap().value.as_ref().unwrap().text().to_owned()
    };
    assert_eq!(value(&with(&|_| {}).unwrap()), "12");
    let other = with(&|row| row.cells.get_mut("Value").unwrap().value = Some(Value::from_text("7"))).unwrap();
    assert_eq!((words(&other).as_str(), value(&other).as_str()), ("12", "7"));
    assert!(with(&|row| row.cells.get_mut("Value").unwrap().formula = diacraft_doc::FormulaSlot::Absent).is_none());
    assert!(with(&|row| row.ix = Some(9)).is_none());
}

/// A shape with no text of its own shows its master's: it gets a value of its own for the row, beside the formula it inherits, and no text. A value that it has already is what it shows, and stays.
#[test]
fn a_shape_that_shows_the_text_of_its_master_gets_the_value_of_the_row() {
    let mut doc = earlier(&read(&format!("<text:p>{NUMBER} of {COUNT}</text:p>")));
    let of_the_master = text_box(&doc).clone();
    let bare = Shape { id: of_the_master.id, master: Some(5), ..Shape::default() };
    doc.masters = [Arc::new(Master { id: 5, shapes: [Arc::new(of_the_master)].into_iter().collect(), ..Master::default() })].into_iter().collect();
    *text_box_mut(&mut doc) = bare;
    let is = with_page_fields_worked_out(&doc).unwrap();
    assert_eq!(is.masters, doc.masters);
    assert!(text_box(&is).text.is_none());
    let row = |doc: &Document, ix: u32| {
        text_box(doc).sheet.sections[0].rows.iter().find(|row| row.ix == Some(ix)).unwrap().cells.get("Value").unwrap().clone()
    };
    for ix in [0, 1] {
        assert_eq!((row(&is, ix).value.unwrap().text(), row(&is, ix).formula), ("12", diacraft_doc::FormulaSlot::Inherit), "{ix}");
    }
    assert!(with_page_fields_worked_out(&is).is_none(), "worked out once");
}

/// A list of the places of the links is moved with the characters it was made for, and one made for others is left.
#[test]
fn the_places_of_the_links_move_with_the_characters() {
    let mut old =
        earlier(&read(&format!(r#"<text:p>{NUMBER} <text:a xlink:type="simple" xlink:href="https://example.com/">book</text:a></text:p>"#)));
    let list =
        |characters, from, to| Some(Arc::new(OdfLinks { characters, lost: 0, places: vec![OdfLinkPlace { paragraph: 0, run: 1, at: 0, from, to }] }));
    let links = |doc: &Document| text_box(doc).text.as_ref().unwrap().ext.get().unwrap().odf.links.clone();
    for (is_of_the_text, stands) in [(true, (3, 7)), (false, (9, 13))] {
        let text = Arc::make_mut(text_box_mut(&mut old).text.as_mut().unwrap());
        let stamp = if is_of_the_text { stamp_characters(text) } else { stamp_characters(&Text::default()) };
        text.ext.make_mut().odf.links = list(stamp, 9, 13);
        let is = with_page_fields_worked_out(&old).unwrap();
        let stamp = if is_of_the_text { stamp_characters(text_box(&is).text.as_ref().unwrap()) } else { stamp };
        assert_eq!(links(&is), list(stamp, stands.0, stands.1), "{is_of_the_text}");
    }
}

/// A text with no held markup, and one whose markup is of other characters, have their fields worked out too: what is held stays as it is.
#[test]
fn a_text_with_no_markup_of_its_own_has_its_fields_worked_out() {
    let mut old = earlier(&read(&format!("<text:p>{NUMBER}</text:p>")));
    let change = |doc: &mut Document, odf: OdfText| Arc::make_mut(text_box_mut(doc).text.as_mut().unwrap()).ext.make_mut().odf = odf;
    let mut of_others = text_box(&old).text.as_ref().unwrap().ext.get().unwrap().odf.clone();
    of_others.paragraphs[0].characters = Some(stamp_characters(&Text::default()));
    for odf in [OdfText::default(), of_others] {
        change(&mut old, odf.clone());
        let is = with_page_fields_worked_out(&old).unwrap();
        assert_eq!(words(&is), "12");
        assert_eq!(text_box(&is).text.as_ref().unwrap().ext.get().map(|kept| kept.odf.clone()).unwrap_or_default(), odf);
    }
}

/// The places before a field, at its ends, in it and past the last character, for a field that got shorter and one that got longer.
#[test]
fn a_place_moves_by_the_fields_before_it() {
    let fields = [MovedField { was: (2, 10), is: (2, 4) }, MovedField { was: (12, 15), is: (6, 16) }];
    for (place, stands) in [(0, 0), (2, 2), (3, 3), (9, 4), (10, 4), (12, 6), (13, 7), (15, 16), (20, 21), (u32::MAX, u32::MAX)] {
        assert_eq!(moved(place, &fields), stands, "{place}");
    }
    assert_eq!(moved(u32::MAX, &[]), u32::MAX);
}
