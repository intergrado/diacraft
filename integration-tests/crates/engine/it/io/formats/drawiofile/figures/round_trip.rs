//! The shapes draw.io draws itself, opened, saved and opened again: by their name, with the values that drew them.

use std::sync::Arc;

use diacraft_doc::{Section, Shape};
use diacraft_engine::Session;

use crate::check_session;
use crate::io::formats::drawiofile::drawio_library::{
    MARKS, cases, cell_of, counted, file_of, has_own_outline, is_instance_of, lab, named, number, opened, saved, text, user,
};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, style_of};

/// draw.io's own style of the actor (the UML palette's): a stick figure with its label under it.
const UML_ACTOR: &str = "shape=umlActor;verticalLabelPosition=bottom;verticalAlign=top;html=1;outlineConnect=0;";

/// The outlines draw.io draws itself that the reader draws as their own `Geometry`: the name, a style with values of its own, and the values a save writes back.
pub(crate) const OWN_OUTLINES: [(&str, &str, Values); 16] = [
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

/// The keys and values a save writes back beside a name.
pub(crate) type Values = &'static [(&'static str, &'static str)];

/// The ids of the first named shape of the open drawing and of its page.
pub(crate) fn first_shape(session: &Session) -> (u32, u32) {
    let doc = session.document().unwrap();
    (named(doc)[0].id, doc.first_foreground_page().unwrap().id)
}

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

/// The `Geometry` sections of a shape's own sheet, in order.
pub(crate) fn own_geometry(shape: &Shape) -> Vec<Arc<Section>> {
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
