//! Words that a file keeps on one line through the engine: their width is worked out when the file is opened and is no edit, a width that a person sets is told
//! from it and written, and a new shape says for itself whether its words break.

use diacraft_doc::{Cell, Shape};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::support::odg_build::{Dir, Drawing, content_of, open_drawing};
use crate::{check_session, run};

/// Words wider than the shapes of these drawings, which are 4 cm wide.
const WORDS: &str = "Alpha beta gamma delta epsilon";

/// The common styles of a file whose default keeps words on one line, as many files have them.
const NO_WRAP: &str = r#"<style:default-style style:family="graphic"><style:graphic-properties fo:wrap-option="no-wrap"/></style:default-style><style:style style:name="standard" style:family="graphic"/>"#;

/// The same with a default that says nothing of it.
const SILENT: &str = r#"<style:default-style style:family="graphic"><style:graphic-properties draw:fill="none"/></style:default-style><style:style style:name="standard" style:family="graphic"/>"#;

/// The names of the block's cells.
const BLOCK: [&str; 3] = ["TxtWidth", "TxtPinX", "TxtLocPinX"];

/// An automatic style named `name` whose graphic properties are `graphic`.
fn style(name: &str, graphic: &str) -> String {
    format!(
        r#"<style:style style:name="{name}" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties draw:auto-grow-height="false" {graphic}/></style:style>"#
    )
}

/// A custom shape of the style `style` with `text`, `y` cm down the page.
fn custom(style: &str, y: u32, text: &str) -> String {
    format!(
        r#"<draw:custom-shape draw:style-name="{style}" svg:x="2cm" svg:y="{y}cm" svg:width="4cm" svg:height="2cm"><text:p>{text}</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#
    )
}

