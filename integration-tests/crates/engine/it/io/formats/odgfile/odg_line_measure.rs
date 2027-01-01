//! **How far apart the lines of a drawing stand, from file to file**: a drawing that another program made as an `.odg` measures its lines by the height
//! of the font, every other drawing by the size of the letters, and each stays so through every save. The lines are compared as the drawing is exported.

use diacraft_doc::{CellAddr, LineMeasure, Lookup, Owner, RowKey};
use diacraft_engine::measure::use_bundled_fonts;
use diacraft_engine::{ClipboardOffer, Session};
use serde_json::{Value, json};

use crate::draw::copy::clip_shapes::fragment_of;
use crate::draw::shapes::edit::drop_shape;
use crate::io::formats::odgfile::odg_file::save_loose;
use crate::support::odg_build::{Dir, Drawing, id_of, open_bytes_in, open_drawing, part_bytes};
use crate::{blank_session, run};

/// Three lines of DejaVu Sans of 18 points at 100 %, from base line to base line: by the font and by the size, millimetres.
const BY_FONT: f64 = 7.39;
const BY_SIZE: f64 = 6.35;

const NEAR_MM: f64 = 0.02;

const PATH: &str = "DiaCraft/document.xml";

/// DiaCraft's document file in a package, with nothing in it.
const BARE: &str = r#"<?xml version="1.0" encoding="UTF-8"?><diacraft:document xmlns:diacraft="urn:app.diacraft:extension" version="2"/>"#;

