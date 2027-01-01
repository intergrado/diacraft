//! What a VSDX file holds in the block of a connector's label, and that the drawing has none of it.

use diacraft_doc::Resolver;
use serde_json::json;

use super::*;
use crate::support::native_common::opened;

#[test]
fn every_way_and_style_has_the_three_formulas_and_the_picture_it_had() {
    let dir = Dir::new();
    for style in STYLES {
        for (way, at) in WAYS {
            let mut s = joined_before(at, "Yes");
            run(&mut s, "connector.style", json!({ "ids": [LINE], "style": style }));
            let (before, was) = (picture(&dir, &mut s), s.document().unwrap().clone());
            save_as(&dir, &mut s, "a.vsdx");
            let file = in_the_file(&dir, "a.vsdx");
            let width = said(&file, LINE, "TxtWidth");
            assert!(goes_by_the_words(&width), "{style}, {way}: the width is {width}");
            assert_eq!(said(&file, LINE, "TxtHeight"), "TEXTHEIGHT(TheText,TxtWidth)", "{style}, {way}");
            assert_eq!(said(&file, LINE, "TxtAngle"), UPRIGHT, "{style}, {way}");
            assert_eq!((said(&file, LINE, "TxtLocPinX"), said(&file, LINE, "TxtLocPinY")), ("TxtWidth*0.5".into(), "TxtHeight*0.5".into()));
            assert!((number(&file, LINE, "TxtLocPinX") - number(&file, LINE, "TxtWidth") / 2.0).abs() < 1e-9, "{style}, {way}");
            assert_stands(&format!("{style}, {way}, in the file"), stands(&file, LINE), stands(&was, LINE));
            let mut again = opened(&dir.path("a.vsdx"));
            for (doc, which) in [(s.document().unwrap(), "saved"), (again.document().unwrap(), "opened")] {
                assert_eq!(
                    (said(doc, LINE, "TxtWidth"), said(doc, LINE, "TxtHeight")),
                    ("Width*1".into(), "Height*1".into()),
                    "{style}, {way}, {which}"
                );
                assert!(!said(doc, LINE, "TxtAngle").contains("Angle") && !has_a_row(doc, 1, LINE), "{style}, {way}, {which}");
            }
            assert_eq!(picture(&dir, &mut s), before, "{style}, {way}: the picture after the save");
            assert_eq!(picture(&dir, &mut again), before, "{style}, {way}: the picture of the file");
        }
    }
}

#[test]
fn a_label_that_wraps_goes_on_wrapping_at_the_same_width() {
    let dir = Dir::new();
    let mut s = joined_before([2.0, 5.0, 5.2, 5.0], "Approved by the head of the department");
    let wide = number(s.document().unwrap(), LINE, "Width");
    save_as(&dir, &mut s, "a.vsdx");
    let file = in_the_file(&dir, "a.vsdx");
    let most = wraps_at(&said(&file, LINE, "TxtWidth")).unwrap();
    assert!((most - wide).abs() < 1e-8 && (number(&file, LINE, "TxtWidth") - wide).abs() < 1e-8, "wraps at {most} and not at {wide}");
    assert!(number(&file, LINE, "TxtHeight") > 0.4, "the block is as high as its lines: {}", number(&file, LINE, "TxtHeight"));
}

#[test]
fn a_block_is_never_narrower_than_the_longest_word() {
    let dir = Dir::new();
    let mut s = joined_before([2.0, 5.0, 3.8, 5.0], "Approved now");
    let wide = number(s.document().unwrap(), LINE, "Width");
    save_as(&dir, &mut s, "a.vsdx");
    let file = in_the_file(&dir, "a.vsdx");
    let most = wraps_at(&said(&file, LINE, "TxtWidth")).unwrap();
    assert!(wide < 0.3 && most > 0.5 && most < 1.1, "a way of {wide} in and a word in a block of {most} in");
}

