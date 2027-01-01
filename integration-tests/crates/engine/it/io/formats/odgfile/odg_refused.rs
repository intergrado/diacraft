//! What the `.odg` writer does not write, as the engine's save shows it: each change is a refused save in words a person can act on, nothing is
//! written and the session is as it was; and a carriage return is never put into the model by a command, and saved as a line break when it came another way.
//! What no attribute of the file can say is not among them: DiaCraft's extension carries it, and the save is made and reads back.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Connect, Connects, Text, TextPart, Value as CellValue};
use diacraft_engine::{EngineError, Session};
use diacraft_odg::Say;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::{four, refused, text};
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, id_of, open_bytes_in, open_drawing, rect};
use crate::{run, snapshot};

/// The way out of a refusal that a change of the person's own made.
const UNDO: &str = "Undo the change (edit.undo) to save";

/// A refusal a person can reach: what makes the drawing, what the person does, the kind, the way out, and the command that takes the change back.
struct Reached {
    what: &'static str,
    open: fn(&Dir) -> Session,
    change: fn(&mut Session),
    say: Say,
    way_out: &'static str,
    back: &'static str,
}

/// Puts a cell into the shape `name`'s own sheet directly in the model, as a command that wrote it would have.
fn put_cell(s: &mut Session, name: &str, cell_name: &str, cell: Cell) {
    s.edit("Test edit", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|x| x.name_u.as_deref() == Some(name)).unwrap();
        let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(cell_name), cell);
        Ok(())
    })
    .unwrap();
}

/// Changes the type of a row of the first `Geometry` section of the shape `name`.
fn set_row_type(s: &mut Session, name: &str, row: usize, kind: &str) {
    s.edit("Test edit", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|x| x.name_u.as_deref() == Some(name)).unwrap();
        let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        let section = Arc::make_mut(Arc::make_mut(&mut shape.sheet).sections.iter_mut().find(|x| x.name.as_str() == "Geometry").unwrap());
        Arc::make_mut(section.rows.get_mut(row).unwrap()).row_type = Some(Arc::from(kind));
        Ok(())
    })
    .unwrap();
}

/// Sets the text of the shape `name` to exactly `text`, whatever a command would have let in.
fn inject_text(s: &mut Session, name: &str, text: &str) {
    s.edit("Test edit", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|x| x.name_u.as_deref() == Some(name)).unwrap();
        Arc::make_mut(page.shapes.get_mut(at).unwrap()).text =
            Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Default::default() }));
        Ok(())
    })
    .unwrap();
}

/// Each change the writer does not write (part 1's refusals) ends the save as a refusal in words a person can act on, with nothing written and the session as it
/// was. The person who takes the change back (the undo of a command) can save again.
#[test]
fn each_change_the_writer_does_not_write_is_refused_in_its_words_and_nothing_changes() {
    type Setup = Box<dyn Fn(&mut Session)>;
    let cases: Vec<(&str, Drawing, Setup, Say)> = vec![
        ("an arc in an outline", four(), Box::new(|s| set_row_type(s, "A", 2, "ArcTo")), Say::OutlineRows),
        ("a NURBS in an outline", four(), Box::new(|s| set_row_type(s, "A", 3, "NURBSTo")), Say::OutlineRows),
    ];
    for (case, drawing, setup, say) in cases {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing);
        setup(&mut s);
        let (file, held) = (dir.read("a.odg"), snapshot(&s));
        let said = refused(&mut s);
        assert!(said.contains(&format!("the drawing could not be saved: {}. It is shape ", say.words())), "{case}: {said}");
        assert_eq!(dir.read("a.odg"), file, "{case}: nothing was written");
        assert_eq!(snapshot(&s), held, "{case}: the session is as it was");
        assert!(s.is_dirty(), "{case}: and still has the change");
        assert_eq!(dir.files(), ["a.odg"], "{case}: no file was left beside it");
    }
}

