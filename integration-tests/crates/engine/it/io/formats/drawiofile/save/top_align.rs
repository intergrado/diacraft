//! The margins of labels aligned to the top when a drawing is saved as draw.io.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::io::formats::drawiofile::drawio_library::{file_of, lab, number};
use crate::io::formats::drawiofile::drawio_save_labels::saying;
use crate::io::formats::drawiofile::drawio_save_shapes::{attr, key_of, reopen, save, style_of};
use crate::{blank_session, run};

fn id_of(answer: Json) -> u32 {
    u32::try_from(answer["id"].as_u64().expect("an id")).expect("an id")
}

fn value_of(xml: &str, id: &str, key: &str) -> f64 {
    key_of(xml, id, key).unwrap_or_else(|| panic!("no {key} for {id}: {}", style_of(xml, id))).parse().expect("a number")
}

fn close(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 0.011, "{what}: {got} is not {want}");
}

/// A draw.io file of the boxes and connectors that carry a top margin.
fn top_file() -> Vec<u8> {
    let cells = [
        lab("b0", "rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;", "b0", 20.0, 20.0, 100.0, 60.0),
        lab("b1", "rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;spacing=0;", "b1", 140.0, 20.0, 100.0, 60.0),
        lab("b2", "rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;spacing=10;", "b2", 260.0, 20.0, 100.0, 60.0),
        lab("b3", "rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;spacingTop=8;spacingBottom=3;", "b3", 380.0, 20.0, 100.0, 60.0),
        lab("b4", "rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;spacingTop=-20;", "b4", 500.0, 20.0, 100.0, 60.0),
        lab("b5", "rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;overflow=fill;spacing=10;spacingTop=8;spacingLeft=4;", "b5", 20.0, 120.0, 100.0, 60.0),
        lab("b6", "rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;overflow=width;", "b6", 140.0, 120.0, 100.0, 60.0),
        lab("b7", "rounded=0;whiteSpace=wrap;html=1;verticalLabelPosition=bottom;verticalAlign=top;", "b7", 260.0, 120.0, 100.0, 60.0),
        r#"<mxCell id="p" value="" style="" vertex="1" parent="1"><mxGeometry x="400" y="120" width="60" height="40" as="geometry"/></mxCell>"#.to_owned(),
        r#"<mxCell id="q" value="" style="" vertex="1" parent="1"><mxGeometry x="600" y="120" width="60" height="40" as="geometry"/></mxCell>"#.to_owned(),
        r#"<mxCell id="e" value="edge" style="edgeStyle=none;html=1;endArrow=none;verticalAlign=top;" edge="1" parent="1" source="p" target="q"><mxGeometry relative="1" as="geometry"/></mxCell>"#.to_owned(),
        r#"<mxCell id="f" value="main" style="edgeStyle=none;html=1;endArrow=none;" edge="1" parent="1"><mxGeometry relative="1" as="geometry"><mxPoint x="100" y="400" as="sourcePoint"/><mxPoint x="300" y="400" as="targetPoint"/></mxGeometry></mxCell>"#.to_owned(),
        r#"<mxCell id="tied" value="tied" style="edgeLabel;html=1;align=center;resizable=0;points=[];" vertex="1" connectable="0" parent="f"><mxGeometry x="0.5" y="10" relative="1" as="geometry"/></mxCell>"#.to_owned(),
    ]
    .concat();
    file_of(&cells)
}

#[test]
fn saved_top_labels_keep_their_spacing_and_a_second_save_its_bytes() {
    let doc = reopen(&String::from_utf8(top_file()).expect("UTF-8"));
    let (first, _) = save(&doc);
    let expected = [
        ("b0", "2", "2", "2", "2"),
        ("b1", "0", "0", "0", "0"),
        ("b2", "10", "10", "10", "10"),
        ("b3", "2", "2", "10", "5"),
        ("b4", "2", "2", "-18", "2"),
        ("b5", "0", "0", "-5", "0"),
        ("b6", "0", "0", "-5", "0"),
        ("b7", "2", "2", "2", "2"),
        ("edge", "2", "2", "2", "2"),
        ("tied", "2", "2", "2", "2"),
    ];
    for (text, left, right, top, bottom) in expected {
        let shape = saying(&doc, text);
        let id = format!("s{}", shape.id);
        let style = style_of(&first, &id);
        assert_eq!(key_of(&first, &id, "spacing").as_deref(), Some("0"), "{text}: {style}");
        assert_eq!(key_of(&first, &id, "spacingLeft").as_deref(), Some(left), "{text}: {style}");
        assert_eq!(key_of(&first, &id, "spacingRight").as_deref(), Some(right), "{text}: {style}");
        assert_eq!(key_of(&first, &id, "spacingTop").as_deref(), Some(top), "{text}: {style}");
        assert_eq!(key_of(&first, &id, "spacingBottom").as_deref(), Some(bottom), "{text}: {style}");
    }
    for text in ["b5", "b6"] {
        let id = format!("s{}", saying(&doc, text).id);
        assert_eq!(key_of(&first, &id, "overflow"), None, "{text}: overflow is not written");
    }
    let tied = saying(&doc, "tied");
    assert_eq!(key_of(&first, &format!("s{}", tied.id), "verticalAlign").as_deref(), Some("top"), "the edgeLabel style brings top");
    let back = reopen(&first);
    for text in ["b5", "b6"] {
        let shape = saying(&back, text);
        for cell in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
            close(number(&shape, cell) * 100.0, 0.0, &format!("{text} {cell}"));
        }
    }
    let (second, _) = save(&back);
    assert_eq!(second, first, "a second save with no edit has the bytes of the first");
}

