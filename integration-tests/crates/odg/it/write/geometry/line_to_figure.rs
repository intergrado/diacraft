//! A line of an opened drawing that became a figure is saved as an element that holds the figure: every program draws what the session shows, and the shape keeps what it had. The drawings are written by hand
//! from the standard, and every edit is a command of the program.

use diacraft_odg::{Limits, read};

use crate::package::flat::Flat;
use crate::support::line_edits::{ENDS, Edit, NEAR, at, cells_off_the_session, drawing, edited, line, named, off_the_session};
use crate::write::plan::write_core::part;
use Edit::{Add, Bend, Close, DrawOn, Flip, Group, Move, Save, Scale, Shift, Turn, Undo, Words};

const RECT: &str = r#"<draw:rect draw:style-name="plain" draw:name="r" svg:x="3cm" svg:y="3cm" svg:width="8cm" svg:height="5cm"/>"#;

/// The corner that most cases drag the added point to, off the box of the line.
const CORNER: Edit = Move(2, 12.0, 2.0);

/// The edits of the lines that the page holds.
const EDITS: [&[Edit]; 18] = [
    &[Add],
    &[Add, CORNER],
    &[DrawOn],
    &[Add, CORNER, Close],
    &[Add, CORNER, Close, Shift],
    &[Add, CORNER, Close, Turn],
    &[Add, CORNER, Turn],
    &[Add, CORNER, Flip],
    &[Add, CORNER, Words],
    &[Add, CORNER, Group],
    &[Bend],
    &[Bend, Shift],
    &[Bend, Turn],
    &[Bend, Flip],
    &[Bend, Group],
    &[Add, CORNER, Save, Move(3, 13.0, 6.0)],
    &[Add, CORNER, Save, Close, Save, Turn],
    &[Bend, Save, Add, CORNER],
];

/// The edits that leave a line, or make one again.
const LINES: [&[Edit]; 4] = [&[Move(2, 13.0, 6.0)], &[Add, CORNER, Save, Undo(2)], &[Bend, Save, Undo(1)], &[Add, CORNER, Group, Save, Undo(3)]];

