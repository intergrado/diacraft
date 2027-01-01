//! The block of a connector's label in the drawing: as wide and as high as its words on a connector that is made, so that a label has
//! one line for each line typed, and as wide as the connector on one of an older drawing.

use serde_json::{Value as Json, json};

use crate::io::line_words::{LINE, WAYS, at_of, goes_by_the_words, in_the_file, joined, joined_before, number, said, save_as, stands};
use crate::run;
use crate::support::native_common::{Dir, opened, pinned};

/// 57 letters, the blanks among them.
const LONG: &str = "Approved by the head of the department and sent to the ar";

const BY_THE_WORDS: [&str; 2] = ["TEXTWIDTH(TheText)", "TEXTHEIGHT(TheText,TxtWidth)"];

/// The sides of a block by the number of `VerticalAlign`.
const SIDES: [&str; 3] = ["top", "middle", "bottom"];

/// Two boxes with a way of about an inch between them.
const NEAR: [f64; 4] = [2.0, 5.0, 4.6, 5.0];

fn sizes(doc: &diacraft_doc::Document, id: u32) -> [String; 2] {
    ["TxtWidth", "TxtHeight"].map(|name| said(doc, id, name))
}

/// How many lines the words of the connector have in the picture of the page.
fn lines(dir: &Dir, s: &mut diacraft_engine::Session) -> usize {
    run(s, "file.export", json!({ "path": dir.path("lines.svg") }));
    String::from_utf8(dir.read("lines.svg")).unwrap().matches("<text ").count()
}

#[test]
fn a_long_label_stands_on_one_line_over_the_middle_and_breaks_where_a_person_breaks_it() {
    let dir = Dir::new();
    assert_eq!(LONG.chars().count(), 57);
    let mut s = joined(NEAR, LONG);
    let doc = s.document().unwrap();
    assert_eq!(sizes(doc, LINE), BY_THE_WORDS);
    assert!(number(doc, LINE, "TxtWidth") > 3.0 * number(doc, LINE, "Width"), "{} in of words", number(doc, LINE, "TxtWidth"));
    let ((x, y), way) = stands(doc, LINE);
    let middle = ((number(doc, LINE, "BeginX") + number(doc, LINE, "EndX")) / 2.0, number(doc, LINE, "BeginY"));
    assert!((x - middle.0).abs() < 1e-6 && (y - middle.1).abs() < 1e-6 && way.abs() < 1e-9, "at {x}, {y} and not at {middle:?}");
    assert_eq!(lines(&dir, &mut s), 1);
    run(&mut s, "shape.set_text", json!({ "id": LINE, "text": "Approved by the head\nof the department" }));
    assert_eq!(lines(&dir, &mut s), 2);
}

#[test]
fn a_word_on_a_short_way_is_not_broken() {
    let dir = Dir::new();
    let mut s = joined([2.0, 5.0, 3.8, 5.0], "Approved");
    assert!(number(s.document().unwrap(), LINE, "Width") < 0.3);
    assert_eq!(lines(&dir, &mut s), 1);
}

#[test]
fn a_connector_of_an_older_drawing_keeps_its_cells_and_its_wrap() {
    let dir = Dir::new();
    let mut s = joined_before(NEAR, LONG);
    let was = lines(&dir, &mut s);
    assert!(was > 3, "{was} lines");
    save_as(&dir, &mut s, "a.diacraft");
    let mut again = opened(&dir.path("a.diacraft"));
    run(&mut again, "shape.move", json!({ "ids": [2], "dx": 0.0, "dy": 2.0 }));
    run(&mut again, "shape.move", json!({ "ids": [2], "dx": 0.0, "dy": -2.0 }));
    run(&mut again, "shape.set_text", json!({ "id": LINE, "text": LONG.replace("sent", "gone") }));
    assert_eq!(sizes(again.document().unwrap(), LINE), ["Width*1", "Height*1"]);
    assert_eq!(lines(&dir, &mut again), was);
}