/// A form control, which holds no words and which no program draws mirrored.
fn form_control() -> Drawing {
    Drawing::new().page(r#"<draw:control draw:name="P" draw:control="c1" svg:x="2cm" svg:y="3cm" svg:width="4cm" svg:height="3cm"/>"#)
}

/// A rectangle and a dimension line of the file that is glued to nothing.
fn dimension_and_rectangle() -> Drawing {
    let line = r#"<draw:measure draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="l" svg:x1="6cm" svg:y1="4cm" svg:x2="9cm" svg:y2="4cm"><text:p/></draw:measure>"#;
    Drawing::new().page(&format!("{}{line}", rect("A", (2.0, 3.0, 4.0, 2.0), "a")))
}

/// A polygon that a connector is glued to at one of its standard points.
fn glued_polygon() -> Drawing {
    Drawing::new().page(
        r#"<draw:polygon draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="T" xml:id="T" draw:id="T" svg:width="3cm" svg:height="1.5cm" svg:x="5cm" svg:y="5cm" svg:viewBox="0 0 3000 1500" draw:points="0,0 0,1500 3000,1500"><text:p/></draw:polygon><draw:connector draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="C" draw:type="line" svg:x1="1cm" svg:y1="1cm" svg:x2="1cm" svg:y2="1cm" draw:end-shape="T" draw:end-glue-point="1"><text:p/></draw:connector>"#,
    )
}

/// The `ID` of the shape the file names `name`.
fn shape_named(s: &Session, name: &str) -> u32 {
    id_of(s.document().unwrap(), 0, name)
}

/// Glues the end of the dimension line `l` to the whole of the rectangle `A` in the model, as the pointer does when it drops an end on a shape.
fn glue_the_dimension(s: &mut Session) {
    let (line, a) = (shape_named(s, "l"), shape_named(s, "A"));
    s.edit("Test edit", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let mut rows: Vec<Connect> = page.connects.iter().cloned().collect();
        rows.push(Connect {
            from_sheet: line,
            from_cell: Some("EndX".into()),
            from_part: Some(12),
            to_sheet: a,
            to_cell: Some("PinX".into()),
            to_part: Some(3),
            ..Connect::default()
        });
        page.connects = Connects::from_vec(rows);
        Ok(())
    })
    .unwrap();
}

/// The refusals a person can reach by what they do to a drawing of an `.odg`.
fn reached() -> Vec<Reached> {
    let case = |what, open: fn(&Dir) -> Session, change: fn(&mut Session), say| Reached { what, open, change, say, way_out: UNDO, back: "edit.undo" };
    vec![
        case(
            "words on a form control",
            |dir| open_drawing(dir, &form_control()),
            |s| {
                let id = shape_named(s, "P");
                run(s, "shape.set_text", json!({ "id": id, "text": "Ab" }));
            },
            Say::TextPlace,
        ),
        case(
            "a form control flipped",
            |dir| open_drawing(dir, &form_control()),
            |s| {
                let id = shape_named(s, "P");
                run(s, "shape.flip", json!({ "ids": [id], "axis": "horizontal" }));
            },
            Say::Mirror,
        ),
        case("a dimension line glued to a shape", |dir| open_drawing(dir, &dimension_and_rectangle()), glue_the_dimension, Say::GlueLine),
        case(
            "a shape turned that a connector is glued to",
            |dir| open_drawing(dir, &glued_polygon()),
            |s| {
                let id = shape_named(s, "T");
                run(s, "shape.rotate", json!({ "ids": [id], "angle": 30 }));
            },
            Say::GlueTurn,
        ),
        case(
            "a page renamed in a flat file",
            |dir| open_bytes_in(dir, "a.fodg", &four().flat_bytes()),
            |s| {
                let id = s.document().unwrap().pages.get(0).unwrap().id;
                run(s, "page.rename", json!({ "id": id, "name": "Plan" }));
            },
            Say::Flat,
        ),
        case(
            "two pages of one name",
            |dir| open_drawing(dir, &four()),
            |s| {
                s.edit("a name another program gave", |doc| {
                    doc.add_page(Some("page1")).map(|_| ()).map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
                })
                .unwrap();
            },
            Say::PageName,
        ),
        Reached {
            way_out: "Redo the change you took back (edit.redo) to save",
            ..case(
                "a style sheet taken back",
                |dir| {
                    let heavy = r##"<style:style style:name="Heavy" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#336699"/></style:style>"##;
                    open_drawing(dir, &four().common(heavy))
                },
                |s| {
                    s.edit("Test setup: a style sheet taken back", |doc| {
                        let kept: Vec<_> = doc.styles.iter().filter(|x| x.id == 0).cloned().collect();
                        doc.styles = diacraft_doc::SharedVec::from_vec(kept);
                        Ok(())
                    })
                    .unwrap();
                },
                Say::Style,
            )
        },
        case("an arc in an outline", |dir| open_drawing(dir, &four()), |s| set_row_type(s, "A", 2, "ArcTo"), Say::OutlineRows),
    ]
}

