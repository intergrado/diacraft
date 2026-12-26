//! What the styles under a run say, in a paragraph a save writes again: the runs keep the looks the model gives them, whatever the paragraph's style or the parent of their own states.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, ShapeRef, SheetRef, TextPart, Value, root_text};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part, real, shape_mut};
use crate::write::text::write_runs::{chars, id_of, row_cell, set_parts, set_row, shape, the_shape};

/// `P1` is centred and its text is slanted and of 20 points, `P2` is indented, `T1` is bold.
const STYLES: &str = r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/><style:text-properties fo:font-style="italic" fo:font-size="20pt"/></style:style><style:style style:name="P2" style:family="paragraph"><style:paragraph-properties fo:margin-left="0.5cm"/></style:style><style:style style:name="T1" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"#;

/// The common styles `Em`, `Strong` over it, and the paragraph style `Body`: slanted and spaced, bold, and of 20 points in capitals.
const COMMON: &str = r#"<style:style style:name="Em" style:family="text"><style:text-properties fo:font-style="italic" fo:letter-spacing="0.05cm"/></style:style><style:style style:name="Strong" style:family="text" style:parent-style-name="Em"><style:text-properties fo:font-weight="bold"/></style:style><style:style style:name="Body" style:family="paragraph"><style:text-properties fo:font-size="20pt" fo:text-transform="uppercase"/></style:style>"#;

/// `Title` is spaced after. `Under` states nothing of its own and has a parent.
const PARENTED: &str = r#"<style:style style:name="Title" style:family="paragraph"><style:paragraph-properties fo:margin-bottom="0.2cm"/></style:style><style:style style:name="Under" style:family="paragraph" style:parent-style-name="Middle"><style:paragraph-properties/></style:style>"#;

/// `Middle` centres its lines, indents them 1 cm and spaces them 150 %.
const MIDDLE: &str = r#"<style:style style:name="Middle" style:family="paragraph"><style:paragraph-properties fo:text-align="center" fo:margin-left="1cm" fo:line-height="150%"/></style:style>"#;

/// For each run of characters of the text: the characters, the size of its row in points and the bits of its `Style`.
fn runs_of(doc: &diacraft_doc::Document) -> Vec<(String, Option<i64>, u32)> {
    let shape = the_shape(doc);
    let mut row = 0;
    let mut out = Vec::new();
    for part in shape.text.iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Cp(ix) => row = *ix,
            TextPart::Chars(c) => {
                let cell = |name: &str| row_cell(shape, "Character", row, name);
                out.push((c.to_string(), cell("Size").map(|s| (s * 72.0).round() as i64), cell("Style").unwrap_or(0.0) as u32));
            }
            _ => {}
        }
    }
    out
}

/// A paragraph made a list's leaves its style, which said the size and the slant of its text: the text keeps both, in a span of the file and beside it.
#[test]
fn a_paragraph_made_an_item_of_a_list_keeps_the_look_its_style_gave_its_text() {
    let inner = r#"<text:p text:style-name="P1"><text:span text:style-name="T1">ab</text:span>cd</text:p>"#;
    let mut o = open(&Drawing::a4().auto(STYLES).page(&shape("x", "1cm", inner)));
    assert_eq!(runs_of(&o.doc), [("ab".to_owned(), Some(20), 3), ("cd".to_owned(), Some(20), 2)]);
    set_row(&mut o, "Paragraph", 0, &[("HorzAlign", 1.0), ("Bullet", 1.0)]);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let back = open_bytes(saved.bytes.clone());
    assert_eq!(row_cell(the_shape(&back.doc), "Paragraph", 0, "Bullet"), Some(1.0));
    assert_eq!(runs_of(&back.doc), runs_of(&o.doc), "{}", part(&saved.bytes, "content.xml"));
}

