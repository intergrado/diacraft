//! The notes and the check after a save of a list and of a connection point: a list that the file itself holds says no false note or difference, and a loss beside it is told.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Value as CellValue};
use diacraft_engine::{Session, check};
use serde_json::{Value, json};

use crate::io::check::save_check_misses::named;
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in, without_ours};

use super::odg_list_files::{FILE_2, FILE_3, FILE_4};

/// The words of the warning that other programs show the words without a format.
const PLAIN: &str = "a format that an .odg cannot say";

/// The list style `L1` of one bulleted level, its mark placed by the space before it and its least width.
const LIST: &str = concat!(
    r#"<text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="●">"#,
    r#"<style:list-level-properties text:space-before="0.3cm" text:min-label-width="0.9cm"/>"#,
    r#"<style:text-properties fo:font-family="StarSymbol" fo:font-size="45%"/></text:list-level-style-bullet></text:list-style>"#
);

/// The paragraph style `PL` of the paragraphs of the first file: a margin and a hanging indent of its own.
const INDENTED_PARAGRAPH: &str = r#"<style:style style:name="PL" style:family="paragraph"><style:paragraph-properties fo:margin-left="1.2cm" fo:text-indent="-0.9cm"/></style:style>"#;

/// The custom shape of the first file: a bulleted list whose paragraphs have an indent of their own.
const LIST_ONE: &str = concat!(
    r#"<draw:custom-shape svg:x="2cm" svg:y="2cm" svg:width="12cm" svg:height="8cm">"#,
    r#"<text:list text:style-name="L1"><text:list-item><text:p text:style-name="PL">one</text:p></text:list-item>"#,
    r#"<text:list-item><text:p text:style-name="PL">two</text:p></text:list-item></text:list>"#,
    r#"<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#
);

/// The custom shape of the second file: the same bulleted list with paragraphs of no style of their own.
const LIST_TWO: &str = concat!(
    r#"<draw:custom-shape svg:x="2cm" svg:y="2cm" svg:width="12cm" svg:height="8cm">"#,
    r#"<text:list text:style-name="L1"><text:list-item><text:p>one</text:p></text:list-item>"#,
    r#"<text:list-item><text:p>two</text:p></text:list-item></text:list>"#,
    r#"<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#
);

/// The graphic style `G` of the third file.
const GLUE_STYLE: &str =
    r##"<style:style style:name="G" style:family="graphic"><style:graphic-properties draw:fill-color="#ddeeff"/></style:style>"##;

/// The custom shape of the third file: a rectangle with two connection points of its own beside the usual four.
const GLUE_SHAPE: &str = concat!(
    r#"<draw:custom-shape draw:style-name="G" svg:x="2cm" svg:y="2cm" svg:width="6cm" svg:height="4cm">"#,
    r#"<draw:glue-point draw:id="4" svg:x="5cm" svg:y="0cm" draw:align="top-left" draw:escape-direction="right"/>"#,
    r#"<draw:glue-point draw:id="5" svg:x="1cm" svg:y="1cm" draw:align="top-left" draw:escape-direction="up"/>"#,
    r#"<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#
);

/// The bold style of a word: its face and weight, with the span that names it.
const BOLD_STYLE: &str = r#"<style:style style:name="TB" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"#;

/// The drawing of the first file.
fn drawing_of_one() -> Drawing {
    Drawing { auto: format!("{INDENTED_PARAGRAPH}{LIST}"), ..Drawing::new() }.page(LIST_ONE)
}

/// The drawing of the second file.
fn drawing_of_two() -> Drawing {
    Drawing { auto: LIST.to_owned(), ..Drawing::new() }.page(LIST_TWO)
}

/// The drawing of the third file.
fn drawing_of_three() -> Drawing {
    Drawing { auto: GLUE_STYLE.to_owned(), ..Drawing::new() }.page(GLUE_SHAPE)
}

/// The third file saved as an `.odg` and opened again.
fn opened_three(dir: &Dir) -> Session {
    let mut s = open_bytes_in(dir, "three.odg", &drawing_of_three().bytes());
    run(&mut s, "file.save_as", json!({ "path": dir.path("opened.odg") }));
    opened(&dir.path("opened.odg"))
}

/// The number of the first shape of the first page.
fn first_shape_id(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id
}

/// How many warnings of `said` name words that other programs show without their format.
fn plain_words_said(said: &Value) -> usize {
    said["warnings"].as_array().map_or(0, |words| words.iter().filter_map(Value::as_str).filter(|words| words.contains(PLAIN)).count())
}