/// A drawing of another program: a rectangle `P` of two paragraphs in the letters of `A` below, with 2 mm under the upper one and 3 mm over the lower one, and
/// one with no words.
fn of_two_paragraphs() -> Drawing {
    let mut drawing = Drawing::new();
    drawing.auto.push_str(r##"<style:style style:name="gP" style:family="graphic"><style:graphic-properties draw:textarea-vertical-align="top" fo:padding-top="0cm" fo:padding-bottom="0cm" fo:padding-left="0cm" fo:padding-right="0cm"/><style:text-properties fo:font-family="DejaVu Sans" fo:font-size="18pt" fo:color="#000000"/></style:style>"##);
    drawing.auto.push_str(r#"<style:style style:name="PU" style:family="paragraph"><style:paragraph-properties fo:margin-top="0.4cm" fo:margin-bottom="0.2cm" fo:line-height="100%"/></style:style>"#);
    drawing.auto.push_str(r#"<style:style style:name="PL" style:family="paragraph"><style:paragraph-properties fo:margin-top="0.3cm" fo:margin-bottom="0.1cm" fo:line-height="100%"/></style:style>"#);
    drawing.page(
        r#"<draw:rect draw:style-name="gP" draw:name="P" svg:x="1cm" svg:y="2cm" svg:width="5cm" svg:height="4cm"><text:p text:style-name="PU">upper</text:p><text:p text:style-name="PL">lower</text:p></draw:rect><draw:rect draw:style-name="gr1" draw:name="D" svg:x="1cm" svg:y="12cm" svg:width="5cm" svg:height="4cm"/>"#,
    )
}

/// A drawing of another program: three rectangles of three lines each, `A` at 100 %, `B` at 80 % and `C` at 150 %, and one with no words.
fn of_another_program() -> Drawing {
    let mut drawing = Drawing::new();
    let mut shapes = String::new();
    for (at, (name, share)) in [("A", "100%"), ("B", "80%"), ("C", "150%")].into_iter().enumerate() {
        drawing.auto.push_str(&format!(
            r##"<style:style style:name="g{name}" style:family="graphic"><style:graphic-properties draw:textarea-vertical-align="top" fo:padding-top="0cm" fo:padding-bottom="0cm" fo:padding-left="0cm" fo:padding-right="0cm"/><style:paragraph-properties fo:line-height="{share}"/><style:text-properties fo:font-family="DejaVu Sans" fo:font-size="18pt" fo:color="#000000"/></style:style>"##
        ));
        let x = 1.0 + 6.0 * f64::from(u32::try_from(at).unwrap());
        shapes.push_str(&format!(
            r#"<draw:rect draw:style-name="g{name}" draw:name="{name}" svg:x="{x}cm" svg:y="2cm" svg:width="5cm" svg:height="4cm"><text:p>{name}one</text:p><text:p>{name}two</text:p><text:p>{name}three</text:p></draw:rect>"#
        ));
    }
    shapes.push_str(r#"<draw:rect draw:style-name="gr1" draw:name="D" svg:x="1cm" svg:y="12cm" svg:width="5cm" svg:height="4cm"/>"#);
    drawing.page(&shapes)
}

/// A drawing of DiaCraft's own with one rectangle of three lines in the same letters at 100 %.
fn of_our_own() -> Session {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 4.0, 4.0);
    run(&mut s, "shape.resize", json!({ "id": id, "x": 3.0, "y": 3.0, "width": 2.0, "height": 2.0 }));
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Aone\nAtwo\nAthree" }));
    run(&mut s, "text.format", json!({ "ids": [id], "font": "DejaVu Sans", "size": 18 }));
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Para.SpLine", "formula": "-1" }));
    s
}

/// Each `<text>` of the exported page.
fn texts(dir: &Dir, s: &mut Session) -> Vec<String> {
    run(s, "file.export", json!({ "path": dir.path("page.svg") }));
    let svg = String::from_utf8(dir.read("page.svg")).unwrap();
    svg.split("<text").skip(1).map(|text| text.split_once("</text>").unwrap().0.to_owned()).collect()
}

/// The numbers of the attribute `name` of a tag.
fn numbers(tag: &str, name: &str) -> Vec<f64> {
    let value = tag.split_once(&format!(" {name}=\"")).unwrap().1.split('"').next().unwrap();
    value.split([' ', ',', '(', ')']).filter_map(|number| number.parse().ok()).collect()
}

/// How far down the page the base line of `word` is, millimetres.
fn depth(texts: &[String], word: &str) -> f64 {
    let text = texts.iter().find(|text| text.ends_with(&format!(">{word}"))).unwrap_or_else(|| panic!("no {word} in {texts:?}"));
    let (matrix, x, y) = (numbers(text, "transform"), numbers(text, "x")[0], numbers(text, "y")[0]);
    (matrix[1] * x + matrix[3] * y + matrix[5]) / 96.0 * 25.4
}

/// From the first base line of the rectangle `name` to the second, and to the third from there, millimetres.
fn pitch(texts: &[String], name: &str) -> f64 {
    let [one, two, three] = ["one", "two", "three"].map(|word| depth(texts, &format!("{name}{word}")));
    assert!((three - two - (two - one)).abs() < NEAR_MM, "{one}, {two} and {three}");
    two - one
}

#[track_caller]
fn assert_pitch(dir: &Dir, s: &mut Session, name: &str, want: f64, what: &str) {
    let got = pitch(&texts(dir, s), name);
    assert!((got - want).abs() < NEAR_MM, "{what}: {name} has {got} mm from line to line, not {want}");
}

fn measure(s: &Session) -> LineMeasure {
    s.document().unwrap().line_measure
}

/// The `SpLine` that the first page's shape `name` has of its own or by its styles, as its file says it.
fn spacing(s: &Session, name: &str) -> Option<f64> {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let at = doc.find_shape(Owner::Page(page), id_of(doc, 0, name)).unwrap();
    match doc.shape(&at).unwrap().sheet.lookup(&CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "SpLine")) {
        Lookup::Found(cell) => cell.value.as_ref().and_then(|value| value.text().parse().ok()),
        _ => None,
    }
}

/// Saves the drawing as `name` and opens the file in a session of its own.
fn saved_as(dir: &Dir, s: &mut Session, name: &str) -> (Session, Value) {
    let answer = run(s, "file.save_as", json!({ "path": dir.path(name) }));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path(name) }));
    (again, answer)
}