/// A paragraph put beside one whose style slants its text takes that style with its row, and its own text is upright where its row does not say it is slanted.
#[test]
fn a_paragraph_put_beside_one_of_a_slanted_style_has_the_look_of_its_own_row() {
    let mut o = open(&Drawing::a4().auto(STYLES).page(&shape("x", "1cm", r#"<text:p text:style-name="P1">ab</text:p>"#)));
    set_row(&mut o, "Character", 1, &[("Size", 0.125)]);
    set_parts(&mut o, vec![TextPart::Cp(0), TextPart::Pp(0), chars("ab\n"), TextPart::Cp(1), chars("cd")]);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let back = open_bytes(saved.bytes.clone());
    assert_eq!(runs_of(&back.doc), [("ab\n".to_owned(), Some(20), 2), ("cd".to_owned(), Some(9), 0)], "{}", part(&saved.bytes, "content.xml"));
}

/// The span of a neighbour says less than its row does when the neighbour's style says the rest: a run of that row in a paragraph of another style is given all of it.
#[test]
fn a_run_of_a_neighbours_row_in_a_paragraph_of_another_style_has_the_whole_look() {
    let inner = r#"<text:p text:style-name="P1"><text:span text:style-name="T1">ab</text:span></text:p><text:p text:style-name="P2">ef</text:p>"#;
    let mut o = open(&Drawing::a4().auto(STYLES).page(&shape("x", "1cm", inner)));
    let bold =
        the_shape(&o.doc).text.iter().flat_map(|t| t.parts.iter()).find_map(|p| if let TextPart::Cp(ix) = p { Some(*ix) } else { None }).unwrap_or(0);
    let (first, second) = (row_cell(the_shape(&o.doc), "Paragraph", 0, "HorzAlign"), row_cell(the_shape(&o.doc), "Paragraph", 1, "IndLeft"));
    assert!(first.is_some() && second.is_some(), "a row for each paragraph");
    let plain = 1 - bold;
    let parts = vec![TextPart::Cp(bold), TextPart::Pp(0), chars("ab\n"), TextPart::Pp(1), chars("cd\n"), TextPart::Cp(plain), chars("ef")];
    set_parts(&mut o, parts);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let back = open_bytes(saved.bytes.clone());
    let looks: Vec<(String, Option<i64>, u32)> = runs_of(&back.doc);
    let joined: String = looks.iter().filter(|(_, size, bits)| *size == Some(20) && *bits == 3).map(|(c, ..)| c.as_str()).collect();
    assert_eq!(joined.trim_end(), "ab\ncd", "{looks:?}\n{}", part(&saved.bytes, "content.xml"));
}

/// A run whose row says nothing of what a common style under it states has its own look, whether that style is the paragraph's, the parent of the run's or a parent of that one. Its style says the
/// attributes those state and no other.
#[test]
fn a_run_over_common_styles_says_what_they_state_and_its_row_does_not() {
    let auto = r##"<style:style style:name="T1" style:family="text" style:parent-style-name="Strong"><style:text-properties fo:color="#cc0000"/></style:style>"##;
    let stated = |content: &str, name: &str| content.split("</office:automatic-styles>").next().is_some_and(|styles| styles.contains(name));
    let cases = [
        (
            r#"<text:p>ab<text:span text:style-name="T1">cd</text:span></text:p>"#,
            ["fo:font-style=\"normal\"", "fo:letter-spacing=\"normal\""],
            ["fo:text-transform", "style:text-scale"],
        ),
        (
            r#"<text:p text:style-name="Body">cd</text:p>"#,
            ["fo:text-transform=\"none\"", "fo:font-size=\"9pt\""],
            ["fo:letter-spacing", "style:text-scale"],
        ),
    ];
    for (inner, says, leaves) in cases {
        let mut o = open(&Drawing::a4().common(COMMON).auto(auto).page(&shape("x", "1cm", inner)));
        let row = the_shape(&o.doc).text.iter().flat_map(|t| t.parts.iter()).fold(0, |row, p| if let TextPart::Cp(ix) = p { *ix } else { row });
        set_row(&mut o, "Character", row, &[("Size", 0.125)]);
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
        let content = part(&saved.bytes, "content.xml");
        assert!(says.iter().all(|name| stated(&content, name)), "{says:?}: {content}");
        assert!(leaves.iter().all(|name| !stated(&content, name)), "{leaves:?}: {content}");
        let back = open_bytes(saved.bytes.clone());
        assert_eq!(runs_of(&back.doc).last(), Some(&("cd".to_owned(), Some(9), 0)), "{content}");
    }
}

/// A run put on another row, which says less than the row the file has it on, shows what that row says and what the shape gives: its style, made from the one its span names, says no to what that
/// style's parent states.
#[test]
fn a_run_put_on_a_row_that_says_less_has_nothing_of_its_old_look() {
    let auto =
        r#"<style:style style:name="T1" style:family="text" style:parent-style-name="Em"><style:text-properties fo:font-size="9pt"/></style:style>"#;
    let mut o =
        open(&Drawing::a4().common(COMMON).auto(auto).page(&shape("x", "1cm", r#"<text:p><text:span text:style-name="T1">cd</text:span></text:p>"#)));
    assert_eq!(runs_of(&o.doc), [("cd".to_owned(), Some(9), 2)]);
    set_row(&mut o, "Character", 1, &[("Size", 0.125)]);
    set_parts(&mut o, vec![TextPart::Cp(1), chars("cd")]);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let back = open_bytes(saved.bytes.clone());
    assert_eq!(runs_of(&back.doc), [("cd".to_owned(), Some(9), 0)], "{}", part(&saved.bytes, "content.xml"));
}

/// `ab` on the style `Title` and `cd` on the style `Under`, in a drawing whose common styles are `common`.
fn over_parents(common: &str) -> Open {
    let inner = r#"<text:p text:style-name="Title">ab</text:p><text:p text:style-name="Under">cd</text:p>"#;
    open(&Drawing::a4().auto(PARENTED).common(common).page(&shape("x", "1cm", inner)))
}

/// What the paragraph that holds `letters` shows of its alignment, left indent, spacing of lines and space after: what the shape gives for its row.
fn paragraph_shows(doc: &Document, letters: &str) -> Vec<f64> {
    let (mut row, mut on) = (0, None);
    for part in the_shape(doc).text.iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Pp(ix) => row = *ix,
            TextPart::Chars(c) if c.contains(letters) => on = Some(row),
            _ => {}
        }
    }
    let on = on.unwrap_or_else(|| panic!("no paragraph holds {letters}"));
    let res = Resolver::new(doc);
    let page = doc.pages.get(0).unwrap();
    let place = page.shapes.iter().position(|s| s.id == id_of(doc)).unwrap();
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(page.id), u32::try_from(place).unwrap()));
    ["HorzAlign", "IndLeft", "SpLine", "SpAfter"]
        .into_iter()
        .map(|name| {
            let cell = res.resolve_or_root(&at, &CellAddr::in_row("Paragraph", None, RowKey::Ix(on), name)).and_then(|r| r.value.cell);
            let assumed = || root_text::CELLS.iter().find(|c| c.section == Some("Paragraph") && c.name == name).map(|c| Value::from_text(c.value));
            cell.and_then(|c| c.value.clone()).or_else(assumed).and_then(|v| v.number()).unwrap_or(0.0)
        })
        .collect()
}

/// The same cells, but for the last digits of a length read from its text.
fn same(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6)
}

/// The two paragraphs typed anew as `shape.set_text` leaves them: no marker but the row of the title, which says nothing of what `Middle` states.
fn typed_anew(o: &mut Open) {
    set_parts(o, vec![TextPart::Pp(0), chars("ab\ncd")]);
}

/// The save into the file, and the file read again.
fn saved_and_read(o: &Open) -> (Vec<u8>, Open) {
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let back = open_bytes(saved.bytes.clone());
    (saved.bytes, back)
}

/// A line centred and indented by the parent of its style, put on the row of a title that says nothing of either, stands where that row puts it: at the left, with no indent and the spacing the
/// title has. A second save gives the same bytes.
#[test]
fn a_line_put_on_another_row_says_what_the_parent_of_its_style_states_and_the_row_does_not() {
    let mut o = over_parents(MIDDLE);
    let before = paragraph_shows(&o.doc, "cd");
    assert!(before[0] == 1.0 && same(&before[1..2], &[1.0 / 2.54]), "the parent centres and indents it: {before:?}");
    typed_anew(&mut o);
    let title = paragraph_shows(&o.doc, "ab");
    assert_eq!(paragraph_shows(&o.doc, "cd"), title, "the model shows the line as the title");
    let (bytes, back) = saved_and_read(&o);
    assert!(same(&paragraph_shows(&back.doc, "cd"), &title), "{:?} {title:?}: {}", paragraph_shows(&back.doc, "cd"), part(&bytes, "content.xml"));
    let again = real(&o.doc, &bytes, &back.index).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again.bytes, bytes, "a second save");
}

