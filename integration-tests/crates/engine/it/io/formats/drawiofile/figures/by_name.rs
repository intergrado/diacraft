//! The shapes draw.io draws itself go back by their name: with their values, their direction and the colour of a body, through three saves,
//! through DiaCraft's own file and a package file, and after a resize; and no longer once their outline is another.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_engine::Session;
use serde_json::json;

use super::round_trip::{first_shape, own_geometry};
use crate::io::formats::drawiofile::drawio_library::{blocks_of, cell_of, file_of, lab, named, opened, saved, user};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, style_of};
use crate::run;

const LABELLED: &str = "html=1;whiteSpace=wrap;";

/// A style, the name, and the keys that are written with it.
const BY_NAME: [(&str, &str, Written); 13] = [
    (
        "shape=singleArrow;arrowWidth=0.4;arrowSize=0.25;direction=west;",
        "singleArrow",
        &[("arrowWidth", "0.4"), ("arrowSize", "0.25"), ("direction", "west")],
    ),
    (
        "shape=singleArrow;arrowWidth=0.4;arrowSize=0.25;direction=north;",
        "singleArrow",
        &[("arrowWidth", "0.4"), ("arrowSize", "0.25"), ("direction", "north")],
    ),
    (
        "shape=singleArrow;arrowWidth=0.4;arrowSize=0.25;direction=south;",
        "singleArrow",
        &[("arrowWidth", "0.4"), ("arrowSize", "0.25"), ("direction", "south")],
    ),
    ("shape=doubleArrow;direction=south;", "doubleArrow", &[("direction", "south")]),
    ("shape=curlyBracket;size=0.25;rounded=1;flipH=1;", "curlyBracket", &[("size", "0.25"), ("rounded", "1"), ("arcSize", "20"), ("flipH", "1")]),
    ("ellipse;shape=cloud;", "cloud", &[("perimeter", "ellipsePerimeter")]),
    ("shape=module;jettyWidth=8;jettyHeight=4.5;", "module", &[("jettyWidth", "8"), ("jettyHeight", "4.5")]),
    (
        "shape=folder;rounded=1.0;tabWidth=70;tabHeight=30;tabPosition=left;boundedLbl=1.0;labelInHeader=1;direction=north;",
        "folder",
        &[
            ("rounded", "1"),
            ("boundedLbl", "1"),
            ("labelInHeader", "1"),
            ("tabWidth", "70"),
            ("tabHeight", "30"),
            ("tabPosition", "left"),
            ("direction", "north"),
        ],
    ),
    (
        "shape=cube;size=10;boundedLbl=1;darkOpacity=0.05;darkOpacity2=0.1;direction=south;",
        "cube",
        &[("size", "10"), ("boundedLbl", "1"), ("darkOpacity", "0.05"), ("darkOpacity2", "0.1"), ("direction", "south")],
    ),
    (
        "shape=umlFrame;width=90;height=35.5;pointerEvents=0;fillColor=#fff2cc;swimlaneFillColor=#fff2cc;",
        "umlFrame",
        &[("width", "90"), ("height", "35.5"), ("pointerEvents", "0"), ("swimlaneFillColor", "#FFF2CC")],
    ),
    (
        "shape=callout;perimeter=calloutPerimeter;size=20;position=0.2;position2=0.9;base=14.5;",
        "callout",
        &[("perimeter", "calloutPerimeter"), ("size", "20"), ("position", "0.2"), ("position2", "0.9"), ("base", "14.5")],
    ),
    (
        "shape=umlLifeline;perimeter=lifelinePerimeter;size=30;participant=umlActor;lifelineDashed=0;lifelineColor=light-dark(#ff0000,#ff9090);",
        "umlLifeline",
        &[
            ("perimeter", "lifelinePerimeter"),
            ("size", "30"),
            ("participant", "umlActor"),
            ("lifelineDashed", "0"),
            ("lifelineColor", "light-dark(#ff0000,#ff9090)"),
        ],
    ),
    ("shape=folder;boundedLbl= 1;rounded=0.0;tabWidth= 50 ;", "folder", &[("boundedLbl", "1"), ("rounded", "0"), ("tabWidth", "50")]),
];

/// The keys and values a save writes beside a name.
type Written = &'static [(&'static str, &'static str)];