#[test]
fn a_label_at_the_top_hangs_under_its_line_and_one_at_the_bottom_stands_on_it() {
    let edits: [fn(&mut diacraft_engine::Session, u32); 2] = [
        |s, side| drop(run(s, "text.format", json!({ "ids": [LINE], "valign": SIDES[side as usize] }))),
        |s, side| drop(run(s, "sheet.set_cell", json!({ "id": LINE, "cell": "VerticalAlign", "formula": side.to_string() }))),
    ];
    for (which, edit) in edits.into_iter().enumerate() {
        for at in [WAYS[0].1, WAYS[3].1, WAYS[5].1] {
            let mut s = joined(at, "Yes");
            let line = stands(s.document().unwrap(), LINE).0;
            for (side, formula) in [(0, "TxtHeight*1"), (2, "TxtHeight*0"), (1, "TxtHeight*0.5"), (0, "TxtHeight*1")] {
                edit(&mut s, side);
                run(&mut s, "shape.move", json!({ "ids": [1, 2], "dx": 0.0, "dy": 0.0 }));
                let doc = s.document().unwrap();
                assert_eq!(said(doc, LINE, "TxtLocPinY"), formula, "way {which}, side {side}");
                let (found, high) = (stands(doc, LINE).0, number(doc, LINE, "TxtHeight"));
                let up = [-0.5, 0.0, 0.5][side as usize] * high;
                assert!(
                    (found.0 - line.0).abs() < 1e-6 && (found.1 - line.1 - up).abs() < 1e-6,
                    "way {which}, side {side}: {found:?} for a line at {line:?} and a block {high} high"
                );
            }
            // A route leaves it there.
            run(&mut s, "shape.move", json!({ "ids": [2], "dx": 0.5, "dy": 0.5 }));
            assert_eq!(said(s.document().unwrap(), LINE, "TxtLocPinY"), "TxtHeight*1");
        }
    }
}

#[test]
fn a_figure_along_a_line_that_nobody_routes_keeps_a_block_as_long_as_it_is() {
    let mut s = pinned();
    let arrow = run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "arrows", "master": "arrows.flexible", "x": 4, "y": 4 }))["id"].clone();
    let id = u32::try_from(arrow.as_u64().unwrap()).unwrap();
    let doc = s.document().unwrap();
    assert_eq!(sizes(doc, id), ["Width*1", "Height*1"]);
    assert!((number(doc, id, "TxtWidth") - number(doc, id, "Width")).abs() < 1e-9);
}

#[test]
fn each_way_to_a_connector_gives_it_a_block_as_large_as_its_words() {
    let mut s = joined(WAYS[0].1, "Yes");
    let made = run(&mut s, "connector.autoconnect", json!({ "from": 2, "direction": "right" }))["connector"].clone();
    let line = u32::try_from(made.as_u64().unwrap_or_else(|| panic!("{made}"))).unwrap();
    assert_eq!(sizes(s.document().unwrap(), line), BY_THE_WORDS, "AutoConnect");
    for (name, text) in files() {
        let dir = Dir::new();
        let s = opened(&dir.write(name, text.as_bytes()));
        let doc = s.document().unwrap();
        let lines: Vec<u32> =
            doc.first_foreground_page().unwrap().shapes.iter().map(|shape| shape.id).filter(|id| !said(doc, *id, "BeginX").is_empty()).collect();
        assert!(!lines.is_empty(), "{name}");
        for line in lines {
            assert_eq!(sizes(doc, line), BY_THE_WORDS, "{name}, connector {line}");
            let (width, height) = (number(doc, line, "TxtWidth"), number(doc, line, "TxtHeight"));
            assert!(width > 0.01 && width < 0.7 && height > 0.1 && height < 0.4, "{name}, connector {line}: a block of {width} by {height} in");
        }
    }
}