/// Shapes of each kind whose words stay on one line: four custom shapes, a rectangle, a text box that grows, a line and a connector.
fn each_kind() -> Drawing {
    let styles = [
        style("a", ""),
        style("b", r#"draw:textarea-horizontal-align="left""#),
        style("c", r#"draw:textarea-horizontal-align="center""#),
        style("d", r#"draw:textarea-horizontal-align="right""#),
        style("e", r#"draw:auto-grow-width="true""#),
    ];
    let text = format!("<text:p>{WORDS}</text:p>");
    let shapes = [
        custom("a", 1, WORDS),
        custom("b", 4, WORDS),
        custom("c", 7, WORDS),
        custom("d", 10, WORDS),
        format!(r#"<draw:rect draw:style-name="d" svg:x="10cm" svg:y="1cm" svg:width="4cm" svg:height="2cm">{text}</draw:rect>"#),
        format!(
            r#"<draw:frame draw:style-name="e" svg:x="10cm" svg:y="4cm" svg:width="4cm" svg:height="2cm"><draw:text-box>{text}</draw:text-box></draw:frame>"#
        ),
        format!(r#"<draw:line draw:style-name="a" svg:x1="10cm" svg:y1="8cm" svg:x2="14cm" svg:y2="8cm">{text}</draw:line>"#),
        format!(
            r#"<draw:connector draw:type="line" draw:style-name="d" svg:x1="10cm" svg:y1="10cm" svg:x2="14cm" svg:y2="10cm">{text}</draw:connector>"#
        ),
    ];
    Drawing { auto: styles.concat(), ..Drawing::new() }.common(NO_WRAP).page(&shapes.concat())
}

/// A drawing of one custom shape in a file whose default keeps words on one line.
fn one() -> Drawing {
    Drawing { auto: style("a", ""), ..Drawing::new() }.common(NO_WRAP).page(&custom("a", 1, WORDS))
}

fn shapes(s: &Session) -> Vec<Shape> {
    s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| Shape::clone(shape)).collect()
}

/// The `ID` of the first page.
fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

/// What the shape's own cell `name` says and holds.
fn cell(shape: &Shape, name: &str) -> Option<(Option<String>, f64)> {
    let cell: &Cell = shape.sheet.cell(name)?;
    Some((cell.formula.text().map(str::to_owned), cell.value.as_ref().and_then(diacraft_doc::Value::number).unwrap_or(f64::NAN)))
}

fn value(shape: &Shape, name: &str) -> f64 {
    cell(shape, name).unwrap_or_else(|| panic!("no {name}")).1
}

fn block(shape: &Shape) -> [Option<(Option<String>, f64)>; 3] {
    BLOCK.map(|name| cell(shape, name))
}

/// Whether two blocks have the same formulas, and values that are as near as a file holds them.
fn near(one: &[Option<(Option<String>, f64)>; 3], other: &[Option<(Option<String>, f64)>; 3]) -> bool {
    one.iter().zip(other).all(|pair| match pair {
        (Some((a, x)), Some((b, y))) => a == b && (x - y).abs() < 1e-6,
        (one, other) => one.is_none() && other.is_none(),
    })
}

/// The block of a shape as a VSDX file holds it: whole, with the formula and the value of each pin that the shape does not state (of `docs/commands/file.md`).
fn whole_block(shape: &Shape) -> [Option<(Option<String>, f64)>; 3] {
    let half_of = |name: &str| Some((Some(format!("{name}*0.5")), value(shape, name) / 2.0));
    let [width, pin, local] = block(shape);
    [width, pin.or_else(|| half_of("Width")), local.or_else(|| half_of("TxtWidth"))]
}

/// The drawing saved as `name`, the file it wrote, and that file opened.
fn saved(dir: &Dir, s: &mut Session, name: &str) -> (Value, Vec<u8>, Session) {
    let path = dir.path(name);
    let said = run(s, "file.save_as", json!({ "path": path }));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({ "path": path }));
    check_session(&t).unwrap();
    (said, dir.read(name), t)
}

/// Whether the check of a save found the file to hold the drawing.
#[track_caller]
fn assert_whole(said: &Value) {
    assert_eq!(said["checked"]["classes"].as_array().map_or(0, Vec::len), 0, "{said}");
}

#[test]
fn odg_one_line_widths_are_worked_out_at_the_open_and_are_no_edit() {
    let dir = Dir::new();
    let drawing = each_kind();
    let mut s = open_drawing(&dir, &drawing);
    assert!(!s.is_dirty());
    let read = shapes(&s);
    let four_cm = 4.0 / 2.54;
    for (at, shape) in read.iter().enumerate() {
        assert!(value(shape, "TxtWidth") > four_cm + 0.5, "shape {at}: {:?}", block(shape));
        if at < 6 {
            assert!((value(shape, "Width") - four_cm).abs() < 1e-6, "shape {at} is no wider");
        }
    }
    // The words end at the right side of the shape, and those of the connector two centimetres right of its middle.
    for at in [3, 4] {
        assert!((value(&read[at], "TxtLocPinX") - value(&read[at], "TxtWidth")).abs() < 1e-9, "shape {at}");
        assert!((value(&read[at], "TxtPinX") - four_cm).abs() < 1e-6, "shape {at}");
    }
    assert!((value(&read[7], "TxtWidth") - value(&read[7], "TxtLocPinX") - four_cm / 2.0).abs() < 1e-6, "{:?}", block(&read[7]));
    // A save writes the bytes the file had, whether in its place or as another file, and the next one too.
    let before = dir.read("a.odg");
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("a.odg"), before);
    let (said, bytes, mut t) = saved(&dir, &mut s, "b.odg");
    assert_whole(&said);
    assert_eq!(content_of(&bytes), content_of(&before));
    assert_eq!(shapes(&t).iter().map(block).collect::<Vec<_>>(), read.iter().map(block).collect::<Vec<_>>());
    let (_, again, _) = saved(&dir, &mut t, "c.odg");
    assert_eq!(content_of(&again), content_of(&before));
}

#[test]
fn odg_one_line_width_that_a_person_sets_is_written_and_comes_back() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &one());
    let id = shapes(&s)[0].id;
    let ours = block(&shapes(&s)[0]);
    run(&mut s, "sheet.set_cells", json!({ "id": id, "writes": [{ "cell": "TxtWidth", "formula": "3 cm" }] }));
    let (said, bytes, mut t) = saved(&dir, &mut s, "b.odg");
    assert_whole(&said);
    assert!(content_of(&bytes).contains("TxtWidth"), "the width rides in DiaCraft's data");
    assert!(!content_of(&bytes).contains("wrap-option=\"wrap\""), "what the file says of the words stays as it was read");
    assert!((value(&shapes(&t)[0], "TxtWidth") - 3.0 / 2.54).abs() < 1e-9);
    // The file's own width set again leaves nothing of the block in the data.
    let formula = ours[0].as_ref().unwrap().0.clone().unwrap();
    run(&mut t, "sheet.set_cells", json!({ "id": id, "writes": [{ "cell": "TxtWidth", "formula": formula }] }));
    let (said, bytes, u) = saved(&dir, &mut t, "c.odg");
    assert_whole(&said);
    assert!(!content_of(&bytes).contains("TxtWidth"), "{}", content_of(&bytes));
    assert_eq!(block(&shapes(&u)[0]), ours);
}

#[test]
fn odg_one_line_words_typed_anew_are_as_wide_as_they_are_and_leave_no_width_in_the_file() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &one());
    let id = shapes(&s)[0].id;
    let before = value(&shapes(&s)[0], "TxtWidth");
    run(&mut s, "shape.set_text", json!({ "id": id, "text": format!("{WORDS} and a few more") }));
    let wider = value(&shapes(&s)[0], "TxtWidth");
    assert!(wider > before + 0.5, "{before} and {wider}");
    let (said, bytes, t) = saved(&dir, &mut s, "b.odg");
    assert_whole(&said);
    assert!(!content_of(&bytes).contains("TxtWidth"), "{}", content_of(&bytes));
    assert!((value(&shapes(&t)[0], "TxtWidth") - wider).abs() < 1e-6);
}

