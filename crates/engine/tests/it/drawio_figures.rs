//! The shapes draw.io draws itself, through an open, an edit, a save and a second open: their names, values, outlines, labels and the ends of their connectors.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, Shape};
use diacraft_engine::Session;
use serde_json::json;

use crate::drawio_library::{
    MARKS, blocks_of, cases, cell_id, cell_of, close, counted, file_of, has_own_outline, is_instance_of, lab, link, margins_written, named, number,
    opened, saved, shapes, text, user,
};
use crate::drawio_save_shapes::{cell, key_of, reopen, style_of};
use crate::{check_session, run};

/// The ids of the first named shape of the open drawing and of its page.
fn first_shape(session: &Session) -> (u32, u32) {
    let doc = session.document().unwrap();
    (named(doc)[0].id, doc.first_foreground_page().unwrap().id)
}

/// draw.io's own style of the actor (the UML palette's): a stick figure with its label under it.
const UML_ACTOR: &str = "shape=umlActor;verticalLabelPosition=bottom;verticalAlign=top;html=1;outlineConnect=0;";

/// The actor opens as an instance of the use-case Actor, with its label, place and size, and is saved back under its name with its label under it.
#[test]
fn a_uml_actor_opens_as_the_actor_and_is_saved_back_by_its_name() {
    let (s, _dir, result) = opened("actor.drawio", &file_of(&lab("a", UML_ACTOR, "Customer", 100.0, 100.0, 30.0, 60.0)));
    let doc = s.document().unwrap();
    let all = named(doc);
    assert_eq!(all.len(), 1);
    let shape = &all[0];
    assert!(is_instance_of(doc, shape, "uml-usecase.actor") && !has_own_outline(shape), "an instance of the Actor");
    assert_eq!(user(shape, "drawio_shape").as_deref(), Some("umlActor"));
    for mark in MARKS {
        assert_eq!(user(shape, mark), None, "{mark}");
    }
    assert_eq!(text(shape), "Customer");
    assert!((number(shape, "Width") - 0.3).abs() < 1e-9 && (number(shape, "Height") - 0.6).abs() < 1e-9, "30 by 60 px");
    assert_eq!(counted(&result, "drawio_library_shape_drawn"), Some(1));
    assert_eq!(cases(&result, "drawio_library_shape_drawn"), ["umlActor 1"]);
    assert_eq!(counted(&result, "drawio_shape_approximated"), None);
    let xml = saved(doc);
    let cell = format!("s{}", shape.id);
    let style = style_of(&xml, &cell);
    assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some("umlActor"), "{style}");
    assert_eq!(key_of(&xml, &cell, "verticalLabelPosition").as_deref(), Some("bottom"), "the label stays under the figure: {style}");
    assert!(!style.contains("stencil("), "{style}");
    // Opened again, the same master and label.
    let back = reopen(&xml);
    let again = named(&back);
    assert_eq!(again.len(), 1);
    assert!(is_instance_of(&back, &again[0], "uml-usecase.actor"), "an instance of the Actor again");
    assert_eq!(text(&again[0]), "Customer");
    assert_eq!(check_session(&s), Ok(()));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: draw.io's own outlines kept by name

/// The keys and values a save writes back beside a name.
type Values = &'static [(&'static str, &'static str)];