/// The `Connection` section of the first shape of the first page of `doc`.
fn connection_section(doc: &mut Document) -> &mut diacraft_doc::Section {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    let sheet = Arc::make_mut(&mut shape.sheet);
    Arc::make_mut(sheet.sections.iter_mut().find(|section| section.name.as_str() == "Connection").unwrap())
}

#[test]
fn a_lists_own_gap_in_a_file_says_no_plain_words_note() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "one.odg", &drawing_of_one().bytes());
    let id = first_shape_id(&s);
    run(&mut s, "text.format", json!({ "ids": [id], "color": "#C00000" }));
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(plain_words_said(&said), 0, "coloured words saved into the file: {said}");
    assert_eq!(named(&said), Vec::<String>::new(), "{said}");
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "one.odg", &drawing_of_one().bytes());
    let said = run(&mut s, "file.save_as", json!({ "path": dir.path("one.diacraft") }));
    assert_eq!(plain_words_said(&said), 0, "kept as a .diacraft: {said}");
    let mut back = opened(&dir.path("one.diacraft"));
    let said = run(&mut back, "file.save_as", json!({ "path": dir.path("back.odg") }));
    assert_eq!(plain_words_said(&said), 0, "saved as an .odg from a .diacraft: {said}");
    assert_eq!(named(&said), Vec::<String>::new(), "{said}");
}

#[test]
fn a_gap_set_on_a_list_diacraft_made_is_told_as_plain_words() {
    let dir = Dir::new();
    let mut s = crate::blank_session();
    let made = run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "flowchart", "master": "process", "x": 2.0, "y": 9.0 }));
    let id = made["id"].as_u64().unwrap();
    run(&mut s, "shape.set_text", json!({ "page": 1, "id": id, "text": "one\ntwo" }));
    run(&mut s, "text.format", json!({ "ids": [id], "page": 1, "bullet": 1, "text_position": 0.3 }));
    let said = run(&mut s, "file.save_as", json!({ "path": dir.path("made.odg") }));
    assert!(plain_words_said(&said) > 0, "a gap set by hand is told: {said}");
}

#[test]
fn a_list_with_its_bullets_taken_off_saves_through_diacraft_with_no_text_formatting() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "two.odg", &drawing_of_two().bytes());
    let id = first_shape_id(&s);
    run(&mut s, "text.format", json!({ "ids": [id], "bullet": 0 }));
    let said = run(&mut s, "file.save_as", json!({ "path": dir.path("two.diacraft") }));
    assert_eq!(named(&said), Vec::<String>::new(), "{said}");
    let mut back = opened(&dir.path("two.diacraft"));
    let said = run(&mut back, "file.save_as", json!({ "path": dir.path("back.odg") }));
    assert_eq!(named(&said), Vec::<String>::new(), "{said}");
    assert_eq!(said["checked"]["done"], json!(true), "{said}");
}

#[test]
fn a_list_lost_where_the_bullet_is_still_shown_is_told_as_text_formatting() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "two.odg", &drawing_of_two().bytes());
    run(&mut s, "file.save_as", json!({ "path": dir.path("two.diacraft") }));
    let mut back = opened(&dir.path("two.diacraft"));
    let lose = |doc: &mut Document| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        Arc::make_mut(shape.text.as_mut().unwrap()).ext.make_mut().odf.paragraphs.iter_mut().for_each(|para| para.levels.clear());
    };
    let said = check::seams::with_tamper(lose, || run(&mut back, "file.save_as", json!({ "path": dir.path("back.odg") })));
    assert_eq!(named(&said), ["text-formatting"], "{said}");
}

/// The page drawn at 40 pixels to the inch on white paper: its size and its pixels.
fn render(doc: &Document) -> (u32, u32, Vec<u8>) {
    let page = doc.pages.get(0).unwrap().id;
    let view = diacraft_render::View::fit_page(doc, page, 40.0).unwrap();
    let mut renderer = diacraft_render::Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    renderer.set_limits(diacraft_render::Limits::unlimited_time());
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let out = renderer.render(doc, page, &view);
    (out.width, out.height, out.rgba_premul)
}