#[test]
fn odg_one_line_default_is_overruled_by_a_new_shape_whose_words_break() {
    let dir = Dir::new();
    for (common, says) in [(NO_WRAP, true), (SILENT, false)] {
        let mut s = open_drawing(&dir, &Drawing { common: common.to_owned(), ..one() });
        let points = json!([[1.0, 5.0], [2.5, 6.0]]);
        let page = page_of(&s);
        let new = run(&mut s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": points }))["id"].as_u64().unwrap();
        run(&mut s, "shape.set_text", json!({ "id": new, "text": WORDS }));
        let made = block(&shapes(&s)[1]);
        let (said, bytes, mut t) = saved(&dir, &mut s, "b.odg");
        assert_whole(&said);
        assert_eq!(content_of(&bytes).contains("fo:wrap-option=\"wrap\""), says);
        // The shape has the block it was drawn with, which is as wide as the shape and not as its words.
        let read = shapes(&t);
        assert!(near(&block(&read[1]), &made), "{:?} against {made:?}", block(&read[1]));
        assert_eq!(cell(&read[1], "TxtWidth").unwrap().0.as_deref(), Some("Width*1"));
        // Once written, the shape is one of the file: the next save leaves it as it is.
        let (_, again, _) = saved(&dir, &mut t, "c.odg");
        assert_eq!(content_of(&again), content_of(&bytes));
    }
}

#[test]
fn odg_one_line_words_of_a_new_shape_say_so_where_the_file_breaks_them() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing { common: SILENT.to_owned(), ..one() });
    let page = page_of(&s);
    let new = run(&mut s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[1.0, 5.0], [2.5, 6.0]] }))["id"].as_u64().unwrap();
    run(&mut s, "shape.set_text", json!({ "id": new, "text": WORDS }));
    run(&mut s, "sheet.set_cells", json!({ "id": new, "writes": [{ "cell": "TxtWidth", "formula": "MAX(Width,TEXTWIDTH(TheText))" }] }));
    let made = block(&shapes(&s)[1]);
    let (said, bytes, t) = saved(&dir, &mut s, "b.odg");
    assert_whole(&said);
    assert!(content_of(&bytes).contains("fo:wrap-option=\"no-wrap\""), "{}", content_of(&bytes));
    let read = block(&shapes(&t)[1]);
    assert!(near(&read, &made), "{read:?} against {made:?}");
}