/// The outlines draw.io draws itself that the reader draws as their own `Geometry`: the name, a style with values of its own, and the values a save writes back.
const OWN_OUTLINES: [(&str, &str, Values); 16] = [
    ("cloud", "shape=cloud;whiteSpace=wrap;html=1;", &[]),
    ("cloud", "ellipse;shape=cloud;whiteSpace=wrap;html=1;perimeter=cloudPerimeter;", &[("perimeter", "cloudPerimeter")]),
    ("singleArrow", "shape=singleArrow;arrowWidth=0.4;arrowSize=0.25;whiteSpace=wrap;html=1;", &[("arrowWidth", "0.4"), ("arrowSize", "0.25")]),
    ("doubleArrow", "shape=doubleArrow;arrowSize=0.3;whiteSpace=wrap;html=1;", &[("arrowSize", "0.3")]),
    ("curlyBracket", "shape=curlyBracket;size=0.25;whiteSpace=wrap;html=1;", &[("size", "0.25")]),
    ("module", "shape=module;jettyWidth=24;jettyHeight=8.5;whiteSpace=wrap;html=1;", &[("jettyWidth", "24"), ("jettyHeight", "8.5")]),
    (
        "folder",
        "shape=folder;tabWidth=40;tabHeight=14;tabPosition=left;whiteSpace=wrap;html=1;",
        &[("tabWidth", "40"), ("tabHeight", "14"), ("tabPosition", "left")],
    ),
    (
        "folder",
        "shape=folder;tabHeight=14;folderSymbol=triangle;rounded=1;arcSize=0.2;whiteSpace=wrap;html=1;",
        &[("tabHeight", "14"), ("folderSymbol", "triangle"), ("rounded", "1"), ("arcSize", "0.2")],
    ),
    (
        "folder",
        "shape=folder;tabWidth=70;tabHeight=30;tabPosition=left;html=1;boundedLbl=1;labelInHeader=1;whiteSpace=wrap;",
        &[("tabWidth", "70"), ("tabHeight", "30"), ("tabPosition", "left"), ("boundedLbl", "1"), ("labelInHeader", "1")],
    ),
    (
        "cube",
        "shape=cube;size=12.5;whiteSpace=wrap;html=1;boundedLbl=1;backgroundOutline=1;darkOpacity=0.05;darkOpacity2=0.1;",
        &[("size", "12.5"), ("boundedLbl", "1"), ("darkOpacity", "0.05"), ("darkOpacity2", "0.1")],
    ),
    (
        "umlFrame",
        "shape=umlFrame;whiteSpace=wrap;html=1;pointerEvents=0;width=50;height=35.5;",
        &[("width", "50"), ("height", "35.5"), ("pointerEvents", "0")],
    ),
    (
        "callout",
        "shape=callout;whiteSpace=wrap;html=1;perimeter=calloutPerimeter;size=20;position=0.2;position2=0.9;base=14.5;",
        &[("size", "20"), ("position", "0.2"), ("position2", "0.9"), ("base", "14.5"), ("perimeter", "calloutPerimeter")],
    ),
    ("callout", "shape=callout;rounded=1;arcSize=12;whiteSpace=wrap;html=1;", &[("rounded", "1"), ("arcSize", "12")]),
    (
        "umlLifeline",
        "shape=umlLifeline;perimeter=lifelinePerimeter;whiteSpace=wrap;html=1;container=1;dropTarget=0;collapsible=0;portConstraint=eastwest;size=30;",
        &[("size", "30"), ("perimeter", "lifelinePerimeter")],
    ),
    (
        "umlLifeline",
        "shape=umlLifeline;participant=umlActor;lifelineMirror=1;lifelineDashed=0;lifelineColor=#FF0000;size=24;whiteSpace=wrap;html=1;",
        &[("participant", "umlActor"), ("lifelineMirror", "1"), ("lifelineDashed", "0"), ("lifelineColor", "#FF0000"), ("size", "24")],
    ),
    ("umlLifeline", "shape=umlLifeline;rounded=1;arcSize=30;whiteSpace=wrap;html=1;", &[("rounded", "1"), ("arcSize", "30")]),
];

/// The `Geometry` sections of a shape's own sheet, in order.
fn own_geometry(shape: &Shape) -> Vec<Arc<Section>> {
    shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").cloned().collect()
}