/// The parent of the parent, and parents that lead round in a circle, are read as one parent is.
#[test]
fn what_a_parent_of_a_parent_or_a_circle_of_parents_states_is_said_too() {
    let sub = r#"<style:style style:name="Middle" style:family="paragraph" style:parent-style-name="Far"/><style:style style:name="Far" style:family="paragraph"><style:paragraph-properties fo:text-align="center" fo:margin-left="1cm" fo:line-height="150%"/></style:style>"#;
    let circle = r#"<style:style style:name="Middle" style:family="paragraph" style:parent-style-name="Back"><style:paragraph-properties fo:text-align="center" fo:margin-left="1cm"/></style:style><style:style style:name="Back" style:family="paragraph" style:parent-style-name="Middle"><style:paragraph-properties fo:line-height="150%"/></style:style>"#;
    for (what, common) in [("a parent of a parent", sub), ("a circle", circle)] {
        let mut o = over_parents(common);
        typed_anew(&mut o);
        let title = paragraph_shows(&o.doc, "ab");
        let (bytes, back) = saved_and_read(&o);
        assert!(
            same(&paragraph_shows(&back.doc, "cd"), &title),
            "{what}: {:?} {title:?}: {}",
            paragraph_shows(&back.doc, "cd"),
            part(&bytes, "content.xml")
        );
    }
}

