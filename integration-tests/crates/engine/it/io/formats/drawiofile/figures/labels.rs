//! The labels that draw.io lays out in a part of a shape it draws itself (the front of a cube, the head of a lifeline), through saves and reopens.

use diacraft_doc::Document;
use serde_json::json;

use super::round_trip::{first_shape, own_geometry};
use crate::io::formats::drawiofile::drawio_library::{
    blocks_of, cell_id, cell_of, close, file_of, lab, margins_written, named, number, opened, saved,
};
use crate::io::formats::drawiofile::drawio_save_shapes::{cell, key_of, reopen, save, style_of};
use crate::run;

/// A cube, a folder, a frame, a callout and a lifeline whose label draw.io lays out on the front, in the body, in the tab and in the head, mirrored and with the text on its side too.
pub(crate) const BOUNDED: [&str; 14] = [
    "shape=cube;boundedLbl=1;whiteSpace=wrap;html=1;",
    "shape=cube;size=12.5;boundedLbl=1;flipH=1;whiteSpace=wrap;html=1;align=left;verticalAlign=top;",
    "shape=cube;boundedLbl=1;flipV=1;rotation=30;whiteSpace=wrap;html=1;",
    "shape=cube;boundedLbl=1;horizontal=0;whiteSpace=wrap;html=1;",
    "shape=cube;size=500;boundedLbl=1;whiteSpace=wrap;html=1;",
    "shape=folder;tabWidth=70;tabHeight=30;tabPosition=left;boundedLbl=1;whiteSpace=wrap;html=1;",
    "shape=folder;tabWidth=70;tabHeight=30;tabPosition=left;boundedLbl=1;labelInHeader=1;whiteSpace=wrap;html=1;",
    "shape=folder;tabWidth=70;tabHeight=30;rounded=1;boundedLbl=1;labelInHeader=1;flipH=1;whiteSpace=wrap;html=1;",
    "shape=umlFrame;whiteSpace=wrap;html=1;",
    "shape=umlFrame;width=70;height=24;flipV=1;whiteSpace=wrap;html=1;",
    "shape=callout;perimeter=calloutPerimeter;whiteSpace=wrap;html=1;",
    "shape=callout;size=18;rounded=1;flipV=1;rotation=90;whiteSpace=wrap;html=1;",
    "shape=umlLifeline;perimeter=lifelinePerimeter;size=30;whiteSpace=wrap;html=1;",
    "shape=umlLifeline;lifelineMirror=1;rounded=1;flipV=1;whiteSpace=wrap;html=1;",
];

/// The place draw.io gives the label itself is not written as margins again: the cell says `boundedLbl` and the label's own margins, and the text block is where the first open put it
/// after every save and reopen.
#[test]
fn a_label_draw_io_lays_out_in_a_part_of_its_shape_stays_there_through_saves_and_reopens() {
    for style in BOUNDED {
        let mut doc = reopen(&String::from_utf8(file_of(&lab("a", style, "Label", 100.0, 100.0, 120.0, 80.0))).unwrap());
        let first = blocks_of(&doc);
        assert_eq!(first.len(), 1, "{style}");
        for round in 1..=3 {
            let (xml, saved) = save(&doc);
            let id = cell_id(&doc, 0);
            let written = style_of(&xml, &id);
            assert_eq!(written.contains(";boundedLbl=1;"), style.contains(";boundedLbl=1;"), "round {round}: {written}");
            for side in ["spacingLeft", "spacingRight", "spacingTop", "spacingBottom"] {
                assert_eq!(key_of(&xml, &id, side).as_deref(), Some("2"), "{style} round {round}: {side}: {written}");
            }
            assert!(saved.written.notes.iter().all(|n| n.class != "drawio_write_text_moved"), "{style} round {round}: {:?}", saved.written.notes);
            doc = reopen(&xml);
            assert_eq!(blocks_of(&doc), first, "{style} round {round}: the text block is where the first open put it");
        }
    }
}

/// On a page of another scale the part of the shape is still a length of the drawing, and the label's margins are sizes on paper: the block is where it is on a page with no scale, its
/// margins are the file's px over a drawing scale and the px as they are at a print scale of draw.io's, and a save gives those px back.
#[test]
fn a_label_in_a_part_of_its_shape_goes_by_the_scale_of_its_page_too() {
    for style in BOUNDED {
        let plain = String::from_utf8(file_of(&lab("a", style, "Label", 100.0, 100.0, 120.0, 80.0))).unwrap();
        let place = |doc: &Document| ["TxtWidth", "TxtHeight", "TxtPinX", "TxtPinY"].map(|cell| number(&named(doc)[0], cell));
        let unscaled = place(&reopen(&plain));
        for (scale, mark, measured) in [
            (0.5, " diacraftScaled=\"1\"", 0.5),
            (2.0, " diacraftScaled=\"1\"", 2.0),
            (50.0, " diacraftScaled=\"1\"", 50.0),
            (0.5, "", 1.0),
            (2.0, "", 1.0),
        ] {
            let scaled = plain.replacen("pageScale=\"1\"", &format!("pageScale=\"{scale}\"{mark}"), 1);
            assert_ne!(scaled, plain, "the page has a scale");
            let mut doc = reopen(&scaled);
            for round in 0..=2 {
                let what = format!("{style} at {scale}{mark}, round {round}");
                for (got, want) in place(&doc).into_iter().zip(unscaled) {
                    close(got, want, &what);
                }
                close(number(&named(&doc)[0], "LeftMargin") * measured, 0.02, &what);
                let (xml, saved) = save(&doc);
                let id = cell_id(&doc, 0);
                for side in ["spacingLeft", "spacingRight", "spacingTop", "spacingBottom"] {
                    assert_eq!(key_of(&xml, &id, side).as_deref(), Some("2"), "{what}: {side}: {}", style_of(&xml, &id));
                }
                assert!(saved.written.notes.iter().all(|n| n.class != "drawio_write_text_moved"), "{what}: {:?}", saved.written.notes);
                doc = reopen(&xml);
            }
        }
    }
}