/// Each outline opened, saved and opened again is the same outline under the same name, with its values: the save writes it by its name, not as a stencil.
#[test]
fn an_outline_draw_io_draws_itself_is_saved_by_its_name_and_values_and_opens_the_same() {
    for (name, style, values) in OWN_OUTLINES {
        let (s, _dir, _) = opened("own.drawio", &file_of(&lab("a", style, "Text", 100.0, 100.0, 120.0, 80.0)));
        let doc = s.document().unwrap();
        let first = named(doc);
        assert_eq!(first.len(), 1, "{name}");
        let xml = saved(doc);
        let cell = cell_of(doc);
        let written = style_of(&xml, &cell);
        assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some(name), "{written}");
        assert!(!written.contains("stencil("), "{written}");
        for (key, value) in values {
            assert_eq!(key_of(&xml, &cell, key).as_deref(), Some(*value), "{written}");
        }
        let back = reopen(&xml);
        let again = named(&back);
        assert_eq!(again.len(), 1, "{name}");
        assert_eq!(user(&again[0], "drawio_shape").as_deref(), Some(name));
        assert_eq!(text(&again[0]), "Text");
        assert_eq!(own_geometry(&again[0]), own_geometry(&first[0]), "{name}: the same outline");
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// A cell that holds members is a group with the figure's outline (a frame around what it frames; draw.io's palettes mark several as containers): it is saved by its name and values
/// too, its members in it, and opens the same.
#[test]
fn an_outline_draw_io_draws_itself_that_holds_members_is_saved_by_its_name_and_opens_the_same() {
    let member = "<mxCell id=\"m\" value=\"in\" style=\"rounded=0;\" vertex=\"1\" parent=\"a\"><mxGeometry x=\"30\" y=\"40\" width=\"40\" height=\"20\" as=\"geometry\"/></mxCell>";
    for (name, style, values) in OWN_OUTLINES {
        let holder = lab("a", &format!("{style}container=1;"), "Text", 100.0, 100.0, 120.0, 80.0);
        let first = reopen(&String::from_utf8(file_of(&format!("{holder}{member}"))).unwrap());
        let (before, xml) = (named(&first), saved(&first));
        assert_eq!(before.len(), 1, "{name}");
        let cell = format!("s{}", before[0].id);
        let written = style_of(&xml, &cell);
        assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some(name), "{written}");
        assert!(!written.contains("stencil("), "{written}");
        for (key, value) in values {
            assert_eq!(key_of(&xml, &cell, key).as_deref(), Some(*value), "{written}");
        }
        let again = reopen(&xml);
        let after = named(&again);
        assert_eq!(after.len(), 1, "{name}");
        assert_eq!(text(&after[0]), "Text");
        assert_eq!(own_geometry(&after[0]), own_geometry(&before[0]), "{name}: the same outline");
        let held = |shape: &Shape| -> Vec<[f64; 4]> {
            shape.children.iter().map(|m| ["PinX", "PinY", "Width", "Height"].map(|cell| number(m, cell))).collect()
        };
        assert_eq!(held(&after[0]).len(), 1, "{name}: with its member");
        assert_eq!(held(&after[0]), held(&before[0]), "{name}: where it was");
    }
}

/// A group's mirror is in its outline, which is then not the one its name draws: the save writes that outline, and the picture is the same.
#[test]
fn a_mirrored_outline_that_holds_members_is_written_as_its_own_outline() {
    let member = "<mxCell id=\"m\" value=\"\" style=\"\" vertex=\"1\" parent=\"a\"><mxGeometry x=\"30\" y=\"40\" width=\"40\" height=\"20\" as=\"geometry\"/></mxCell>";
    let holder = lab("a", "shape=cube;flipH=1;container=1;", "", 100.0, 100.0, 120.0, 80.0);
    let doc = reopen(&String::from_utf8(file_of(&format!("{holder}{member}"))).unwrap());
    let written = style_of(&saved(&doc), &format!("s{}", named(&doc)[0].id));
    assert!(written.contains("shape=stencil(") && !written.contains("shape=cube"), "{written}");
}

/// A resize and a new fill are cell writes that leave the outline the figure's: the save still writes the name, with the new size and fill.
#[test]
fn an_outline_draw_io_draws_itself_resized_and_filled_keeps_its_name() {
    for (name, style, values) in OWN_OUTLINES {
        let (mut s, _dir, _) = opened("own.drawio", &file_of(&lab("a", style, "", 100.0, 100.0, 120.0, 80.0)));
        let (id, page) = first_shape(&s);
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "Width", "formula": "2.4"}));
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "Height", "formula": "0.5"}));
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "FillForegnd", "formula": "RGB(255,204,0)"}));
        let doc = s.document().unwrap();
        let xml = saved(doc);
        let cell = cell_of(doc);
        let written = style_of(&xml, &cell);
        assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some(name), "{written}");
        for (key, value) in values {
            assert_eq!(key_of(&xml, &cell, key).as_deref(), Some(*value), "{written}");
        }
        if name != "curlyBracket" {
            assert_eq!(key_of(&xml, &cell, "fillColor").as_deref(), Some("#FFCC00"), "{written}");
        }
        let element = crate::drawio_save_shapes::cell(&xml, &cell);
        assert!(element.contains("width=\"240\"") && element.contains("height=\"50\""), "the new size: {element}");
    }
}