/// A drawing with a connector and its label in each format that is read.
fn files() -> [(&'static str, &'static str); 4] {
    [
        (
            "a.drawio",
            r#"<mxfile><diagram id="p" name="Page-1"><mxGraphModel page="1" pageWidth="850" pageHeight="1100"><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="a" value="A" style="html=1;" vertex="1" parent="1"><mxGeometry x="400" y="400" width="100" height="60" as="geometry"/></mxCell><mxCell id="b" value="B" style="html=1;" vertex="1" parent="1"><mxGeometry x="80" y="80" width="100" height="60" as="geometry"/></mxCell><mxCell id="e" value="Yes" style="edgeStyle=orthogonalEdgeStyle;html=1;" edge="1" parent="1" source="a" target="b"><mxGeometry relative="1" as="geometry"/></mxCell><mxCell id="f" style="html=1;" edge="1" parent="1" source="b" target="a"><mxGeometry relative="1" as="geometry"/></mxCell></root></mxGraphModel></diagram></mxfile>"#,
        ),
        ("a.mmd", "flowchart TD\n  A[One] -->|Yes| B[Two]\n  A --> C[Three]\n"),
        ("a.dot", "digraph { a -> b [label=\"Yes\"]; a -> c [label=\"left\\l\"]; }\n"),
        (
            "a.graphml",
            r#"<?xml version="1.0"?><graphml xmlns="http://graphml.graphdrawing.org/xmlns"><key id="l" for="edge" attr.name="label" attr.type="string"/><graph edgedefault="directed"><node id="a"/><node id="b"/><edge source="a" target="b"><data key="l">Yes</data></edge></graph></graphml>"#,
        ),
    ]
}

#[test]
fn a_file_for_other_programs_changes_the_turn_alone() {
    let dir = Dir::new();
    let mut s = joined(WAYS[5].1, LONG);
    let wanted = stands(s.document().unwrap(), LINE);
    save_as(&dir, &mut s, "a.vsdx");
    let file = in_the_file(&dir, "a.vsdx");
    assert_eq!(sizes(&file, LINE), BY_THE_WORDS);
    assert!(goes_by_the_words(&said(&file, LINE, "TxtWidth")) && said(&file, LINE, "TxtAngle").ends_with("deg-Angle)"));
    for name in ["a.vsdx", "a.diacraft", "a.odg"] {
        if name != "a.vsdx" {
            save_as(&dir, &mut s, name);
        }
        let mut again = opened(&dir.path(name));
        let doc = again.document().unwrap();
        let found = stands(doc, LINE);
        assert_eq!(sizes(doc, LINE), BY_THE_WORDS, "{name}");
        assert!(
            (found.0.0 - wanted.0.0).abs() < 1e-3 && (found.0.1 - wanted.0.1).abs() < 1e-3 && found.1.abs() < 1e-3,
            "{name}: {found:?} and not {wanted:?}"
        );
        // Other words in the drawing that was opened make another block.
        run(&mut again, "shape.set_text", json!({ "id": LINE, "text": "Yes" }));
        assert!(number(again.document().unwrap(), LINE, "TxtWidth") < 0.6, "{name}: {}", number(again.document().unwrap(), LINE, "TxtWidth"));
    }
}

#[test]
fn a_connector_with_no_words_has_the_same_block_and_undo_takes_it_away_whole() {
    let mut s = pinned();
    let line = run(&mut s, "connector.add", json!({ "page": 1, "from": { "x": 2, "y": 2 }, "to": { "x": 5, "y": 4 } }))["id"].clone();
    let id = u32::try_from(line.as_u64().unwrap()).unwrap();
    let doc = s.document().unwrap();
    assert_eq!(sizes(doc, id), BY_THE_WORDS);
    let at = at_of(doc, 1, id);
    assert!(doc.shape(&at).is_some());
    let _: Json = run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document().unwrap().page(1).unwrap().shapes.len(), 0);
}