/// A hidden shape draws nothing, and is still the figure it was opened as: the save writes its name and no margins for the place draw.io gives the label itself.
#[test]
fn a_hidden_shape_keeps_its_name_and_the_place_of_its_label_through_a_save() {
    for style in BOUNDED {
        let file = String::from_utf8(file_of(&lab("a", style, "Label", 100.0, 100.0, 120.0, 80.0))).unwrap();
        let hidden = file.replacen(" vertex=\"1\"", " visible=\"0\" vertex=\"1\"", 1);
        assert_ne!(hidden, file, "the cell is hidden");
        let doc = reopen(&hidden);
        let xml = saved(&doc);
        let id = cell_id(&doc, 0);
        assert!(cell(&xml, &id).contains("visible=\"0\""), "{style}: {}", cell(&xml, &id));
        assert_eq!(key_of(&xml, &id, "shape"), style.split(';').next().and_then(|key| key.strip_prefix("shape=")).map(str::to_owned), "{style}");
        for side in ["spacingLeft", "spacingRight", "spacingTop", "spacingBottom"] {
            assert_eq!(key_of(&xml, &id, side).as_deref(), Some("2"), "{style}: {side}: {}", style_of(&xml, &id));
        }
        assert_eq!(blocks_of(&reopen(&xml)), blocks_of(&doc), "{style}");
    }
}

/// A figure whose outline is hidden and whose label is not is still written by its name, so the place draw.io gives the label is not written as margins.
#[test]
fn a_label_stays_in_its_part_when_the_outline_alone_is_hidden() {
    for style in BOUNDED {
        let (mut s, _dir, _) = opened("own.drawio", &file_of(&lab("a", style, "Label", 100.0, 100.0, 120.0, 80.0)));
        let (id, page) = first_shape(&s);
        for section in 1..=own_geometry(&named(s.document().unwrap())[0]).len() {
            run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": format!("Geometry{section}.NoShow"), "formula": "1"}));
        }
        let doc = s.document().unwrap();
        let (xml, cell) = (saved(doc), cell_of(doc));
        assert!(!style_of(&xml, &cell).contains("stencil("), "{style}: {}", style_of(&xml, &cell));
        assert_eq!(margins_written(&xml, &named(doc)[0]), vec![Some("2".to_owned()); 4], "{style}: {}", style_of(&xml, &cell));
    }
}

/// A label moved out of its part is written with margins that may be negative; the next saves write the same ones, so that it stays where it was moved.
#[test]
fn a_label_moved_out_of_its_part_stays_there_through_saves_and_reopens() {
    for style in [BOUNDED[0], BOUNDED[5], BOUNDED[8], BOUNDED[10], BOUNDED[12]] {
        let (mut s, _dir, _) = opened("own.drawio", &file_of(&lab("a", style, "Label", 100.0, 100.0, 120.0, 80.0)));
        let (id, page) = first_shape(&s);
        for (cell, formula) in [("TxtPinX", "Width*0.5"), ("TxtPinY", "Height*0.5"), ("TxtWidth", "Width*0.9"), ("TxtHeight", "Height*0.9")] {
            run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": cell, "formula": formula}));
        }
        let mut doc = s.document().unwrap().clone();
        let first = margins_written(&saved(&doc), &named(&doc)[0]);
        assert!(first.iter().flatten().any(|margin| margin.starts_with('-')), "{style}: past its part: {first:?}");
        for round in 2..=3 {
            doc = reopen(&saved(&doc));
            assert_eq!(margins_written(&saved(&doc), &named(&doc)[0]), first, "{style}: save {round}");
        }
    }
}

/// A resize in DiaCraft keeps the label in its part, by the formulas of its block, and the save says no more than before.
#[test]
fn a_resized_cube_keeps_its_label_on_its_front() {
    let (mut s, _dir, _) = opened("cube.drawio", &file_of(&lab("a", BOUNDED[0], "Label", 100.0, 100.0, 120.0, 80.0)));
    let (id, page) = first_shape(&s);
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "Width", "formula": "3"}));
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "Height", "formula": "2"}));
    let doc = s.document().unwrap();
    let shape = &named(doc)[0];
    for (cell, want) in [("TxtWidth", 2.8), ("TxtHeight", 1.8), ("TxtPinX", 1.6), ("TxtPinY", 0.9)] {
        close(number(shape, cell), want, cell);
    }
    let xml = saved(doc);
    let cell = cell_of(doc);
    assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some("cube"));
    assert_eq!(margins_written(&xml, shape), vec![Some("2".to_owned()); 4], "{}", style_of(&xml, &cell));
}