/// The lines: a plain one, one that falls to its end, one that rises, one that a transform turns, one from the right to the left, and one with an arrow, words, a title and a layer.
fn lines() -> [(&'static str, String); 7] {
    let to = |x1: &str, y1: &str, x2: &str, y2: &str| format!(r#"svg:x1="{x1}cm" svg:y1="{y1}cm" svg:x2="{x2}cm" svg:y2="{y2}cm""#);
    [
        ("plain", line("plain", ENDS, "")),
        ("rising", line("plain", &to("3", "8", "11", "3"), "")),
        ("level", line("plain", &to("3", "5.5", "11", "5.5"), "")),
        ("turned", line("plain", &format!("{} {}", to("-4", "0", "4", "0"), r#"draw:transform="rotate(-0.5585993) translate(7cm 5.5cm)""#), "")),
        ("backward", line("plain", &to("11", "8", "3", "3"), "")),
        ("arrow", line("arrow", &format!(r#"draw:layer="controls" {ENDS}"#), "<svg:title>Main belt</svg:title><svg:desc>From A to B</svg:desc>")),
        ("words", line("plain", ENDS, "<text:p>Hello there</text:p>")),
    ]
}

/// Saves the drawing after `edits` of the shape `name`, and gives the file. The outline must stand where the session has it, for a program that knows nothing of DiaCraft and for DiaCraft, which reads the cells of the session too.
fn saved(what: &str, bytes: &[u8], name: &str, edits: &[Edit]) -> Result<Vec<u8>, String> {
    let mut file = edited(bytes, name, edits);
    file.run("file.save", &serde_json::json!({})).map_err(|e| format!("{what} {edits:?}: {e}"))?;
    let (elsewhere, here) = off_the_session(&file, name);
    let (bytes, cells) = (file.bytes()?, cells_off_the_session(&file, name));
    if elsewhere > NEAR || here > NEAR || !cells.is_empty() {
        let content = if bytes.starts_with(b"PK") { part(&bytes, "content.xml") } else { String::from_utf8_lossy(&bytes).into_owned() };
        let page = content.split("<office:drawing>").nth(1).unwrap_or_default();
        return Err(format!("{what} {edits:?}: another program has it {elsewhere} cm off, and DiaCraft {here} cm, with {cells:?}: {page}"));
    }
    Ok(bytes)
}

/// The cases that fail, all of them.
fn held(found: Vec<Result<Vec<u8>, String>>) {
    let wrong: Vec<String> = found.into_iter().filter_map(Result::err).collect();
    assert!(wrong.is_empty(), "{} cases:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_line_that_became_a_figure_is_drawn_by_every_program_as_the_session_has_it() {
    let cases = lines().into_iter().flat_map(|(what, line)| {
        let bytes = drawing(&format!("{RECT}{line}")).bytes();
        EDITS.iter().map(move |edits| saved(what, &bytes, "l", edits)).collect::<Vec<_>>()
    });
    held(cases.collect());
}

#[test]
fn a_line_that_is_one_again_is_saved_as_a_line() {
    for (what, line) in lines() {
        let bytes = drawing(&format!("{RECT}{line}")).bytes();
        for edits in LINES {
            let content = part(&saved(what, &bytes, "l", edits).unwrap(), "content.xml");
            assert_eq!(content.matches("<draw:line ").count(), 1, "{what} {edits:?}: {content}");
        }
    }
}

/// An edit that is undone before the save leaves the element of the file as it was, byte for byte.
#[test]
fn an_edit_that_is_undone_before_the_save_leaves_the_element_alone() {
    let line = line("arrow", ENDS, "<text:p>Hello there</text:p>");
    let bytes = drawing(&format!("{RECT}{line}")).bytes();
    for edits in [&[Add, CORNER, Undo(2)][..], &[Bend, Undo(1)], &[Add, CORNER, Close, Turn, Undo(4)]] {
        let mut file = edited(&bytes, "l", edits);
        file.run("file.save", &serde_json::json!({})).unwrap();
        assert!(part(&file.bytes().unwrap(), "content.xml").contains(&line), "{edits:?}");
    }
}

/// A line in a group, in a flat drawing, and on a page whose paper shows it 20 times smaller.
#[test]
fn a_line_that_became_a_figure_is_saved_wherever_it_stands() {
    let of_a_group = drawing(&format!(r#"<draw:g draw:name="g">{RECT}{}</draw:g>"#, line("plain", ENDS, "")));
    let in_a_group: [&[Edit]; 6] =
        [&[Add], &[Add, CORNER], &[Bend], &[Add, CORNER, Turn], &[Add, CORNER, Save, Move(3, 13.0, 6.0)], &[Add, CORNER, Save, Undo(2)]];
    let mut found: Vec<_> = in_a_group.iter().map(|edits| saved("in a group", &of_a_group.bytes(), "l", edits)).collect();
    let flat = Flat::of(&drawing(&format!("{RECT}{}", line("arrow", ENDS, "<text:p>Hello there</text:p>")))).bytes();
    found.extend(EDITS.iter().chain(&LINES).map(|edits| saved("flat", &flat, "l", edits)));
    let plain = drawing(&format!("{RECT}{}", line("plain", ENDS, ""))).bytes();
    let scaled: [&[Edit]; 4] =
        [&[Scale, Save, Add, CORNER], &[Scale, Save, Bend], &[Scale, Add, CORNER, Close, Turn], &[Scale, Bend, Save, Add, CORNER, Save, Undo(2)]];
    found.extend(scaled.iter().map(|edits| saved("on a scaled page", &plain, "l", edits)));
    held(found);
}

/// A polyline and a path of two points are a line too: what is made of one is saved as what is made of a line, whatever its view box has room for, and is edited and saved again.
#[test]
fn a_polyline_or_a_path_of_two_points_becomes_a_figure_as_a_line_does() {
    let frame = r#"svg:x="3cm" svg:y="3cm" svg:width="8cm" svg:height="5cm" svg:viewBox="0 0 8000 5000""#;
    let of = |says: &str| drawing(&format!(r#"{RECT}<draw:{says} draw:style-name="plain" draw:name="l" {frame}/>"#)).bytes();
    let lines = [("a polyline", of(r#"polyline draw:points="0,0 8000,5000""#)), ("a path", of(r#"path svg:d="M 0 0 L 8000 5000""#))];
    let more: [&[Edit]; 3] = [&[Add, Save, CORNER], &[Shift, Save, Add, CORNER], &[Bend, Save, Move(2, 13.0, 6.0)]];
    let edits = || EDITS.iter().chain(&more).chain(&LINES);
    held(lines.iter().flat_map(|(what, bytes)| edits().map(move |edits| saved(what, bytes, "l", edits))).collect());
}

/// The figure keeps the name, the layer, the place in the drawing's order, the words, the title and the description of the line, and the look of its style.
#[test]
fn the_figure_keeps_what_the_line_had() {
    let holds = "<svg:title>Main belt</svg:title><svg:desc>From A to B</svg:desc><text:p>Hello there</text:p>";
    let last = r#"<draw:rect draw:style-name="filled" draw:name="z" svg:x="5cm" svg:y="4cm" svg:width="4cm" svg:height="3cm"/>"#;
    let bytes = drawing(&format!(r#"{RECT}{}{last}"#, line("arrow", &format!(r#"draw:layer="controls" {ENDS}"#), holds))).bytes();
    let cases: [&[Edit]; 5] =
        [&[Add, CORNER], &[Bend], &[Add, CORNER, Close], &[Add, CORNER, Save, Move(3, 13.0, 6.0)], &[Add, CORNER, Save, Undo(2)]];
    for edits in cases {
        let made = saved("a line", &bytes, "l", edits).unwrap();
        let content = part(&made, "content.xml");
        let page = content.split("<office:drawing>").nth(1).unwrap();
        let place = |name: &str| page.find(&format!(r#"draw:name="{name}""#)).unwrap_or_else(|| panic!("{edits:?}: no {name}: {page}"));
        assert!(place("r") < place("l") && place("l") < place("z"), "{edits:?}: {page}");
        for kept in [r#"draw:layer="controls""#, "<svg:title>Main belt</svg:title>", "<svg:desc>From A to B</svg:desc>", "Hello there"] {
            assert_eq!(page.matches(kept).count(), 1, "{edits:?}: {kept}: {page}");
        }
        let (was, now) = (read(&bytes, &Limits::default()).unwrap().0, read(&made, &Limits::default()).unwrap().0);
        for cell in ["LineWeight", "LineColor", "LinePattern", "EndArrow", "FillPattern"] {
            let value = |doc: &diacraft_doc::Document| named(doc, "l").sheet.cell(cell).and_then(|cell| cell.value.clone());
            assert_eq!(value(&was), value(&now), "{edits:?}: {cell}");
        }
    }
}

/// A connector that is glued to the line follows it to its new element, in the file as in the session.
#[test]
fn a_connector_glued_to_the_line_is_glued_to_the_figure() {
    let glued = concat!(
        r#"<draw:rect draw:style-name="plain" draw:name="t" xml:id="id2" draw:id="id2" svg:x="12cm" svg:y="9cm" svg:width="2cm" svg:height="2cm"/>"#,
        r#"<draw:connector draw:style-name="plain" draw:name="c" draw:type="line" svg:x1="3cm" svg:y1="3cm" svg:x2="13cm" svg:y2="9cm" draw:start-shape="id1" draw:start-glue-point="3" draw:end-shape="id2" draw:end-glue-point="0"/>"#,
    );
    let bytes = drawing(&format!("{RECT}{}{glued}", line("plain", &format!(r#"xml:id="id1" draw:id="id1" {ENDS}"#), ""))).bytes();
    for edits in [&[Add, CORNER][..], &[Bend], &[Add, CORNER, Close, Turn], &[Add, CORNER, Save, Undo(2)]] {
        let made = saved("a line", &bytes, "l", edits).unwrap();
        let content = part(&made, "content.xml");
        let tag = |name: &str| {
            let at = content.find(&format!(r#"draw:name="{name}""#)).unwrap();
            let start = content[..at].rfind('<').unwrap();
            content[start..start + content[start..].find('>').unwrap()].to_owned()
        };
        let start = tag("c").split(r#"draw:start-shape=""#).nth(1).and_then(|rest| rest.split('"').next()).map(str::to_owned);
        assert!(start.is_some_and(|id| tag("l").contains(&format!(r#"draw:id="{id}""#))), "{edits:?}: {} to {}", tag("c"), tag("l"));
        off_the_connector(&made, &bytes, edits);
    }
}

/// The glue of the connector in the file `made`: the same two rows as in the file it was opened from.
fn off_the_connector(made: &[u8], opened: &[u8], edits: &[Edit]) {
    let ends = |bytes: &[u8]| {
        let doc = read(bytes, &Limits::default()).unwrap().0;
        let connector = named(&doc, "c").id;
        let page = doc.pages.get(0).unwrap();
        let name = |id: u32| page.shapes.iter().find(|shape| shape.id == id).and_then(|shape| shape.name_u.clone());
        let mut found: Vec<_> =
            page.connects.iter().filter(|c| c.from_sheet == connector).map(|c| (c.from_cell.clone(), name(c.to_sheet), c.to_part)).collect();
        found.sort_by_key(|(cell, ..)| cell.clone());
        found
    };
    assert_eq!(ends(made), ends(opened), "{edits:?}");
}

/// A connector and a dimension line keep their elements: the program takes no point into them, and the file is as it was.
#[test]
fn a_connector_and_a_dimension_line_take_no_point() {
    let connector = format!(r#"<draw:connector draw:style-name="plain" draw:name="l" draw:type="line" {ENDS}/>"#);
    let dimension = format!(
        r#"<draw:measure draw:style-name="plain" draw:name="l" {ENDS}><text:p><text:measure text:kind="value">9.43</text:measure></text:p></draw:measure>"#
    );
    for shape in [connector, dimension] {
        let bytes = drawing(&format!("{RECT}{shape}")).bytes();
        let mut file = edited(&bytes, "l", &[]);
        let id = named(file.document().unwrap(), "l").id;
        let (x, y) = at(7.0, 5.5);
        let refused = file.run("shape.vertex_add", &serde_json::json!({ "id": id, "x": x, "y": y, "reach": 1 }));
        assert!(refused.is_err(), "{shape}: {refused:?}");
        file.run("file.save", &serde_json::json!({})).unwrap();
        assert!(part(&file.bytes().unwrap(), "content.xml").contains(&shape), "{shape}");
    }
}