/// What the parent says as the drawing shows it is not said again: `Middle` here puts its lines at the left, so the style says the indent and no alignment.
#[test]
fn what_the_parent_says_as_the_drawing_shows_it_is_not_said_again() {
    let left = r#"<style:style style:name="Middle" style:family="paragraph"><style:paragraph-properties fo:text-align="left" fo:margin-left="1cm"/></style:style>"#;
    let mut o = over_parents(left);
    typed_anew(&mut o);
    let title = paragraph_shows(&o.doc, "ab");
    let (bytes, back) = saved_and_read(&o);
    let content = part(&bytes, "content.xml");
    let styles = content.split("</office:automatic-styles>").next().unwrap_or_default();
    assert!(styles.contains("fo:margin-left"), "the indent is taken back: {content}");
    assert!(!styles.contains("fo:text-align"), "{content}");
    assert!(same(&paragraph_shows(&back.doc, "cd"), &title), "{:?} {title:?}: {content}", paragraph_shows(&back.doc, "cd"));
}

/// **A row that only loses a cell shows its parent's again**: the line, on the row it had, less its alignment, is centred as `Middle` says.
#[test]
fn a_row_that_only_loses_its_alignment_shows_the_parents_again() {
    let mut o = over_parents(MIDDLE);
    let id = id_of(&o.doc);
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
    let section = Arc::make_mut(sheet.sections.iter_mut().find(|s| s.name.as_str() == "Paragraph").unwrap());
    let row = section.rows.iter_mut().find(|r| r.ix == Some(1)).expect("the row of the second paragraph");
    let gone = Arc::make_mut(row).cells.remove("HorzAlign");
    assert!(gone.is_some(), "the row said the alignment");
    let (bytes, back) = saved_and_read(&o);
    assert_eq!(paragraph_shows(&back.doc, "cd")[0], 1.0, "{}", part(&bytes, "content.xml"));
}