/// A drawing of one shape of `style`, 200 by 160 px, labelled.
fn drawing(style: &str) -> Vec<u8> {
    file_of(&lab("a", &format!("{style}{LABELLED}"), "Label", 100.0, 100.0, 200.0, 160.0))
}

/// The only shape of `doc` is saved by `name` with the keys `written`, no stencil and its label's own margins. Gives the file.
#[track_caller]
fn goes_back(doc: &Document, name: &str, written: Written, what: &str) -> String {
    let (xml, id) = (saved(doc), cell_of(doc));
    let style = style_of(&xml, &id);
    assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some(name), "{what}: {style}");
    assert!(!style.contains("stencil("), "{what}: {style}");
    for (key, value) in written {
        assert_eq!(key_of(&xml, &id, key).as_deref(), Some(*value), "{what}: {key}: {style}");
        assert_eq!(style.matches(&format!(";{key}=")).count(), 1, "{what}: {key} once: {style}");
    }
    assert_eq!(key_of(&xml, &id, "spacing").as_deref(), Some("0"), "{what}: {style}");
    for side in ["spacingLeft", "spacingRight", "spacingTop", "spacingBottom"] {
        assert_eq!(key_of(&xml, &id, side).as_deref(), Some("2"), "{what}: {side}: {style}");
    }
    xml
}

#[test]
fn v116_each_of_the_ten_goes_back_by_its_name_three_times_over() {
    for (style, name, written) in BY_NAME {
        let first = reopen(&String::from_utf8(drawing(style)).unwrap());
        let mut doc = first.clone();
        for round in 1..=3 {
            let what = format!("{style} round {round}");
            doc = reopen(&goes_back(&doc, name, written, &what));
            assert_eq!(own_geometry(&named(&doc)[0]), own_geometry(&named(&first)[0]), "{what}: the same outline");
            assert_eq!(blocks_of(&doc), blocks_of(&first), "{what}: the label in the same place");
        }
    }
}

#[test]
fn v116_each_of_the_ten_goes_back_by_its_name_from_a_native_and_a_package_file() {
    for (style, name, written) in BY_NAME {
        let (mut s, dir, _) = opened("own.drawio", &drawing(style));
        for file in ["own.diacraft", "own.vsdx"] {
            let path = dir.path(file);
            run(&mut s, "file.save_as", json!({"path": path, "force": true}));
            let mut again = Session::isolated();
            run(&mut again, "file.open", json!({"path": path}));
            goes_back(again.document().unwrap(), name, written, &format!("{style} through {file}"));
        }
    }
}

#[test]
fn v116_each_of_the_ten_goes_back_by_its_name_after_a_resize() {
    for (style, name, written) in BY_NAME {
        let (mut s, _dir, _) = opened("own.drawio", &drawing(style));
        let (id, page) = first_shape(&s);
        for (cell, formula) in [("Width", "3.1"), ("Height", "0.7")] {
            run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": cell, "formula": formula}));
        }
        goes_back(s.document().unwrap(), name, written, &format!("{style} resized"));
    }
}

#[test]
fn v116_a_value_of_another_form_is_not_kept_and_not_written() {
    let long = "a".repeat(121);
    for (value, key) in [("lifelineColor=url(x)".to_owned(), "lifelineColor"), (format!("participant={long}"), "participant")] {
        let doc = reopen(&String::from_utf8(drawing(&format!("shape=umlLifeline;size=30;{value};"))).unwrap());
        assert_eq!(user(&named(&doc)[0], "drawio_library_values").as_deref(), Some("size=30"), "{value}");
        let xml = goes_back(&doc, "umlLifeline", &[("size", "30")], &value);
        assert_eq!(key_of(&xml, &cell_of(&doc), key), None, "{value}");
    }
}

/// The style a shape of `style` is saved with after the cells `edits` are set.
fn edited(style: &str, edits: &[(&str, &str)]) -> String {
    let (mut s, _dir, _) = opened("own.drawio", &drawing(style));
    let (id, page) = first_shape(&s);
    for (cell, formula) in edits {
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": cell, "formula": formula}));
    }
    let doc = s.document().unwrap();
    style_of(&saved(doc), &cell_of(doc))
}