/// A line of a list that the file holds, centered or spaced, says no plain words note, and the drawing, the file opened again and the file without DiaCraft's data draw the same pixels.
#[test]
fn a_line_of_a_file_list_formatted_in_any_way_says_no_plain_words_note() {
    let edits = [
        json!({ "align": "center" }),
        json!({ "space_before": 12 }),
        json!({ "space_after": 6 }),
        json!({ "line_spacing": 150 }),
        json!({ "bullet_size": 80 }),
    ];
    for (what, xml) in [("file 4", FILE_4), ("file 3", FILE_3)] {
        for edit in &edits {
            let dir = Dir::new();
            let mut s = open_bytes_in(&dir, "in.fodg", xml.as_bytes());
            let id = first_shape_id(&s);
            let mut params = json!({ "ids": [id], "start": 0, "end": 3 });
            for (name, value) in edit.as_object().unwrap() {
                params[name.as_str()] = value.clone();
            }
            run(&mut s, "text.format", params);
            let said = run(&mut s, "file.save_as", json!({ "path": dir.path("out.odg") }));
            assert_eq!(plain_words_said(&said), 0, "{what}, {edit}, as an .odg: {said}");
            assert_eq!(named(&said), Vec::<String>::new(), "{what}, {edit}, as an .odg: {said}");
            let bytes = dir.read("out.odg");
            let again = open_bytes_in(&dir, "again.odg", &bytes);
            let plain_bytes = without_ours(&bytes);
            let plain = open_bytes_in(&dir, "plain.odg", &plain_bytes);
            let drawn = render(s.document().unwrap());
            assert_eq!(render(again.document().unwrap()), drawn, "{what}, {edit}: the file opened again draws as the window did");
            assert_eq!(render(plain.document().unwrap()), drawn, "{what}, {edit}: the file without DiaCraft's data draws as the window did");

            let mut into = open_bytes_in(&dir, "into.fodg", xml.as_bytes());
            let id = first_shape_id(&into);
            let mut params = json!({ "ids": [id], "start": 0, "end": 3 });
            for (name, value) in edit.as_object().unwrap() {
                params[name.as_str()] = value.clone();
            }
            run(&mut into, "text.format", params);
            let said = run(&mut into, "file.save", json!({}));
            assert_eq!(plain_words_said(&said), 0, "{what}, {edit}, into the file: {said}");
        }
    }
}

/// The last line of a list joined with the plain paragraph after it saves with no text formatting difference, as an `.odg` and as a `.diacraft`, and both forms draw the same pixels.
#[test]
fn a_list_line_joined_with_the_plain_paragraph_after_it_says_no_text_formatting() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "in.fodg", FILE_2.as_bytes());
    let id = first_shape_id(&s);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "", "start": 19, "end": 20 }));
    let said = run(&mut s, "file.save_as", json!({ "path": dir.path("out.odg") }));
    assert_eq!(named(&said), Vec::<String>::new(), "as an .odg: {said}");

    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "in.fodg", FILE_2.as_bytes());
    let id = first_shape_id(&s);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "", "start": 19, "end": 20 }));
    let said = run(&mut s, "file.save_as", json!({ "path": dir.path("joined.diacraft") }));
    assert_eq!(named(&said), Vec::<String>::new(), "as a .diacraft: {said}");
    let mut kept = opened(&dir.path("joined.diacraft"));
    let said = run(&mut kept, "file.save_as", json!({ "path": dir.path("joined.odg") }));
    assert_eq!(named(&said), Vec::<String>::new(), "the .diacraft as an .odg: {said}");

    let kept = opened(&dir.path("joined.diacraft"));
    let odg = opened(&dir.path("joined.odg"));
    assert_eq!(render(odg.document().unwrap()), render(kept.document().unwrap()), "the .odg and the .diacraft draw the same pixels");
}

/// The file `xml` with the word `word` of its paragraph `words` in the bold span `TB`, which carries an element of its own.
fn with_bold_word(xml: &str, words: &str, word: &str) -> String {
    let span = format!(r#"<text:span text:style-name="TB" text:class-names="Bold">{word}</text:span>"#);
    let mut out = xml.replacen(words, &words.replacen(word, &span, 1), 1);
    if !out.contains(BOLD_STYLE) {
        out = out.replacen(r#"<text:list-style style:name="L1">"#, &format!("{BOLD_STYLE}<text:list-style style:name=\"L1\">"), 1);
    }
    out
}

/// Takes the element of every run of the first shape away, as a file without the bold span's own markup would read back.
fn forget_run_elements(doc: &mut Document) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    for at in 0..page.shapes.len() {
        let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        if let Some(text) = shape.text.as_mut() {
            for paragraph in &mut Arc::make_mut(text).ext.make_mut().odf.paragraphs {
                for run in &mut paragraph.runs {
                    run.element = None;
                }
            }
        }
    }
}

/// Takes the held values of every run of the first shape away, as a file without the bold of a span would read back.
fn forget_run_styles(doc: &mut Document) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    for at in 0..page.shapes.len() {
        let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        if let Some(text) = shape.text.as_mut() {
            for paragraph in &mut Arc::make_mut(text).ext.make_mut().odf.paragraphs {
                for run in &mut paragraph.runs {
                    run.style.held.clear();
                }
            }
        }
    }
}