/// Pastes the shapes of `fragment` with the middle of them at `x` and `y`, inches.
fn paste_at(s: &mut Session, fragment: &[u8], (x, y): (f64, f64)) {
    s.receive_clipboard(ClipboardOffer::Shapes(fragment)).expect("the shapes are read");
    run(s, "edit.paste", json!({ "x": x, "y": y }));
}

/// V120 of the styles, the first drawing.
#[test]
fn a_drawing_of_another_program_keeps_its_lines_through_every_file() {
    use_bundled_fonts();
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &of_another_program());
    assert_pitch(&dir, &mut s, "A", BY_FONT, "opened");
    assert_pitch(&dir, &mut s, "B", 0.8 * BY_FONT, "opened");
    assert_pitch(&dir, &mut s, "C", 1.5 * BY_FONT, "opened");
    assert_eq!(spacing(&s, "A"), Some(-1.0));
    // (With no edit the file keeps its words of itself.)
    let before = dir.read("a.odg");
    assert_eq!(save_loose(&mut s)["edited"], false);
    let after = dir.read("a.odg");
    assert_eq!(part_bytes(&after, "content.xml"), part_bytes(&before, "content.xml"));
    assert_eq!(part_bytes(&after, PATH), None);

    let id = id_of(s.document().unwrap(), 0, "D");
    run(&mut s, "shape.move", json!({ "ids": [id], "dx": 0.5, "dy": 0.0 }));
    let drawn = texts(&dir, &mut s);
    assert_eq!(save_loose(&mut s)["edited"], true);
    let mut s = open_bytes_in(&dir, "b.odg", &dir.read("a.odg"));
    assert_eq!(texts(&dir, &mut s), drawn, "saved over the file and opened");
    let (mut own, answer) = saved_as(&dir, &mut s, "c.diacraft");
    assert_eq!(answer["format"], "1.4");
    assert_eq!(texts(&dir, &mut own), drawn, "as a .diacraft file");
    let (mut package, answer) = saved_as(&dir, &mut own, "d.vsdx");
    assert_eq!(texts(&dir, &mut package), drawn, "as a .vsdx file: {answer}");
    let (mut back, _) = saved_as(&dir, &mut package, "e.odg");
    assert_eq!(texts(&dir, &mut back), drawn, "as an .odg file again");
    assert!(String::from_utf8(part_bytes(&dir.read("e.odg"), PATH).unwrap()).unwrap().contains(r#" line-height="font""#));
    for s in [&s, &own, &package, &back] {
        assert_eq!((measure(s), spacing(s, "A")), (LineMeasure::Font, Some(-1.0)));
    }
}

/// V120 of the styles, the second drawing: what DiaCraft makes stands as it stood.
#[test]
fn a_drawing_of_our_own_keeps_its_lines_through_every_file() {
    use_bundled_fonts();
    let dir = Dir::new();
    let mut s = of_our_own();
    let drawn = texts(&dir, &mut s);
    assert!((pitch(&drawn, "A") - BY_SIZE).abs() < NEAR_MM, "{drawn:?}");
    for name in ["a.odg", "b.vsdx", "c.diacraft", "d.odg"] {
        let (mut again, answer) = saved_as(&dir, &mut s, name);
        assert_eq!(texts(&dir, &mut again), drawn, "{name}");
        assert_eq!(measure(&again), LineMeasure::Size, "{name}");
        if name.ends_with("diacraft") {
            assert_ne!(answer["format"], "1.4", "nothing new is in the file");
        }
        s = again;
    }
    // An edit saved over the file is no other drawing.
    let extra = drop_shape(&mut s, "ellipse", 8.0, 2.0);
    assert!(extra > 0);
    save_loose(&mut s);
    let mut again = open_bytes_in(&dir, "e.odg", &dir.read("d.odg"));
    assert_pitch(&dir, &mut again, "A", BY_SIZE, "saved over the file");
}

/// A `.drawio` file, whose lines are shares of the size.
#[test]
fn a_draw_io_drawing_counts_its_lines_by_the_size() {
    use_bundled_fonts();
    let dir = Dir::new();
    let xml = r#"<mxfile><diagram id="p" name="P"><mxGraphModel pageWidth="850" pageHeight="1100"><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="a" value="Aone&#10;Atwo&#10;Athree" style="fontFamily=DejaVu Sans;fontSize=24;" vertex="1" parent="1"><mxGeometry x="100" y="100" width="300" height="200" as="geometry"/></mxCell></root></mxGraphModel></diagram></mxfile>"#;
    let mut s = open_bytes_in(&dir, "a.drawio", xml.as_bytes());
    assert_eq!(measure(&s), LineMeasure::Size);
    // (24 pixels, each a hundredth of an inch, at 120 %.)
    let want = 0.24 * 1.2 * 25.4;
    assert_pitch(&dir, &mut s, "A", want, "opened");
    let drawn = texts(&dir, &mut s);
    let (mut again, _) = saved_as(&dir, &mut s, "b.odg");
    assert_eq!(texts(&dir, &mut again), drawn);
}

/// A file of DiaCraft's own that says nothing of the measure: 0.2.8 and 0.3.0 wrote such files.
#[test]
fn an_odg_with_a_document_file_that_says_nothing_of_the_lines_counts_them_by_the_size() {
    use_bundled_fonts();
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &of_another_program().file(PATH, BARE.as_bytes()));
    assert_eq!(measure(&s), LineMeasure::Size);
    assert_pitch(&dir, &mut s, "A", BY_SIZE, "opened");
}

