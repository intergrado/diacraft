//! The size, the weight and the slant of the words of another script: OpenDocument says them apart for Asian and for right-to-left words, and a style that says one of them for
//! Latin words alone leaves the others to the defaults of the program that draws the file.
//!
//! Every drawing is built in code. The words are invented.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, Owner, Resolver, Row, RowKey, Section, ShapeRef, Sheet, SheetRef, Text, TextPart, Value};
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::support::drawing::Drawing;
use crate::write::model::shapes_as_read::visit_styles::{assert_same, part, source_of, through_codec};
use crate::write::model::text_model::model_text::without_extension;
use crate::write::plan::write_core::{Open, open, real, shape_mut};
use crate::write::text::write_runs::{chars, id_of, set_parts, shape, the_shape};

/// The three sizes of a style that an other program wrote with a value of its own for each.
const APART: &str = r#"fo:font-size="10pt" style:font-size-asian="12pt" style:font-size-complex="14pt""#;

/// Six letters of Hebrew and twenty.
const HEBREW: &str = "אבגדהו";
const MUCH_HEBREW: &str = "אבגדהוזחטיכלמנסעפצקר";
/// Six letters of Latin and twenty.
const LATIN: &str = "abcdef";
const MUCH_LATIN: &str = "abcdefghijklmnopqrst";