#[test]
fn odg_one_line_cells_go_through_the_other_formats() {
    let dir = Dir::new();
    let s = open_drawing(&dir, &each_kind());
    let read: Vec<_> = shapes(&s).iter().map(block).collect();
    let whole: Vec<_> = shapes(&s).iter().map(whole_block).collect();
    // The drawing of an .odg that is saved as a VSDX file becomes what that file reads as, and a file saved from it afterwards holds the whole block, too.
    for (names, held) in [(&["b.diacraft"][..], &read), (&["b.vsdx", "c.diacraft"][..], &whole)] {
        let mut s = open_drawing(&dir, &each_kind());
        for name in names {
            let (_, _, t) = saved(&dir, &mut s, name);
            for (at, (shape, was)) in shapes(&t).iter().zip(held).enumerate() {
                assert!(near(&block(shape), was), "{name}, shape {at}: {:?} against {was:?}", block(shape));
            }
        }
    }
    // A flat drawing is read like a package, and saved in its place as it was.
    let path = dir.write("flat.fodg", &each_kind().flat_bytes());
    let mut flat = Session::isolated();
    run(&mut flat, "file.open", json!({ "path": path }));
    assert_eq!(shapes(&flat).iter().map(block).collect::<Vec<_>>(), read);
    let before = dir.read("flat.fodg");
    run(&mut flat, "file.save", json!({}));
    assert_eq!(dir.read("flat.fodg"), before);
}

#[test]
fn odg_one_line_words_beside_the_middle_of_a_connector_stay_there_when_it_is_routed_again() {
    for (place, formula) in [("left", "ABS(EndX-BeginX)*0.5"), ("right", "TxtWidth-ABS(EndX-BeginX)*0.5")] {
        let dir = Dir::new();
        let rect = |id: &str, x: u32| {
            format!(r#"<draw:rect xml:id="{id}" draw:id="{id}" draw:style-name="a" svg:x="{x}cm" svg:y="2cm" svg:width="2cm" svg:height="2cm"/>"#)
        };
        let connector = format!(
            r#"<draw:connector draw:type="line" draw:style-name="b" svg:x1="4cm" svg:y1="3cm" svg:x2="8cm" svg:y2="3cm" draw:start-shape="one" draw:start-glue-point="1" draw:end-shape="two" draw:end-glue-point="3"><text:p>{WORDS}</text:p></draw:connector>"#
        );
        let auto = style("a", "") + &style("b", &format!(r#"draw:textarea-horizontal-align="{place}""#));
        let page = [rect("one", 2), rect("two", 8), connector].concat();
        let mut s = open_drawing(&dir, &Drawing { auto, ..Drawing::new() }.common(NO_WRAP).page(&page));
        let moved = shapes(&s)[1].id;
        run(&mut s, "shape.move", json!({ "ids": [moved], "dx": 1.0, "dy": 0.0 }));
        let line = &shapes(&s)[2];
        let across = 4.0 / 2.54 + 1.0;
        assert!((value(line, "EndX") - value(line, "BeginX") - across).abs() < 1e-6, "{place}: the connector follows the shape");
        let (said, held) = cell(line, "TxtLocPinX").unwrap();
        assert_eq!(said.as_deref(), Some(formula), "{place}");
        let expected = if place == "left" { across / 2.0 } else { value(line, "TxtWidth") - across / 2.0 };
        assert!((held - expected).abs() < 1e-6, "{place}: {held} against {expected}");
    }
}