/// A bold word lost from the plain paragraph joined onto a list line is told.
#[test]
fn a_bold_word_lost_in_a_joined_list_line_is_told() {
    let xml = with_bold_word(FILE_2, r#"<text:p text:style-name="PL">two</text:p>"#, "wo");
    let xml = with_bold_word(&xml, r#"<text:p text:style-name="PC">after</text:p>"#, "ft");
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "in.fodg", xml.as_bytes());
    let id = first_shape_id(&s);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "", "start": 19, "end": 20 }));
    let said = check::seams::with_tamper(forget_run_elements, || run(&mut s, "file.save_as", json!({ "path": dir.path("out.odg") })));
    assert_eq!(named(&said), ["text-formatting"], "{said}");
}

/// A bold word lost from a line whose bullet was taken off is told.
#[test]
fn a_bold_word_lost_in_a_line_with_its_bullet_taken_off_is_told() {
    let xml = with_bold_word(FILE_3, r#"<text:p text:style-name="PL">one</text:p>"#, "on");
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "in.fodg", xml.as_bytes());
    let id = first_shape_id(&s);
    run(&mut s, "text.format", json!({ "ids": [id], "start": 0, "end": 3, "bullet": 0 }));
    let said = check::seams::with_tamper(forget_run_styles, || run(&mut s, "file.save_as", json!({ "path": dir.path("out.odg") })));
    assert_eq!(named(&said), ["text-formatting"], "{said}");
}

#[test]
fn deleting_a_connection_point_saves_with_no_connection_difference() {
    let dir = Dir::new();
    let mut s = opened_three(&dir);
    let id = first_shape_id(&s);
    run(&mut s, "sheet.delete_row", json!({ "id": id, "section": "Connection", "row": 5 }));
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(named(&said), Vec::<String>::new(), "{said}");
    assert_eq!(said["checked"]["done"], json!(true), "{said}");
}

#[test]
fn a_connection_point_moved_or_lost_in_the_file_is_told() {
    let moved = |doc: &mut Document| {
        let row = Arc::make_mut(connection_section(doc).rows.iter_mut().find(|row| row.ix.is_some_and(|ix| ix >= 4)).unwrap());
        row.cells.insert(CellName::new("X"), Cell::constant(CellValue::from_text("0.1")));
    };
    let lost = |doc: &mut Document| {
        connection_section(doc).rows.retain(|row| row.ix.is_none_or(|ix| ix < 4));
    };
    for (what, lose) in [("moved", moved as fn(&mut Document)), ("lost", lost)] {
        let dir = Dir::new();
        let mut s = opened_three(&dir);
        let id = first_shape_id(&s);
        run(&mut s, "sheet.delete_row", json!({ "id": id, "section": "Connection", "row": 5 }));
        let said = check::seams::with_tamper(lose, || run(&mut s, "file.save", json!({})));
        let told = named(&said);
        assert!(told.iter().any(|class| class == "connections"), "{what}: {said}");
    }
}

/// The start tags of the connection points in the file at `path`, as written.
fn points_in(path: &str) -> Vec<String> {
    let content = content_of(&std::fs::read(path).unwrap());
    content.split("<draw:glue-point ").skip(1).map(|rest| rest.split("/>").next().unwrap().trim().to_owned()).collect()
}

/// A point that is deleted moves those after it up by one. Each of them is still the element that the file had, placed from the corner that the file says, under its new number: another program keeps it at that
/// corner when the shape is resized. The same by way of a `.diacraft`, whose `.odg` is written whole.
#[test]
fn the_points_after_a_deleted_one_are_the_files_own_under_new_numbers() {
    let dir = Dir::new();
    let mut s = opened_three(&dir);
    let id = first_shape_id(&s);
    run(&mut s, "sheet.delete_row", json!({ "id": id, "section": "Connection", "row": 5 }));
    let point = r#"draw:id="4" svg:x="1cm" svg:y="1cm" draw:align="top-left" draw:escape-direction="up""#;
    run(&mut s, "file.save_as", json!({ "path": dir.path("three.diacraft") }));
    let said = run(&mut opened(&dir.path("three.diacraft")), "file.save_as", json!({ "path": dir.path("whole.odg") }));
    assert_eq!(named(&said), Vec::<String>::new(), "written whole: {said}");
    assert_eq!(points_in(&dir.path("whole.odg")), [point], "written whole");
    let mut s = opened(&dir.path("opened.odg"));
    run(&mut s, "sheet.delete_row", json!({ "id": id, "section": "Connection", "row": 5 }));
    run(&mut s, "file.save", json!({}));
    assert_eq!(points_in(&dir.path("opened.odg")), [point], "saved into the file");
}