/// The places a style of the attributes `attrs` is read from: a run's, a paragraph's, a shape's and a style sheet's.
fn places(attrs: &str) -> [(&'static str, Drawing); 4] {
    let style = |family: &str, name: &str| {
        format!(r#"<style:style style:name="{name}" style:family="{family}"><style:text-properties {attrs}/></style:style>"#)
    };
    let shape = |style: &str, words: &str| {
        format!(r#"<draw:rect draw:style-name="{style}" svg:x="1cm" svg:y="1cm" svg:width="5cm" svg:height="2cm">{words}</draw:rect>"#)
    };
    let child = r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="Words"/>"#;
    [
        (
            "a run",
            Drawing::a4().auto(&style("text", "T1")).page(&shape("", r#"<text:p>a <text:span text:style-name="T1">words</text:span></text:p>"#)),
        ),
        ("a paragraph", Drawing::a4().auto(&style("paragraph", "P1")).page(&shape("", r#"<text:p text:style-name="P1">words</text:p>"#))),
        ("a shape", Drawing::a4().auto(&style("graphic", "gr1")).page(&shape("gr1", "<text:p>words</text:p>"))),
        ("a style sheet", Drawing::a4().common(&style("graphic", "Words")).auto(child).page(&shape("gr1", "<text:p>words</text:p>"))),
    ]
}

/// The first sheet of `doc` whose own row of characters holds the cell `cell`, a style sheet's or the shape's, and the number of the row.
fn edit(doc: &mut Document, cells: &[(&str, f64)]) {
    fn set(sheet: &mut Arc<Sheet>, cells: &[(&str, f64)]) -> bool {
        let row = sheet.sections.iter().filter(|s| s.name.as_str() == "Character").flat_map(|s| s.rows.iter()).find(|r| r.cells.contains_key("Size"));
        let Some(ix) = row.and_then(|row| row.ix) else { return false };
        for (name, value) in cells {
            let cell = Cell::constant(Value::from_number(*value).unwrap());
            Arc::make_mut(sheet).set_cell(&CellAddr::in_row("Character", None, RowKey::Ix(ix), name), cell).unwrap();
        }
        true
    }
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    if set(&mut Arc::make_mut(page.shapes.get_mut(0).unwrap()).sheet, cells) {
        return;
    }
    let at = doc.styles.iter().position(|style| style.name_u.as_deref() == Some("Words")).expect("a style sheet of the words");
    assert!(set(&mut Arc::make_mut(doc.styles.get_mut(at).unwrap()).sheet, cells), "the words have a size");
}

/// The two parts of a package that hold styles.
fn styles(bytes: &[u8]) -> String {
    part(bytes, "styles.xml") + &part(bytes, "content.xml")
}

/// The text properties of every style of a package, as written.
fn text_properties(bytes: &[u8]) -> Vec<String> {
    let found = styles(bytes);
    found.split("<style:text-properties").skip(1).map(|rest| rest.split_once("/>").expect("the end of the element").0.to_owned()).collect()
}

/// The attributes of `attrs`, in the order of their names.
fn each_attribute(attrs: &str) -> Vec<&str> {
    let mut each: Vec<&str> = attrs.trim().split_inclusive("\" ").map(str::trim_end).collect();
    each.sort_unstable();
    each
}

/// **A size, a weight and a slant are said for the words of every script**: a style written from the cells says each beside the attribute of Latin words, and right-to-left words have the two bits of
/// their own. The file read back is the same drawing, and a second save says the same.
#[test]
fn a_style_written_from_the_cells_says_every_script() {
    for (what, drawing) in places(r#"fo:font-size="10pt""#) {
        for (bits, right_to_left) in [(3.0, ("normal", "normal")), (51.0, ("bold", "italic")), (17.0, ("bold", "normal"))] {
            let slant = if bits == 17.0 { "normal" } else { "italic" };
            let (doc, _) = read(&source_of(&drawing), &Limits::default()).unwrap();
            let mut doc = through_codec(&doc);
            edit(&mut doc, &[("Size", 0.5), ("Style", bits)]);
            let written = write_with(&doc, None, &WriteOptions::default()).unwrap().bytes;
            let said = styles(&written);
            for attribute in [
                r#"fo:font-size="36pt""#.to_owned(),
                r#"style:font-size-asian="36pt""#.to_owned(),
                r#"style:font-size-complex="36pt""#.to_owned(),
                r#"fo:font-weight="bold""#.to_owned(),
                r#"style:font-weight-asian="bold""#.to_owned(),
                format!(r#"style:font-weight-complex="{}""#, right_to_left.0),
                format!(r#"fo:font-style="{slant}""#),
                format!(r#"style:font-style-asian="{slant}""#),
                format!(r#"style:font-style-complex="{}""#, right_to_left.1),
            ] {
                assert!(said.contains(&attribute), "{what}, bits {bits}: {attribute} is not said: {said}");
            }
            let (again, report) = read(&written, &Limits::default()).unwrap();
            assert!(!format!("{report:?}").contains("font-"), "{what}: {report:?}");
            let second = write_with(&again, None, &WriteOptions { content_unchanged: true, ..WriteOptions::default() }).unwrap();
            assert_eq!(text_properties(&second.bytes), text_properties(&written), "{what}: a second save");
        }
    }
}

/// **What another program said of each script stays while the text does**: a size for each, a weight of Asian words alone, and a size of Latin words alone, which is not said of the others.
#[test]
fn what_a_file_says_of_each_script_stays() {
    for attrs in [
        APART,
        r#"fo:font-size="10pt""#,
        r#"fo:font-size="10pt" style:font-size-complex="14pt""#,
        r#"style:font-size-asian="12pt""#,
        r#"fo:font-size="10pt" style:font-weight-asian="bold""#,
        r#"fo:font-weight="bold" style:font-weight-asian="normal" style:font-weight-complex="bold""#,
        r#"fo:font-style="italic" style:font-style-asian="oblique""#,
        r#"fo:font-size="150%" style:font-size-asian="120%" style:font-size-complex="150%""#,
    ] {
        for (what, drawing) in places(attrs) {
            let written = assert_same(&format!("{what} of {attrs}"), &drawing);
            let said = text_properties(&written).concat();
            assert!(
                attrs.split_inclusive("\" ").all(|attribute| said.contains(attribute.trim_end())),
                "{what}: {attrs} is not said as it was: {said}"
            );
            assert_eq!(said.matches("font-").count(), attrs.matches("font-").count(), "{what}: {attrs} and nothing else: {said}");
        }
    }
}

/// **It stays where the default style says the same of Latin words**: the row of such a run holds no cell, and its style is all that says the size, the weight or the slant of the other scripts.
#[test]
fn what_a_file_says_of_another_script_stays_over_an_equal_default() {
    for attrs in [
        r#"fo:font-size="12pt" style:font-size-asian="14pt" style:font-size-complex="15pt""#,
        r#"fo:font-size="12pt" style:font-size-asian="12pt" style:font-size-complex="12pt""#,
        r#"fo:font-weight="normal" style:font-weight-asian="bold""#,
        r#"fo:font-style="italic" style:font-style-asian="normal""#,
    ] {
        let (latin, _) = attrs.split_once(" style:").expect("the attribute of Latin words comes first");
        let default = format!(r#"<style:default-style style:family="graphic"><style:text-properties {latin}/></style:default-style>"#);
        for (what, drawing) in places(attrs) {
            let written = assert_same(&format!("{what} of {attrs}"), &drawing.common(&default));
            let said = text_properties(&written);
            assert!(said.iter().any(|one| each_attribute(one) == each_attribute(attrs)), "{what}: {attrs} is not said as it was: {said:?}");
        }
    }
}

/// An edit of the size is an edit of the size of every script, and one of the weight leaves the sizes as the file had them. (A run whose row changed is written anew from its cells where a whole
/// drawing is: its style is edited where it stands in a save into the file.)
#[test]
fn an_edit_of_the_size_is_one_of_every_script() {
    for (what, drawing) in places(APART) {
        let (doc, _) = read(&source_of(&drawing), &Limits::default()).unwrap();
        let mut sized = through_codec(&doc);
        edit(&mut sized, &[("Size", 0.5)]);
        let said = text_properties(&write_with(&sized, None, &WriteOptions::default()).unwrap().bytes).concat();
        // (The style of a paragraph and the one of a shape with words stay as they were, under a style of the words that says the new size.)
        let stays = matches!(what, "a paragraph" | "a shape");
        assert_eq!(said.contains("12pt") || said.contains("14pt"), stays, "{what}: {said}");
        assert!(said.contains(r#"style:font-size-asian="36pt""#) && said.contains(r#"style:font-size-complex="36pt""#), "{what}: {said}");
        let written = if what == "a run" {
            let mut o = open(&drawing);
            edit(&mut o.doc, &[("Style", 1.0)]);
            real(&o.doc, &o.bytes, &o.index).unwrap().bytes
        } else {
            let mut bold = through_codec(&doc);
            edit(&mut bold, &[("Style", 1.0)]);
            write_with(&bold, None, &WriteOptions::default()).unwrap().bytes
        };
        let said = text_properties(&written).concat();
        assert!(said.contains(r#"style:font-size-asian="12pt""#) && said.contains(r#"style:font-size-complex="14pt""#), "{what}: {said}");
        assert!(said.contains(r#"style:font-weight-asian="bold""#), "{what}: {said}");
    }
}

/// A shape whose file has one `text:file-name` field for each of `fields`, in a paragraph of the automatic style `P` with the text properties `under`. The model's text is then `letters` in the
/// language `tag`, followed by the fields, which show the texts of `fields` as a refresh leaves them.
fn labelled(under: &str, letters: &str, tag: &str, fields: &[&str]) -> Open {
    let style = format!(r#"<style:style style:name="P" style:family="paragraph"><style:text-properties {under}/></style:style>"#);
    let in_file: String = fields.iter().map(|_| "x<text:file-name>f.odg</text:file-name>").collect();
    let inner = format!(r#"<text:p text:style-name="P">{in_file}</text:p>"#);
    let mut o = open(&Drawing::a4().auto(&style).page(&shape("x", "1cm", &inner)));
    let rows: Vec<u32> = the_shape(&o.doc)
        .text
        .iter()
        .flat_map(|t| t.parts.iter())
        .filter_map(|p| if let TextPart::Fld { ix, .. } = p { Some(*ix) } else { None })
        .collect();
    assert_eq!(rows.len(), fields.len(), "a field for each");
    set_language(&mut o, tag);
    let mut parts = vec![TextPart::Cp(1), chars(letters)];
    parts.extend(rows.iter().zip(fields).map(|(ix, shown)| TextPart::Fld { ix: *ix, text: Arc::from(*shown) }));
    set_parts(&mut o, parts);
    o
}

/// Gives the shape two `Character` rows, the second of them in the language `tag`.
fn set_language(o: &mut Open, tag: &str) {
    let id = id_of(&o.doc);
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
    sheet.sections.retain(|s| s.name.as_str() != "Character");
    let mut section = Section::new("Character", None);
    section.rows.push(Arc::new(Row { ix: Some(0), ..Row::default() }));
    let cells = [(CellName::new("LangID"), Cell::constant(Value::from_text(tag)))].into_iter().collect();
    section.rows.push(Arc::new(Row { ix: Some(1), cells, ..Row::default() }));
    sheet.sections.push(Arc::new(section));
}

/// Each stretch of characters of the text that is no field's, with the language its row gives it.
fn languages(doc: &Document) -> Vec<(String, String)> {
    let res = Resolver::new(doc);
    let page = doc.pages.get(0).unwrap();
    let place = page.shapes.iter().position(|s| s.id == id_of(doc)).unwrap();
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(page.id), u32::try_from(place).unwrap()));
    let language = |ix: u32| {
        let cell = res.resolve_or_root(&at, &CellAddr::in_row("Character", None, RowKey::Ix(ix), "LangID")).and_then(|r| r.value.cell);
        cell.and_then(|c| c.value.clone()).map_or_else(String::new, |v| v.text().to_owned())
    };
    let (mut row, mut out) = (0, Vec::new());
    for part in the_shape(doc).text.iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Cp(ix) => row = *ix,
            TextPart::Chars(c) => out.push((c.to_string(), language(row))),
            _ => {}
        }
    }
    out
}

/// The content of `bytes` and what a program that reads only its standard markup gets.
fn read_markup(bytes: &[u8]) -> (String, Document) {
    let (doc, _) = read(&without_extension(bytes), &Limits::default()).unwrap_or_else(|e| panic!("{e}"));
    (part(bytes, "content.xml"), doc)
}

/// The drawing written anew, and saved into its file.
fn both_saves(o: &Open) -> [(&'static str, Vec<u8>); 2] {
    let anew = write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}")).bytes;
    let into = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}")).bytes;
    [("written anew", anew), ("saved into the file", into)]
}

/// **The letters of a field are no vote** for the script type a run's language is said in: the reader takes it from the letters the run holds itself. A long file name, two of them, or one of
/// another script do not move the language into another triplet.
#[test]
fn the_letters_of_a_field_do_not_move_the_language_of_the_words_round_it() {
    let cases: [(&str, &str, &[&str], &str, &str); 3] = [
        (HEBREW, "he-IL", &[MUCH_LATIN], r#"style:language-complex="he""#, r#"fo:language="he""#),
        (LATIN, "de-DE", &[MUCH_HEBREW], r#"fo:language="de""#, r#"style:language-complex="de""#),
        (HEBREW, "he-IL", &["abcdefghij", "klmnopqrst"], r#"style:language-complex="he""#, r#"fo:language="he""#),
    ];
    for (letters, tag, fields, said, not_said) in cases {
        let o = labelled("", letters, tag, fields);
        for (what, bytes) in both_saves(&o) {
            let (content, back) = read_markup(&bytes);
            assert!(content.contains(said) && !content.contains(not_said), "{what}, {tag}: {content}");
            assert_eq!(languages(&back), [(letters.to_owned(), tag.to_owned())], "{what}: {content}");
        }
    }
}

/// The attributes a paragraph's style states of a run's language are completed for the words alone: the letters of a field do not choose the triplet.
#[test]
fn a_run_under_a_stated_language_is_said_in_the_triplet_of_its_own_letters() {
    let cases = [
        (r#"fo:language="en" fo:country="US""#, HEBREW, "he-IL", MUCH_LATIN, r#"fo:language="he""#),
        (r#"style:language-complex="ar" style:country-complex="SA""#, LATIN, "de-DE", MUCH_HEBREW, r#"style:language-complex="de""#),
    ];
    for (under, letters, tag, field, not_said) in cases {
        let o = labelled(under, letters, tag, &[field]);
        let bytes = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}")).bytes;
        let (content, back) = read_markup(&bytes);
        assert!(!content.contains(not_said), "{tag}: {content}");
        assert_eq!(languages(&back), [(letters.to_owned(), tag.to_owned())], "{content}");
    }
}

/// **A field written as plain text votes**: the reader sees its letters. A shown text of two spaces together, which no field element holds, makes the words and it one run of mostly Latin letters.
#[test]
fn the_letters_of_a_field_written_as_text_are_a_vote() {
    let shown = "abcdefghij  klmnopqrst";
    let o = labelled(r#"fo:language="en" fo:country="US""#, HEBREW, "he-IL", &[shown]);
    for (what, bytes) in both_saves(&o) {
        let (content, back) = read_markup(&bytes);
        assert!(content.contains(r#"fo:language="he""#), "{what}: {content}");
        assert!(languages(&back).iter().all(|(_, tag)| tag == "he-IL"), "{what}: {:?} {content}", languages(&back));
    }
}

/// A field whose formula is none that an element of the file stands for is written as its shown text, and votes too.
#[test]
fn the_letters_of_a_field_no_element_stands_for_are_a_vote() {
    let mut o = open(&Drawing::a4().page(&shape("x", "1cm", "<text:p>x</text:p>")));
    set_language(&mut o, "he-IL");
    let id = id_of(&o.doc);
    let mut fields = Section::new("Field", None);
    let value = Cell::with_formula("1+1", Value::from_number(2.0));
    let cells = [(CellName::new("Value"), value)].into_iter().collect();
    fields.rows.push(Arc::new(Row { ix: Some(0), cells, ..Row::default() }));
    Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet).sections.push(Arc::new(fields));
    let parts = vec![TextPart::Cp(1), chars(HEBREW), TextPart::Fld { ix: 0, text: Arc::from(MUCH_LATIN) }];
    shape_mut(&mut o.doc, 0, id).text = Some(Arc::new(Text { parts, ..Default::default() }));
    let bytes = write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}")).bytes;
    let (content, back) = read_markup(&bytes);
    assert!(content.contains(r#"fo:language="he""#), "{content}");
    assert!(languages(&back).iter().all(|(_, tag)| tag == "he-IL"), "{:?} {content}", languages(&back));
}