/// Each refusal a person can reach says what they did in words, and the way out, in a message that the window shows whole enough; taking the change back saves.
#[test]
fn each_refusal_a_person_can_reach_says_what_to_do_in_words_that_fit_the_window() {
    for Reached { what, open, change, say, way_out, back } in reached() {
        let dir = Dir::new();
        let mut s = open(&dir);
        change(&mut s);
        let said = refused(&mut s);
        assert!(said.starts_with(&format!("the drawing could not be saved: {}", say.words())), "{what}: {said}");
        assert!(said.contains(way_out) && !said.contains("does not yet write") && !said.contains('`'), "{what}: {said}");
        assert!(said.chars().count() < 600, "{what}: {} characters: {said}", said.chars().count());
        let shown: String = said.chars().take(400).collect();
        assert!(shown.contains("as a .diacraft file"), "{what}: the window shows the way out: {said}");
        run(&mut s, back, json!({}));
        let saved = s.execute("file.save", &json!({}));
        assert!(saved.is_ok(), "{what}: the change taken back, the drawing saves: {saved:?}");
    }
}

/// The formula and the value of a cell of the shape `name` on the first page, as text.
fn cell_text(s: &Session, name: &str, cell: &str) -> Option<(Option<String>, Option<String>)> {
    let doc = s.document()?;
    let shape = doc.pages.get(0)?.shapes.iter().find(|x| x.name_u.as_deref() == Some(name))?;
    let c = shape.sheet.cell(cell)?;
    Some((c.formula.text().map(str::to_owned), c.value.as_ref().map(|v| v.text().to_owned())))
}

/// A dash, a gradient, a hatch and a formula in a style cell are what no attribute of the file says: the style's own attributes keep what they
/// say, DiaCraft's extension carries the cell, and the save is made, reads back as the model holds it, and saves again as no edit.
#[test]
fn a_change_no_attribute_of_the_file_can_say_is_carried_by_the_extension_saved_and_read_back() {
    type Setup = Box<dyn Fn(&mut Session)>;
    let a = |s: &Session| id_of(s.document().unwrap(), 0, "A");
    let gradient = |s: &mut Session| put_cell(s, "A", "FillGradientEnabled", Cell::constant(CellValue::from_text("1")));
    let hatch = |s: &mut Session| put_cell(s, "A", "FillPattern", Cell::constant(CellValue::from_text("5")));
    let formula = |s: &mut Session| put_cell(s, "A", "LineWeight", Cell::with_formula("0.1+0.1", Some(CellValue::from_text("0.2"))));
    // What each case is called, how it is made, the cell the file must hold, and its formula and value.
    type Case<'a> = (&'a str, Setup, &'a str, (Option<&'a str>, Option<&'a str>));
    let cases: Vec<Case<'_>> = vec![
        ("a dashed line", Box::new(move |s| drop(run(s, "shape.format", json!({ "ids": [a(s)], "pattern": 3 })))), "LinePattern", (None, Some("3"))),
        ("a gradient", Box::new(gradient), "FillGradientEnabled", (None, Some("1"))),
        ("a hatch", Box::new(hatch), "FillPattern", (None, Some("5"))),
        ("a formula in a style cell", Box::new(formula), "LineWeight", (Some("0.1+0.1"), Some("0.2"))),
    ];
    for (case, setup, cell, (formula, value)) in cases {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &four());
        setup(&mut s);
        let saved = crate::io::formats::odgfile::odg_file::save(&mut s);
        assert_eq!(saved["edited"], true, "{case}: {saved}");
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": dir.path("a.odg") }));
        let (f, v) = cell_text(&again, "A", cell).unwrap_or_else(|| panic!("{case}: the file has no {cell}"));
        assert_eq!((f.as_deref(), v.as_deref()), (formula, value), "{case}: what the file says of {cell}");
        crate::io::formats::odgfile::odg_file::assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

/// A new shape on a page whose shapes carry `draw:z-index` is saved with the attribute, reads back, and saves again as no edit.
#[test]
fn a_new_shape_on_a_page_whose_shapes_carry_z_index_is_saved_with_the_attribute() {
    let dir = Dir::new();
    let page = Drawing::new().page(
        &[rect("A", (2.0, 3.0, 4.0, 2.0), "hello"), rect("B", (12.0, 3.0, 4.0, 2.0), "")]
            .concat()
            .replace(" draw:name=\"A\"", " draw:z-index=\"1\" draw:name=\"A\"")
            .replace(" draw:name=\"B\"", " draw:z-index=\"2\" draw:name=\"B\""),
    );
    let mut s = open_drawing(&dir, &page);
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 4.0, "y": 2.0 }));
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["edited"], true, "{saved}");
    let content = crate::support::odg_build::content_of(&dir.read("a.odg"));
    assert!(content.matches("draw:z-index=").count() == 3, "the two of the file and the new shape's: {content}");
    crate::io::formats::odgfile::odg_file::assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    assert_eq!(run(&mut s, "file.save", json!({}))["edited"], false);
}