#[test]
fn a_save_after_an_edit_of_the_words_keeps_the_top_spacing_as_it_was() {
    let cells = [
        lab("b0", "rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;", "EH", 20.0, 20.0, 100.0, 60.0),
        lab("b1", "rounded=0;whiteSpace=wrap;html=1;verticalAlign=top;spacing=0;spacingTop=8;spacingBottom=3;", "XY", 140.0, 20.0, 100.0, 60.0),
    ]
    .concat();
    let (mut s, _dir) = crate::io::formats::drawiofile::drawio_save_labels::open(&file_of(&cells));
    let doc = s.document().expect("a drawing");
    let first = saying(doc, "EH").id;
    let second = saying(doc, "XY").id;
    run(&mut s, "shape.set_text", json!({"id": first, "text": "EZ"}));
    run(&mut s, "shape.set_text", json!({"id": second, "text": "XZ"}));
    let doc = s.document().expect("a drawing");
    let (xml, _) = save(doc);
    let first_id = format!("s{}", saying(doc, "EZ").id);
    let second_id = format!("s{}", saying(doc, "XZ").id);
    assert_eq!(key_of(&xml, &first_id, "spacingTop").as_deref(), Some("2"), "{}", style_of(&xml, &first_id));
    assert_eq!(key_of(&xml, &second_id, "spacingTop").as_deref(), Some("8"), "{}", style_of(&xml, &second_id));
    assert_eq!(key_of(&xml, &second_id, "spacingBottom").as_deref(), Some("3"), "{}", style_of(&xml, &second_id));
    let back = reopen(&xml);
    close(number(&saying(&back, "EZ"), "TopMargin") * 100.0, 7.0, "the first box's top margin after the edit");
    close(number(&saying(&back, "XZ"), "TopMargin") * 100.0, 13.0, "the second box's top margin after the edit");
}

/// A 1 by 0.5 in box with the text "Hello", its four margins `points` and the vertical alignment `valign`.
fn diacraft_box(points: f64, valign: &str) -> (Session, u32) {
    let mut s = blank_session();
    let id = id_of(run(&mut s, "text.box", json!({"page": 1, "x": 2.0, "y": 6.0, "width": 1.0, "height": 0.5, "text": "Hello"})));
    run(
        &mut s,
        "text.format",
        json!({"ids": [id], "valign": valign, "margin_left": points, "margin_right": points, "margin_top": points, "margin_bottom": points}),
    );
    (s, id)
}

#[test]
fn a_shape_made_in_diacraft_takes_five_px_off_the_top_spacing() {
    for (points, top, side) in [(4.0, 0.56, 5.56), (2.0, -2.22, 2.78), (0.0, -5.0, 0.0)] {
        let (s, id) = diacraft_box(points, "top");
        let (xml, _) = save(s.document().expect("a drawing"));
        let name = format!("s{id}");
        assert_eq!(key_of(&xml, &name, "verticalAlign").as_deref(), Some("top"), "{}", style_of(&xml, &name));
        assert_eq!(key_of(&xml, &name, "spacing").as_deref(), Some("0"), "{}", style_of(&xml, &name));
        for (key, want) in [("spacingLeft", side), ("spacingRight", side), ("spacingTop", top), ("spacingBottom", side)] {
            close(value_of(&xml, &name, key), want, &format!("{points} pt {key}"));
        }
        let back = reopen(&xml);
        let shape = saying(&back, "Hello");
        close(number(&shape, "TopMargin") * 100.0, points / 72.0 * 100.0, &format!("{points} pt reopened TopMargin"));
        close(number(&shape, "BottomMargin") * 100.0, points / 72.0 * 100.0, &format!("{points} pt reopened BottomMargin"));
    }
    for valign in ["middle", "bottom"] {
        let (s, id) = diacraft_box(4.0, valign);
        let (xml, _) = save(s.document().expect("a drawing"));
        let name = format!("s{id}");
        for key in ["spacingLeft", "spacingRight", "spacingTop", "spacingBottom"] {
            close(value_of(&xml, &name, key), 5.56, &format!("{valign} {key}"));
        }
    }
}