#[test]
fn a_connector_with_no_words_is_ready_for_words_typed_elsewhere() {
    let dir = Dir::new();
    let mut s = joined_before(WAYS[5].1, "");
    save_as(&dir, &mut s, "a.vsdx");
    let file = in_the_file(&dir, "a.vsdx");
    let says = ["TxtWidth", "TxtHeight", "TxtAngle"].map(|name| said(&file, LINE, name));
    assert_eq!(says, ["TEXTWIDTH(TheText)", "TEXTHEIGHT(TheText,TxtWidth)", UPRIGHT]);
    let again = opened(&dir.path("a.vsdx"));
    assert!(!has_a_row(again.document().unwrap(), 1, LINE));
}

#[test]
fn a_label_at_a_side_keeps_the_size_of_its_block_as_a_number() {
    let dir = Dir::new();
    for (cell, side, name, line) in [
        ("Paragraph.HorzAlign", "0", "TxtWidth", "Width"),
        ("Paragraph.HorzAlign", "2", "TxtWidth", "Width"),
        ("VerticalAlign", "0", "TxtHeight", "Height"),
    ] {
        let mut s = joined_before(WAYS[5].1, "Yes");
        run(&mut s, "sheet.set_cell", json!({ "id": LINE, "cell": cell, "formula": side }));
        let (before, size) = (picture(&dir, &mut s), number(s.document().unwrap(), LINE, line));
        save_as(&dir, &mut s, "a.vsdx");
        let file = in_the_file(&dir, "a.vsdx");
        assert!(said(&file, LINE, name).parse::<f64>().is_ok_and(|n| (n - size).abs() < 1e-9), "{cell} {side}: {}", said(&file, LINE, name));
        let mut again = opened(&dir.path("a.vsdx"));
        assert_eq!(said(again.document().unwrap(), LINE, name), format!("{line}*1"), "{cell} {side}");
        assert_eq!(picture(&dir, &mut again), before, "{cell} {side}");
    }
}

#[test]
fn the_block_of_a_connector_of_a_master_goes_by_its_words_in_the_file_as_the_masters_does() {
    let dir = Dir::new();
    for (stencil, master) in [("connectors", "connectors.dynamic-connector"), ("bpmn", "bpmn.sequence-flow"), ("uml-class", "uml-class.association")]
    {
        let mut s = joined(WAYS[5].1, "");
        let ends = json!({ "page": 1, "stencil": stencil, "master": master, "from": { "id": 1 }, "to": { "id": 2 } });
        let line = u32::try_from(run(&mut s, "connector.add", ends)["id"].as_u64().unwrap()).unwrap();
        run(&mut s, "shape.set_text", json!({ "id": line, "text": "Yes" }));
        let (before, was) = (picture(&dir, &mut s), s.document().unwrap().clone());
        save_as(&dir, &mut s, "a.vsdx");
        let file = in_the_file(&dir, "a.vsdx");
        let width = inherited(&file, line, "TxtWidth");
        // The masters' block is no narrower than a few letters.
        let words = width.strip_prefix("MAX(").and_then(|rest| rest.strip_suffix(",5*Char.Size)")).unwrap_or(&width);
        assert!(goes_by_the_words(words), "{master}: {width}");
        assert_eq!(inherited(&file, line, "TxtHeight"), "TEXTHEIGHT(TheText,TxtWidth)", "{master}");
        assert_stands(master, stands(&file, line), stands(&was, line));
        let mut again = opened(&dir.path("a.vsdx"));
        assert!(!has_a_row(again.document().unwrap(), 1, line), "{master}");
        assert_eq!(picture(&dir, &mut again), before, "{master}");
    }
}

/// The formula of the cell `name` of the connector `id`, its own or its master's.
fn inherited(doc: &Document, id: u32, name: &str) -> String {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let resolver = Resolver::new(doc);
    let cell = resolver.resolve(&SheetRef::Shape(at), &CellAddr::direct(name)).and_then(|found| found.formula.cell);
    cell.and_then(|cell| cell.formula.text()).unwrap_or_default().to_owned()
}