#[test]
fn v117_an_edited_outline_is_a_stencil_with_none_of_the_kept_rows() {
    let folder = edited("shape=folder;tabWidth=40;direction=south;", &[("Geometry1.X3", "Width*0.9")]);
    assert!(folder.contains("shape=stencil("), "{folder}");
    for key in ["shape=folder", "tabWidth", "direction"] {
        assert!(!folder.contains(key), "{key}: {folder}");
    }
    // The label stays where it was: from the box, and no longer from the body.
    let callout = edited("shape=callout;", &[("Geometry1.X4", "Width*0.75")]);
    assert!(callout.contains("shape=stencil(") && callout.contains("spacingBottom=32;"), "{callout}");
    let whole = [("TxtWidth", "Width"), ("TxtHeight", "Height"), ("TxtPinX", "Width*0.5"), ("TxtPinY", "Height*0.5")];
    let callout = edited("shape=callout;", &whole);
    assert!(callout.contains("shape=callout;") && callout.contains("spacingBottom=-28;"), "{callout}");
}

#[test]
fn v117_a_rounding_ends_the_figure_where_draw_io_has_none() {
    for style in ["shape=module;", "shape=folder;", "shape=cube;", "shape=umlFrame;", "shape=callout;", "shape=umlLifeline;"] {
        let written = edited(style, &[("Rounding", "0.1")]);
        assert!(written.contains("shape=stencil(") && !written.contains(style), "{written}");
    }
    let cloud = edited("shape=cloud;", &[("Rounding", "0.1")]);
    assert!(cloud.contains("shape=cloud;") && !cloud.contains("arcSize"), "a cloud has no corner to round: {cloud}");
    let arrow = edited("shape=singleArrow;", &[("Rounding", "0.1")]);
    assert!(arrow.contains("shape=singleArrow;") && arrow.contains("rounded=1;arcSize=20;"), "{arrow}");
}

/// Takes the first `Geometry` section away from the first shape, or puts the text `kept` in place of its kept values.
fn changed(session: &mut Session, kept: Option<&str>) {
    let made = session.edit("change", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).expect("a page"));
        let shape = Arc::make_mut(page.shapes.get_mut(0).expect("a shape"));
        let sheet = Arc::make_mut(&mut shape.sheet);
        let Some(kept) = kept else {
            sheet.sections.retain(|s| s.name.as_str() != "Geometry" || s.ix != Some(0));
            return Ok(());
        };
        for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "User") {
            for row in Arc::make_mut(section).rows.iter_mut().filter(|row| row.name.as_deref() == Some("drawio_library_values")) {
                Arc::make_mut(row).cells.put("Value", diacraft_doc::Cell::text_constant(kept));
            }
        }
        Ok(())
    });
    made.unwrap();
}

#[test]
fn v117_a_frame_whose_body_is_taken_out_is_a_frame_with_no_body() {
    let (mut s, _dir, _) = opened("frame.drawio", &drawing("shape=umlFrame;fillColor=#fff2cc;swimlaneFillColor=#fff2cc;"));
    changed(&mut s, None);
    let doc = s.document().unwrap();
    let written = style_of(&saved(doc), &cell_of(doc));
    assert!(written.contains("shape=umlFrame;") && written.contains("fillColor=#FFF2CC") && !written.contains("swimlaneFillColor"), "{written}");
}

#[test]
fn v117_kept_values_that_a_hand_changed_are_checked_again() {
    for (kept, by_name) in [("tabWidth=40;evil=1", true), ("tabWidth=40;evil=1;shape=cube", true), ("tabWidth=90", false)] {
        let (mut s, _dir, _) = opened("folder.drawio", &drawing("shape=folder;tabWidth=40;"));
        changed(&mut s, Some(kept));
        let doc = s.document().unwrap();
        let written = style_of(&saved(doc), &cell_of(doc));
        assert_eq!(written.contains("shape=folder;") && written.contains("tabWidth=40;"), by_name, "{kept}: {written}");
        assert_eq!(written.contains("shape=stencil("), !by_name, "{kept}: {written}");
        assert!(!written.contains("evil") && !written.contains("shape=cube"), "{kept}: {written}");
    }
}

/// One that shows nothing at all draws nothing in draw.io, under its name.
#[test]
fn a_figure_that_shows_none_of_its_outline_keeps_its_name_and_draws_nothing() {
    let written = edited("shape=cube;direction=west;", &[("Geometry1.NoShow", "1"), ("Geometry2.NoShow", "1")]);
    for key in ["shape=cube;", "direction=west;", "fillColor=none;", "strokeColor=none;"] {
        assert!(written.contains(key), "{key}: {written}");
    }
}