#[test]
fn a_shape_made_in_diacraft_with_no_top_margin_writes_minus_five() {
    let mut s = blank_session();
    let id = id_of(run(&mut s, "text.box", json!({"page": 1, "x": 2.0, "y": 6.0, "width": 1.0, "height": 0.5, "text": "Hello"})));
    run(&mut s, "text.format", json!({"ids": [id], "valign": "top", "margin_left": 0, "margin_right": 0, "margin_top": 0, "margin_bottom": 0}));
    let (xml, _) = save(s.document().expect("a drawing"));
    assert_eq!(key_of(&xml, &format!("s{id}"), "spacingTop").as_deref(), Some("-5"), "{}", style_of(&xml, &format!("s{id}")));
    let (mut s, id) = diacraft_box(0.0, "top");
    run(&mut s, "text.format", json!({"ids": [id], "margin_top": 1.44}));
    let (xml, _) = save(s.document().expect("a drawing"));
    close(value_of(&xml, &format!("s{id}"), "spacingTop"), -3.0, "a 0.02 in top margin takes five px off to -3");
}

#[test]
fn a_text_block_below_the_top_keeps_its_place_and_writes_five_px_there() {
    let (mut s, id) = diacraft_box(0.0, "top");
    for (cell, formula) in [
        ("TxtWidth", "Width"),
        ("TxtHeight", "Height-0.1 in"),
        ("TxtPinX", "Width*0.5"),
        ("TxtPinY", "Height*0.5-0.05 in"),
        ("TxtLocPinX", "TxtWidth*0.5"),
        ("TxtLocPinY", "TxtHeight*0.5"),
    ] {
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": formula}));
    }
    let (xml, _) = save(s.document().expect("a drawing"));
    close(value_of(&xml, &format!("s{id}"), "spacingTop"), 5.0, "0.1 in below the top, five px off");
}

#[test]
fn a_library_icon_label_below_adds_five_px_to_its_top_margin() {
    let style = "shape=mxgraph.aws4.resourceIcon;resIcon=mxgraph.aws4.lambda;fillColor=#ED7100;strokeColor=#ffffff;fontColor=#232F3E;verticalLabelPosition=bottom;verticalAlign=top;aspect=fixed;html=1;";
    let doc = reopen(&String::from_utf8(file_of(&lab("a", style, "Resize", 100.0, 100.0, 78.0, 78.0))).expect("UTF-8"));
    let shape = saying(&doc, "Resize");
    close(number(&shape, "TopMargin") * 100.0, 7.0, "the icon's top margin");
    close(number(&shape, "LeftMargin") * 100.0, 2.0, "the icon's left margin");
    let (xml, _) = save(&doc);
    let id = format!("s{}", shape.id);
    assert_eq!(key_of(&xml, &id, "spacingTop").as_deref(), Some("2"), "{}", style_of(&xml, &id));
    assert_eq!(key_of(&xml, &id, "spacingBottom").as_deref(), Some("2"), "{}", style_of(&xml, &id));
}

fn children_of(xml: &str, parent: &str) -> Vec<String> {
    xml.split("<mxCell ")
        .skip(1)
        .filter_map(|piece| {
            let element = format!("<mxCell {piece}");
            (attr(&element, "parent").as_deref() == Some(parent)).then(|| attr(&element, "id")).flatten()
        })
        .collect()
}

#[test]
fn a_connector_made_in_diacraft_takes_five_px_off_the_top_spacing() {
    let mut s = blank_session();
    let c = id_of(run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 2.0}, "to": {"x": 6.0, "y": 2.0}})));
    run(&mut s, "shape.set_text", json!({"id": c, "text": "Label"}));
    run(&mut s, "text.format", json!({"ids": [c], "valign": "top", "margin_left": 4, "margin_right": 4, "margin_top": 4, "margin_bottom": 4}));
    let (xml, _) = save(s.document().expect("a drawing"));
    close(value_of(&xml, &format!("s{c}"), "spacingTop"), 0.56, "a connector's label");
    close(value_of(&xml, &format!("s{c}"), "spacingBottom"), 5.56, "a connector's label bottom");
    run(&mut s, "text.block_rotate", json!({"id": c, "by": 30}));
    let (xml, _) = save(s.document().expect("a drawing"));
    let edge = format!("s{c}");
    let labels = children_of(&xml, &edge);
    assert_eq!(labels.len(), 1, "the turned text is one label cell: {xml}");
    close(value_of(&xml, &labels[0], "spacingTop"), 0.56, "the turned label cell");
    assert!(style_of(&xml, &labels[0]).starts_with("edgeLabel;"), "{}", style_of(&xml, &labels[0]));
}