/// An outline changed in DiaCraft is written with its own outline and without the draw.io name, so that draw.io does not draw the figure over it.
#[test]
fn an_outline_draw_io_draws_itself_with_an_edited_row_is_written_as_its_own_outline() {
    for (name, style, _) in OWN_OUTLINES {
        let (mut s, _dir, _) = opened("own.drawio", &file_of(&lab("a", style, "", 100.0, 100.0, 120.0, 80.0)));
        let (id, page) = first_shape(&s);
        // The first row of each is a MoveTo, none of whose points is at 0.1 of the height from the top (the folders' is 14 px down the 80, the rounded lifeline's 12).
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "Geometry1.Y1", "formula": "Height*0.9"}));
        let doc = s.document().unwrap();
        let xml = saved(doc);
        let written = style_of(&xml, &cell_of(doc));
        assert!(!written.contains(&format!("shape={name}")), "{written}");
        assert!(written.contains("shape=stencil("), "{written}");
        for key in [
            "arrowWidth=",
            "arrowSize=",
            "size=",
            "jettyWidth=",
            "tabHeight=",
            "folderSymbol=",
            "boundedLbl=",
            "darkOpacity=",
            "pointerEvents=",
            "position=",
            "perimeter=",
            "participant=",
            "lifelineMirror=",
        ] {
            assert!(!written.contains(&format!(";{key}")), "no value of the figure: {written}");
        }
    }
}

/// Makes the outline of the first shape of the page the plain box; `as_older` also takes away the mark of a figure, which an older version did not write.
fn make_the_box(session: &mut Session, as_older: bool) {
    let edited = session.edit("outline", |d| {
        let part = Arc::make_mut(d.pages.get_mut(0).expect("a page"));
        let shape = Arc::make_mut(part.shapes.get_mut(0).expect("a shape"));
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.sections.retain(|s| s.name.as_str() != "Geometry");
        for section in sheet.sections.iter_mut().filter(|s| as_older && s.name.as_str() == "User") {
            Arc::make_mut(section).rows.retain(|row| row.name.as_deref() != Some(diacraft_mxfile::library::FIGURE_ROW));
        }
        let mut section = Section::new("Geometry", Some(0));
        let corners =
            [("MoveTo", "0", "0"), ("LineTo", "Width", "0"), ("LineTo", "Width", "Height"), ("LineTo", "0", "Height"), ("LineTo", "0", "0")];
        for (ix, (kind, x, y)) in corners.into_iter().enumerate() {
            let mut row = Row { ix: Some(u32::try_from(ix + 1).unwrap()), row_type: Some(Arc::from(kind)), ..Row::default() };
            row.put_cell(&CellName::new("X"), Cell::with_formula(x, None)).unwrap();
            row.put_cell(&CellName::new("Y"), Cell::with_formula(y, None)).unwrap();
            section.rows.push(Arc::new(row));
        }
        sheet.sections.push(Arc::new(section));
        Ok(())
    });
    edited.unwrap();
}

/// An outline made the box in DiaCraft is that box, not the figure: a stand-in's box goes back by its name, a figure's does not.
#[test]
fn an_outline_draw_io_draws_itself_made_the_box_is_written_as_the_box() {
    let (mut s, _dir, _) = opened("own.drawio", &file_of(&lab("a", "shape=cloud;", "", 100.0, 100.0, 120.0, 80.0)));
    make_the_box(&mut s, false);
    let doc = s.document().unwrap();
    let written = style_of(&saved(doc), &cell_of(doc));
    assert!(!written.contains("shape=cloud"), "{written}");
    assert!(written.contains("rounded=0"), "the box: {written}");
}

/// A drawing an older version made holds these shapes as boxes that keep their names. Such a box is still a stand-in: the save writes the name, so that draw.io draws the shape.
#[test]
fn a_box_that_an_older_version_kept_for_an_outline_is_saved_by_its_name() {
    for name in ["cloud", "singleArrow", "doubleArrow", "curlyBracket", "module", "folder", "cube", "umlFrame", "callout", "umlLifeline"] {
        let (mut s, _dir, _) = opened("own.drawio", &file_of(&lab("a", &format!("shape={name};html=1;"), "", 100.0, 100.0, 120.0, 80.0)));
        make_the_box(&mut s, true);
        let doc = s.document().unwrap();
        let (xml, cell) = (saved(doc), cell_of(doc));
        assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some(name), "{}", style_of(&xml, &cell));
    }
}