/// A label moved in DiaCraft is written by what its place differs from draw.io's own, as margins that may be negative, so that draw.io shows it where it was moved; and an outline that is no longer the cube's says
/// the whole place, since draw.io gives a stencil's label none.
#[test]
fn a_label_moved_off_the_front_of_a_cube_is_written_from_where_draw_io_lays_it_out() {
    let edited = |cells: &[(&str, &str)]| {
        let (mut s, dir, _) = opened("cube.drawio", &file_of(&lab("a", BOUNDED[0], "Label", 100.0, 100.0, 120.0, 80.0)));
        let (id, page) = first_shape(&s);
        for (cell, formula) in cells {
            run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": cell, "formula": formula}));
        }
        let doc = s.document().unwrap();
        let (xml, cell) = (saved(doc), cell_of(doc));
        drop(dir);
        (xml, cell)
    };
    let sides =
        |xml: &str, cell: &str| ["spacingLeft", "spacingRight", "spacingTop", "spacingBottom"].map(|key| key_of(xml, cell, key).unwrap_or_default());
    // The whole box: 20 px out of the front, to the left and up.
    let (xml, cell) = edited(&[("TxtWidth", "Width"), ("TxtHeight", "Height"), ("TxtPinX", "Width*0.5"), ("TxtPinY", "Height*0.5")]);
    assert_eq!(key_of(&xml, &cell, "boundedLbl").as_deref(), Some("1"), "{}", style_of(&xml, &cell));
    assert_eq!(sides(&xml, &cell), ["-18", "2", "-18", "2"], "{}", style_of(&xml, &cell));
    let back = reopen(&xml);
    let shape = &named(&back)[0];
    // Where the text begins is the block's side and its margin.
    let left = number(shape, "TxtPinX") - number(shape, "TxtLocPinX") + number(shape, "LeftMargin");
    close(left, 0.02, "the label begins 2 px from the left of the box again");
    // An edited outline is a stencil: the front is said by margins alone.
    let (xml, cell) = edited(&[("Geometry1.Y1", "Height*0.9")]);
    let written = style_of(&xml, &cell);
    assert!(written.contains("shape=stencil(") && !written.contains("boundedLbl"), "{written}");
    assert_eq!(sides(&xml, &cell), ["22", "2", "22", "2"], "{written}");
}

/// A frame whose body has the fill of its tab is written by its name with the colour of its body, and its label stays in its tab.
#[test]
fn a_uml_frame_with_a_filled_body_is_written_by_its_name_with_its_label_in_its_tab() {
    let style = "shape=umlFrame;fillColor=#FF0000;swimlaneFillColor=#FF0000;whiteSpace=wrap;html=1;";
    let (s, _dir, _) = opened("frame.drawio", &file_of(&lab("a", style, "sd", 100.0, 100.0, 300.0, 200.0)));
    let doc = s.document().unwrap();
    let (xml, cell) = (saved(doc), cell_of(doc));
    let written = style_of(&xml, &cell);
    assert!(written.contains("shape=umlFrame;") && !written.contains("stencil("), "{written}");
    assert_eq!(key_of(&xml, &cell, "swimlaneFillColor").as_deref(), Some("#FF0000"), "{written}");
    assert_eq!(margins_written(&xml, &named(doc)[0]), vec![Some("2".to_owned()); 4], "{written}");
}

/// A cube turned inside its box (UML's node) is written by its name with its `direction`, and its label stays on its turned front.
#[test]
fn a_cube_turned_by_a_direction_has_its_label_on_its_turned_front_after_a_save() {
    let style = "shape=cube;size=10;direction=south;boundedLbl=1;whiteSpace=wrap;html=1;";
    let (s, _dir, _) = opened("node.drawio", &file_of(&lab("a", style, "Node", 100.0, 100.0, 120.0, 80.0)));
    let doc = s.document().unwrap();
    let (xml, cell) = (saved(doc), cell_of(doc));
    let written = style_of(&xml, &cell);
    assert!(written.contains("shape=cube;") && written.contains("direction=south;"), "{written}");
    assert_eq!(margins_written(&xml, &named(doc)[0]), vec![Some("2".to_owned()); 4], "{written}");
    // The front is 10 px in from the right and from the top.
    let shape = &named(&reopen(&xml))[0];
    let right = number(shape, "Width") - number(shape, "TxtPinX") - number(shape, "TxtWidth") + number(shape, "TxtLocPinX");
    let top = number(shape, "Height") - number(shape, "TxtPinY") - number(shape, "TxtHeight") + number(shape, "TxtLocPinY");
    close(right, 0.1, "from the right");
    close(top, 0.1, "from the top");
}