/// The larger of the two spaces stands between the paragraphs of another program's drawing, and both of them in a drawing with DiaCraft's document file. The
/// file keeps the two as they are.
#[test]
fn two_paragraphs_of_another_program_have_the_larger_of_their_spaces_between_them() {
    use_bundled_fonts();
    let dir = Dir::new();
    let pitch = |s: &mut Session| {
        let texts = texts(&dir, s);
        depth(&texts, "lower") - depth(&texts, "upper")
    };
    let near = |got: f64, want: f64, what: &str| assert!((got - want).abs() < NEAR_MM, "{what}: {got} mm, not {want}");
    let mut ours = open_bytes_in(&dir, "ours.odg", &of_two_paragraphs().file(PATH, BARE.as_bytes()).bytes());
    near(pitch(&mut ours), BY_SIZE + 5.0, "with a document file of ours");
    let mut s = open_drawing(&dir, &of_two_paragraphs());
    near(pitch(&mut s), BY_FONT + 3.0, "opened");

    let id = id_of(s.document().unwrap(), 0, "D");
    run(&mut s, "shape.move", json!({ "ids": [id], "dx": 0.5, "dy": 0.0 }));
    save_loose(&mut s);
    let saved = dir.read("a.odg");
    let content = String::from_utf8(part_bytes(&saved, "content.xml").unwrap()).unwrap();
    for margins in [r#"fo:margin-top="0.4cm" fo:margin-bottom="0.2cm""#, r#"fo:margin-top="0.3cm" fo:margin-bottom="0.1cm""#] {
        assert!(content.contains(margins), "{margins} in {content}");
    }
    near(pitch(&mut open_bytes_in(&dir, "b.odg", &saved)), BY_FONT + 3.0, "saved over the file");
    for name in ["c.diacraft", "d.vsdx", "e.odg"] {
        let (mut again, _) = saved_as(&dir, &mut s, name);
        near(pitch(&mut again), BY_FONT + 3.0, name);
        s = again;
    }
}

#[test]
fn a_flat_drawing_counts_its_lines_by_the_font() {
    use_bundled_fonts();
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.fodg", &of_another_program().flat_bytes());
    assert_pitch(&dir, &mut s, "A", BY_FONT, "opened");
    let id = id_of(s.document().unwrap(), 0, "D");
    run(&mut s, "shape.move", json!({ "ids": [id], "dx": 0.5, "dy": 0.0 }));
    save_loose(&mut s);
    let mut again = open_bytes_in(&dir, "b.fodg", &dir.read("a.fodg"));
    assert_pitch(&dir, &mut again, "A", BY_FONT, "saved over the file");
}