/// Sets each of `cells` of the first shape to 1 and gives the style its save writes.
fn style_with_flags(style: &str, cells: &[&str]) -> String {
    let (mut s, _dir, _) = opened("own.drawio", &file_of(&lab("a", style, "", 100.0, 100.0, 120.0, 80.0)));
    let (id, page) = first_shape(&s);
    for cell in cells {
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": cell, "formula": "1"}));
    }
    let doc = s.document().unwrap();
    style_of(&saved(doc), &cell_of(doc))
}

/// A line or a fill taken from one part alone has no key in draw.io's style, so the shape is written as its own outline; taken from every part, it is the style's `none`.
#[test]
fn a_part_of_a_figure_without_its_line_or_its_fill_is_not_drawn_again_after_a_save() {
    for (style, cell) in [
        ("shape=cube;", "Geometry2.NoLine"),
        ("shape=folder;folderSymbol=triangle;", "Geometry2.NoLine"),
        ("shape=umlFrame;", "Geometry1.NoLine"),
        ("shape=umlLifeline;", "Geometry2.NoLine"),
        ("shape=umlLifeline;lifelineMirror=1;", "Geometry2.NoFill"),
    ] {
        let written = style_with_flags(style, &[cell]);
        assert!(written.contains("shape=stencil("), "{style} {cell}: {written}");
    }
    let written = style_with_flags("shape=cube;", &["Geometry1.NoLine", "Geometry2.NoLine"]);
    assert!(written.contains("shape=cube;") && written.contains("strokeColor=none"), "{written}");
    let written = style_with_flags("shape=cube;", &["Geometry1.NoFill"]);
    assert!(written.contains("shape=cube;") && written.contains("fillColor=none"), "the edges have no fill to take: {written}");
}

/// A connector that stops on the painted outline of a cloud, on the ellipse of an older one, on the body of a callout or on the stem of a lifeline stops there again after a save and a reopen: the save says
/// the perimeter beside the name.
#[test]
fn a_connector_stops_where_it_did_on_an_outline_draw_io_draws_itself_after_a_save() {
    for style in [
        "ellipse;shape=cloud;whiteSpace=wrap;html=1;perimeter=cloudPerimeter;",
        "ellipse;shape=cloud;whiteSpace=wrap;html=1;",
        "shape=callout;whiteSpace=wrap;html=1;perimeter=calloutPerimeter;",
        "shape=umlLifeline;whiteSpace=wrap;html=1;perimeter=lifelinePerimeter;size=20;",
    ] {
        let cells =
            [lab("a", style, "", 100.0, 100.0, 120.0, 80.0), lab("b", "", "", 300.0, 400.0, 80.0, 40.0), link("e", "html=1;", "a", "b")].concat();
        let begin = |doc: &Document| {
            let connector = shapes(doc).into_iter().find(|s| s.sheet.cells.get("BeginX").is_some()).expect("a connector");
            (number(&connector, "BeginX"), number(&connector, "BeginY"))
        };
        let first = reopen(&String::from_utf8(file_of(&cells)).unwrap());
        let again = reopen(&saved(&first));
        let (before, after) = (begin(&first), begin(&again));
        assert!((before.0 - after.0).abs() < 1e-3 && (before.1 - after.1).abs() < 1e-3, "{style}: {before:?}, then {after:?}");
    }
}