/// The shape of the third file with a third point of its own, placed from the corner below at the right, and a line glued to that point.
fn three_points_and_a_line(dir: &Dir) -> Session {
    let third =
        r#"<draw:glue-point draw:id="6" svg:x="-1cm" svg:y="-1cm" draw:align="bottom-right" draw:escape-direction="down"/><draw:enhanced-geometry"#;
    let shape = GLUE_SHAPE.replace("<draw:custom-shape", r#"<draw:custom-shape draw:id="s" xml:id="s""#).replace("<draw:enhanced-geometry", third);
    let line =
        r#"<draw:connector draw:type="line" svg:x1="7cm" svg:y1="5cm" svg:x2="12cm" svg:y2="12cm" draw:start-shape="s" draw:start-glue-point="6"/>"#;
    let drawing = Drawing { auto: GLUE_STYLE.to_owned(), ..Drawing::new() }.page(&format!("{shape}{line}"));
    let mut s = open_bytes_in(dir, "line.odg", &drawing.bytes());
    run(&mut s, "file.save", json!({}));
    opened(&dir.path("line.odg"))
}

/// The points are deleted one after the other, each in a save of its own: the line stays glued to the point that it was glued to, whatever number that has.
#[test]
fn a_line_stays_on_its_point_while_the_points_before_it_are_deleted() {
    let dir = Dir::new();
    let mut s = three_points_and_a_line(&dir);
    let glued_to = |s: &Session| {
        let connects = &s.document().unwrap().pages.get(0).unwrap().connects;
        connects.iter().map(|connect| connect.to_cell.as_deref().unwrap_or_default().to_owned()).collect::<Vec<_>>()
    };
    assert_eq!(glued_to(&s), ["Connections.X7"], "as the file has it");
    for (number, cell) in [(5, "Connections.X6"), (4, "Connections.X5")] {
        let id = first_shape_id(&s);
        run(&mut s, "sheet.delete_row", json!({ "id": id, "section": "Connection", "row": 5 }));
        let said = run(&mut s, "file.save", json!({}));
        assert_eq!(named(&said), Vec::<String>::new(), "{said}");
        let points = points_in(&dir.path("line.odg"));
        let last = format!(r#"draw:id="{number}" svg:x="-1cm" svg:y="-1cm" draw:align="bottom-right" draw:escape-direction="down""#);
        assert_eq!(points.last(), Some(&last), "{points:?}");
        assert!(content_of(&dir.read("line.odg")).contains(&format!(r#"draw:start-glue-point="{number}""#)), "the line names the point {number}");
        s = opened(&dir.path("line.odg"));
        assert_eq!(glued_to(&s), [cell], "opened again");
    }
}

/// Two points are deleted in two saves of one session. The drawing still holds each point with the element of the file that was opened, whose numbers are two saves old by then.
#[test]
fn a_point_keeps_its_element_through_the_saves_of_one_session() {
    let dir = Dir::new();
    let mut s = three_points_and_a_line(&dir);
    let id = first_shape_id(&s);
    for (number, left) in [(5, 2), (4, 1)] {
        run(&mut s, "sheet.delete_row", json!({ "id": id, "section": "Connection", "row": 5 }));
        let said = run(&mut s, "file.save", json!({}));
        assert_eq!(named(&said), Vec::<String>::new(), "{said}");
        let points = points_in(&dir.path("line.odg"));
        let last = format!(r#"draw:id="{number}" svg:x="-1cm" svg:y="-1cm" draw:align="bottom-right" draw:escape-direction="down""#);
        assert_eq!((points.len(), points.last()), (left, Some(&last)), "{points:?}");
    }
}

/// A shape that is turned a quarter in the same save has its points written for the turn, each from the corner that its own corner went to, also the ones that a deletion moved up.
#[test]
fn a_point_that_moved_up_stays_at_its_corner_when_the_shape_is_turned_too() {
    let dir = Dir::new();
    let mut s = opened_three(&dir);
    let id = first_shape_id(&s);
    run(&mut s, "sheet.delete_row", json!({ "id": id, "section": "Connection", "row": 5 }));
    run(&mut s, "shape.rotate", json!({ "ids": [id], "by": 90.0 }));
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(named(&said), Vec::<String>::new(), "{said}");
    let points = points_in(&dir.path("opened.odg"));
    assert!(matches!(&points[..], [point] if point.contains(r#"draw:id="4""#) && point.contains(r#"draw:align="bottom-left""#)), "{points:?}");
}