/// The shapes that are pasted take the measure of the drawing they come to, both ways.
#[test]
fn a_copy_takes_the_measure_of_the_drawing_it_goes_to() {
    use_bundled_fonts();
    let dir = Dir::new();
    let mut theirs = open_drawing(&dir, &of_another_program());
    let mut ours = of_our_own();
    let id = id_of(theirs.document().unwrap(), 0, "C");
    run(&mut theirs, "edit.copy", json!({ "ids": [id] }));
    let from_theirs = fragment_of(&theirs);
    let id = ours.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    run(&mut ours, "edit.copy", json!({ "ids": [id] }));
    let from_ours = fragment_of(&ours);

    paste_at(&mut ours, &from_theirs, (8.0, 6.0));
    assert_eq!(measure(&ours), LineMeasure::Size);
    assert_pitch(&dir, &mut ours, "C", 1.5 * BY_SIZE, "pasted into our own");
    assert_pitch(&dir, &mut ours, "A", BY_SIZE, "what was there");

    let mut theirs = open_bytes_in(&dir, "b.odg", &of_another_program().bytes());
    let a = id_of(theirs.document().unwrap(), 0, "A");
    run(&mut theirs, "shape.delete", json!({ "ids": [a] }));
    paste_at(&mut theirs, &from_ours, (3.0, 4.0));
    assert_eq!(measure(&theirs), LineMeasure::Font);
    assert_pitch(&dir, &mut theirs, "A", BY_FONT, "pasted into the other program's");
    assert_pitch(&dir, &mut theirs, "C", 1.5 * BY_FONT, "what was there");
}

/// Undo over a Save As, in both kinds of drawing: the measure is the drawing's, whatever file it is in.
#[test]
fn undo_and_redo_over_a_save_as_leave_the_lines() {
    use_bundled_fonts();
    let dir = Dir::new();
    let theirs = open_drawing(&dir, &of_another_program());
    for (mut s, want, files) in [(theirs, BY_FONT, ["f.diacraft", "f.vsdx", "f.odg"]), (of_our_own(), BY_SIZE, ["s.odg", "s.vsdx", "s.diacraft"])] {
        let first = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next_back().unwrap().id;
        run(&mut s, "shape.move", json!({ "ids": [first], "dx": 0.25, "dy": 0.0 }));
        for name in files {
            run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
            for step in ["edit.undo", "edit.redo"] {
                run(&mut s, step, json!({}));
                assert_pitch(&dir, &mut s, "A", want, &format!("{step} after {name}"));
            }
            save_loose(&mut s);
            let mut again = open_bytes_in(&dir, &format!("again-{name}"), &dir.read(name));
            assert_pitch(&dir, &mut again, "A", want, &format!("{name} opened"));
        }
    }
}

/// A shape that is as high as its words needs the room that they take.
#[test]
fn a_shape_that_grows_with_its_words_is_as_high_as_the_lines_that_are_drawn() {
    use_bundled_fonts();
    let dir = Dir::new();
    let mut theirs = open_drawing(&dir, &of_another_program());
    let mut ours = of_our_own();
    let a = id_of(theirs.document().unwrap(), 0, "A");
    let own = ours.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    for (s, id, pitch) in [(&mut theirs, a, BY_FONT), (&mut ours, own, BY_SIZE)] {
        run(s, "sheet.set_cell", json!({ "id": id, "cell": "Height", "formula": "TEXTHEIGHT(TheText,Width)-TopMargin-BottomMargin" }));
        for lines in 1u8..5 {
            run(s, "shape.set_text", json!({ "id": id, "text": vec!["one"; usize::from(lines)].join("\n") }));
            let page = s.document().unwrap().pages.get(0).unwrap().id;
            let height = diacraft_engine::draw::shape_frame(s.document().unwrap(), page, id).unwrap().height * 25.4;
            assert!((height - f64::from(lines) * pitch).abs() < 2.0 * NEAR_MM, "{lines} lines: {height} mm, by {pitch}");
        }
    }
}