/// A command that was refused by the writer is undone, and the drawing saves: the refusal leaves the way back.
#[test]
fn a_refused_command_is_undone_and_the_drawing_saves_again() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    // (An arc in an outline: a dash is carried by the extension, so the refusal left is the arc.)
    set_row_type(&mut s, "A", 2, "ArcTo");
    let said = refused(&mut s);
    assert!(said.contains(Say::OutlineRows.words()), "{said}");
    run(&mut s, "edit.undo", json!({}));
    assert!(!s.is_dirty(), "the drawing is the one the file holds again");
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["edited"], false);
}

/// A connector the file holds, glued to a shape the file does not hold, after an undo put a shape back after a save that deleted it, with
/// the glue of a connector of the file: **the save writes the shape and the glue**, and the file
/// reads back with the connector glued to the shape again.
#[test]
fn a_connector_of_the_file_glued_to_a_shape_the_file_does_not_hold_is_saved_with_its_glue() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let made = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 4.0, "y": 2.0 }));
    let a = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "file.save", json!({}));
    run(&mut s, "connector.add", json!({ "from": { "id": made["id"] }, "to": { "id": a } }));
    assert_eq!(run(&mut s, "file.save", json!({}))["edited"], true);
    run(&mut s, "shape.delete", json!({ "ids": [made["id"]] }));
    assert_eq!(run(&mut s, "file.save", json!({}))["edited"], true);
    // The delete is taken back: the shape is not in the file, and the connector that is has its glue to it again.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(run(&mut s, "file.save", json!({}))["edited"], true, "the shape and the glue are written");
    crate::io::formats::odgfile::odg_file::assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    // Taking back the connector too leaves a shape and nothing glued: it saves, and reads back as it is.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(run(&mut s, "file.save", json!({}))["edited"], true);
    crate::io::formats::odgfile::odg_file::assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
}

/// A carriage return is not put into the model by any command that takes text: a new line is a line feed.
#[test]
fn the_text_commands_never_put_a_carriage_return_into_the_model() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let a = id_of(s.document().unwrap(), 0, "A");
    let before = snapshot(&s);
    let tries: Vec<(&str, Value)> = vec![
        ("shape.set_text", json!({ "id": a, "text": "one\r\ntwo" })),
        ("shape.set_text", json!({ "id": a, "text": "x\ry", "start": 1, "end": 2 })),
        ("shape.set_text", json!({ "id": a, "text": "\r", "start": 0, "end": 0 })),
        ("text.box", json!({ "page": 0, "x": 4.0, "y": 2.0, "text": "q\rr" })),
    ];
    for (command, params) in tries {
        let e = s.execute(command, &params).unwrap_err();
        assert!(matches!(&e, EngineError::BadParams { .. }) && e.to_string().contains("control characters"), "{command} {params}: {e:?}");
        assert_eq!(snapshot(&s), before, "{command}: the model is as it was");
    }
    // A line feed is what a new line is, and the text with one is the text.
    run(&mut s, "shape.set_text", json!({ "id": a, "text": "one\ntwo" }));
    assert_eq!(text(&s, 0, "A"), "one\ntwo");
}

/// A carriage return that arrived some other way than a command (a file of another format, a model built by other code) is saved as the line break it shows, in a shape of the file and in a new one.
#[test]
fn a_carriage_return_in_the_model_is_saved_as_a_line_break() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    inject_text(&mut s, "B", "line one\rline two");
    let made = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 0, "x": 4.0, "y": 2.0 }));
    let name = made["name"].as_str().unwrap().to_owned();
    inject_text(&mut s, &name, "a\r\nb");
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    let content = crate::support::odg_build::content_of(&dir.read("a.odg"));
    for paragraphs in [">a</text:span></text:p>", ">b</text:span></text:p>", ">line one</text:p>", ">line two</text:p>"] {
        assert!(content.contains(paragraphs), "{paragraphs}: {content}");
    }
    let mut back = opened(&dir.path("a.odg"));
    assert_eq!((text(&back, 0, "B"), text(&back, 0, &name)), ("line one\nline two".to_owned(), "a\r\nb".to_owned()));
    // The words of the new shape are edited after that, and saved.
    let id = id_of(back.document().unwrap(), 0, &name);
    run(&mut back, "shape.set_text", json!({ "id": id, "text": "c", "start": 4, "end": 4 }));
    let said = run(&mut back, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    assert_eq!(text(&opened(&dir.path("a.odg")), 0, &name).replace("\r\n", "\n"), "a\nbc");
}