/// A rounded arrow and a rounded bracket keep their rounding when saved by name: draw.io's `arcSize` of a polygon is the corner's px twice over.
#[test]
fn a_rounded_outline_draw_io_draws_itself_keeps_its_rounding_by_name() {
    for style in ["shape=singleArrow;rounded=1;arcSize=30;", "shape=doubleArrow;rounded=1;", "shape=curlyBracket;rounded=1;arcSize=16;"] {
        let (s, _dir, _) = opened("own.drawio", &file_of(&lab("a", style, "", 100.0, 100.0, 120.0, 80.0)));
        let doc = s.document().unwrap();
        let before = number(&named(doc)[0], "Rounding");
        let xml = saved(doc);
        let cell = cell_of(doc);
        let written = style_of(&xml, &cell);
        assert_eq!(key_of(&xml, &cell, "rounded").as_deref(), Some("1"), "{written}");
        let back = reopen(&xml);
        let again = named(&back);
        assert_eq!(again.len(), 1, "{written}");
        assert!((number(&again[0], "Rounding") - before).abs() < 1e-9, "{written}");
    }
    // A folder keeps its own `arcSize`, a share: its corners are rows, and no `Rounding` of the shape says it in px.
    let (mut s, _dir, _) = opened("own.drawio", &file_of(&lab("a", "shape=folder;rounded=1;arcSize=0.2;", "", 100.0, 100.0, 120.0, 80.0)));
    let written = style_of(&saved(s.document().unwrap()), &cell_of(s.document().unwrap()));
    assert_eq!((written.matches("rounded=").count(), written.matches("arcSize=").count()), (1, 1), "{written}");
    // A `Rounding` given to it in DiaCraft rounds its tab too, which draw.io's folder never does: it is written as its own outline.
    let (id, page) = first_shape(&s);
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "Rounding", "formula": "0.05"}));
    let written = style_of(&saved(s.document().unwrap()), &cell_of(s.document().unwrap()));
    assert!(written.contains("shape=stencil(") && !written.contains("shape=folder"), "{written}");
    // Not rounded, it says nothing of it.
    let (s, _dir, _) = opened("own.drawio", &file_of(&lab("a", "shape=singleArrow;", "", 100.0, 100.0, 120.0, 80.0)));
    let doc = s.document().unwrap();
    let xml = saved(doc);
    assert_eq!(key_of(&xml, &cell_of(doc), "rounded"), None, "{}", style_of(&xml, &cell_of(doc)));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------: the label of an outline that draw.io lays out in a part of it

/// A cube, a folder, a frame, a callout and a lifeline whose label draw.io lays out on the front, in the body, in the tab and in the head, mirrored and with the text on its side too.
const BOUNDED: [&str; 14] = [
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
            let (xml, saved) = crate::drawio_save_shapes::save(&doc);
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

/// A frame whose body has the fill of its tab is drawn so, and written as its own outline: draw.io's `umlFrame` fills its body by a key the reader does not keep.
#[test]
fn a_uml_frame_with_a_filled_body_is_written_as_its_own_outline_with_its_label_in_its_tab() {
    let style = "shape=umlFrame;fillColor=#FF0000;swimlaneFillColor=#FF0000;whiteSpace=wrap;html=1;";
    let (s, _dir, _) = opened("frame.drawio", &file_of(&lab("a", style, "sd", 100.0, 100.0, 300.0, 200.0)));
    let doc = s.document().unwrap();
    let (xml, cell) = (saved(doc), cell_of(doc));
    let written = style_of(&xml, &cell);
    assert!(written.contains("shape=stencil(") && !written.contains("umlFrame"), "{written}");
    assert_eq!(margins_written(&xml, &named(doc)[0]), ["2", "242", "2", "172"].map(|px| Some(px.to_owned())), "{written}");
}

/// A cube turned inside its box (UML's node) is written as its own outline, with its label said by margins where draw.io showed it.
#[test]
fn a_cube_turned_by_a_direction_has_its_label_on_its_turned_front_after_a_save() {
    let style = "shape=cube;size=10;direction=south;boundedLbl=1;whiteSpace=wrap;html=1;";
    let (s, _dir, _) = opened("node.drawio", &file_of(&lab("a", style, "Node", 100.0, 100.0, 120.0, 80.0)));
    let doc = s.document().unwrap();
    let id = format!("s{}", shapes(doc)[0].id);
    let xml = saved(doc);
    let written = style_of(&xml, &id);
    assert!(written.contains("shape=stencil("), "{written}");
    for (key, want) in [("spacingLeft", "2"), ("spacingRight", "12"), ("spacingTop", "12"), ("spacingBottom", "2")] {
        assert_eq!(key_of(&xml, &id, key).as_deref(), Some(want), "{key}: {written}");
    }
}
