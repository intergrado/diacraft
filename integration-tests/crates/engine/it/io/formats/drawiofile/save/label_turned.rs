//! A shape whose label is half a turn or three quarters against its box is saved as `.drawio` with both flips changed and half a turn more, which draws the same and reads as it does here.
//! Beside it the places of labels that turns and flips of a shape or its group must keep.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{Pose, shape_corners, text_block_place};
use diacraft_geom::kurbo::{PathEl, Size};
use serde_json::{Value, json};

use crate::io::formats::drawiofile::drawio_container_members::red_picture;
use crate::io::formats::drawiofile::drawio_save_labels::{doc_of, file_on, open, saying};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, save, style_of};
use crate::io::formats::drawiofile::save::drawio_save_reopen::text_room;
use crate::run;
use crate::support::native_common::Dir;

/// The corners of the room a shape's text is set in and of its box, sorted, and the way its text runs.
type Looks = (Vec<(f64, f64)>, Vec<(f64, f64)>, f64);

/// A file's cells, the commands run on its first shape, and the text of the shape that is looked at.
type Kept<'a> = (&'static str, String, &'a [(&'static str, Value)], &'static str);

/// A vertex `id` of the first layer (or of `parent`) with `style` and the label `value`, at (`x`, `y`) px, `w` by `h`.
fn vertex(id: &str, parent: &str, style: &str, value: &str, (x, y, w, h): (f64, f64, f64, f64)) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"{value}\" style=\"{style}\" vertex=\"1\" parent=\"{parent}\"><mxGeometry x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" as=\"geometry\"/></mxCell>"
    )
}

/// The group `g` of `members`, 400 by 300 px.
fn group(members: &str) -> String {
    format!("{}{members}", vertex("g", "1", "group", "", (100.0, 100.0, 400.0, 300.0)).replace("vertex=\"1\"", "vertex=\"1\" connectable=\"0\""))
}

/// What a person sees of the shape whose text is `text`: the corners of the room its text is set in ([`text_room`]) and of its box, sorted, and the way its text runs, in degrees from 0
/// to 360. The room, not the block: a smaller block is written as margins.
fn looks(doc: &Document, text: &str) -> Looks {
    let (page, id) = (doc.pages.get(0).expect("a page").id, saying(doc, text).id);
    let runs = text_block_place(doc, page, id).expect("a text block").direction.to_degrees().rem_euclid(360.0);
    let mut corners: Vec<(f64, f64)> = shape_corners(doc, page, id)
        .expect("the corners")
        .iter()
        .map(|p| ((p.0 * 1000.0).round() / 1000.0, (p.1 * 1000.0).round() / 1000.0))
        .collect();
    corners.sort_by(|a, b| a.partial_cmp(b).expect("numbers"));
    (text_room(doc, page, id), corners, runs)
}

/// The points of the first `Geometry` section of shape `id` of the first page on the page, hundredths of an inch, sorted, each once.
pub(crate) fn outline_on_page(doc: &Document, id: u32) -> Vec<(f64, f64)> {
    let page = doc.pages.get(0).expect("a page").id;
    let at = doc.find_shape(Owner::Page(page), id).expect("the shape");
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(at);
    let number = |addr: CellAddr| {
        let found = res.resolve(&sheet, &addr);
        let found = found.and_then(|f| if f.value.cell.is_none() { res.root_standin(&sheet, &addr, &f) } else { Some(f) });
        found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap_or(0.0)
    };
    let n = |name: &str| number(CellAddr::direct(name));
    let pose = Pose {
        pin: (n("PinX"), n("PinY")),
        loc: (n("LocPinX"), n("LocPinY")),
        angle: n("Angle"),
        flip_x: n("FlipX") != 0.0,
        flip_y: n("FlipY") != 0.0,
    };
    let key = res.effective_sections(&sheet, "Geometry").unwrap_or_default().into_iter().next().expect("a section");
    let rows = res.effective_rows(&sheet, &key).expect("rows");
    let (geometry, _) = diacraft_render::geom_rows(&rows);
    let built = diacraft_geom::build_paths(&geometry, Size::new(n("Width"), n("Height"))).expect("a path");
    let mut out: Vec<(f64, f64)> = built
        .stroke
        .elements()
        .iter()
        .filter_map(|element| match *element {
            PathEl::MoveTo(p) | PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => Some(pose.up((p.x, p.y))),
            PathEl::ClosePath => None,
        })
        .map(|p| ((p.0 * 100.0).round() / 100.0, (p.1 * 100.0).round() / 100.0))
        .collect();
    out.sort_by(|a, b| a.partial_cmp(b).expect("numbers"));
    out.dedup();
    out
}

/// The points of the outline of the shape whose text is `text`.
fn outline(doc: &Document, text: &str) -> Vec<(f64, f64)> {
    outline_on_page(doc, saying(doc, text).id)
}

#[track_caller]
fn same(a: &Looks, b: &Looks, what: &str) {
    let close = |p: &[(f64, f64)], q: &[(f64, f64)]| {
        p.len() == q.len() && p.iter().zip(q).all(|(p, q)| (p.0 - q.0).abs() < 0.006 && (p.1 - q.1).abs() < 0.006)
    };
    assert!(close(&a.0, &b.0), "{what}: the text room: {:?} is not {:?}", b.0, a.0);
    assert!(close(&a.1, &b.1), "{what}: the box: {:?} is not {:?}", b.1, a.1);
    let turn = (a.2 - b.2).rem_euclid(360.0);
    assert!(turn.min(360.0 - turn) < 0.05, "{what}: the text runs {} and ran {}", b.2, a.2);
}

fn page_of(session: &Session) -> u32 {
    doc_of(session).pages.get(0).expect("a page").id
}

fn set(session: &mut Session, id: u32, cell: &str, formula: &str) {
    let page = page_of(session);
    run(session, "sheet.set_cell", json!({"id": id, "page": page, "cell": cell, "formula": formula}));
}

/// Lays the text block of shape `id` over its box, a quarter turned, so that a label that reads up or down fills the box.
fn block_on_its_side(session: &mut Session, id: u32) {
    for (cell, formula) in [
        ("TxtWidth", "Height*1"),
        ("TxtHeight", "Width*1"),
        ("TxtPinX", "Width*0.5"),
        ("TxtPinY", "Height*0.5"),
        ("TxtLocPinX", "TxtWidth*0.5"),
        ("TxtLocPinY", "TxtHeight*0.5"),
    ] {
        set(session, id, cell, formula);
    }
}

/// A drawing opened from a file with an ellipse "E" and a picture "P", with a right triangle "T" and a Decision "D" dropped on it, each 1 by 1 in.
fn four_shapes() -> (Session, Dir) {
    let picture = format!("shape=image;html=1;image={}", red_picture());
    let cells =
        [vertex("e", "1", "ellipse;html=1;", "E", (100.0, 100.0, 100.0, 100.0)), vertex("p", "1", &picture, "P", (300.0, 100.0, 100.0, 100.0))]
            .concat();
    let (mut session, dir) = open(&file_on(&cells));
    for (master, text, x) in [("right_triangle", "T", 5.0), ("decision", "D", 7.0)] {
        let page = page_of(&session);
        let made = run(&mut session, "shape.drop", json!({"master": master, "page": page, "x": x, "y": 5.0}));
        let id = u32::try_from(made["id"].as_u64().expect("an id")).expect("an id");
        run(&mut session, "shape.set_text", json!({"id": id, "text": text}));
        set(&mut session, id, "Width", "1 in");
        set(&mut session, id, "Height", "1 in");
    }
    (session, dir)
}

#[test]
fn a_label_turned_half_round_or_three_quarters_is_saved_with_two_flips_and_half_a_turn() {
    for (turn, horizontal) in [("180 deg", None), ("270 deg", Some("0"))] {
        let (mut session, _dir) = four_shapes();
        let texts = ["E", "P", "T", "D"];
        for text in texts {
            let id = saying(doc_of(&session), text).id;
            set(&mut session, id, "TxtAngle", turn);
            if horizontal.is_some() {
                block_on_its_side(&mut session, id);
            }
        }
        let doc = doc_of(&session);
        let was: Vec<_> = texts.iter().map(|text| looks(doc, text)).collect();
        let (xml, saved) = save(doc);
        assert!(saved.written.notes.iter().all(|n| n.class != "drawio_write_text_moved"), "{turn}: {:?}", saved.written.notes);
        for text in texts {
            let id = format!("s{}", saying(doc, text).id);
            let style = style_of(&xml, &id);
            assert_eq!(key_of(&xml, &id, "flipH").as_deref(), Some("1"), "{turn} {text}: {style}");
            assert_eq!(key_of(&xml, &id, "flipV").as_deref(), Some("1"), "{turn} {text}: {style}");
            assert_eq!(key_of(&xml, &id, "rotation").as_deref(), Some("180"), "{turn} {text}: {style}");
            assert_eq!(key_of(&xml, &id, "horizontal").as_deref(), horizontal, "{turn} {text}: {style}");
        }
        assert!(style_of(&xml, &format!("s{}", saying(doc, "T").id)).contains("shape=stencil("), "the triangle is a stencil");
        let again = reopen(&xml);
        for (text, was) in texts.iter().zip(&was) {
            same(was, &looks(&again, text), &format!("{turn} {text}"));
        }
        for text in ["T", "D"] {
            assert_eq!(outline(&again, text), outline(doc, text), "{turn} {text}: the outline");
        }
    }
}

/// Under one flip `TxtAngle` counts the other way round: a quarter turn then stands three quarters against the box as the box is written, and is said the other way too.
#[test]
fn a_quarter_turn_under_one_flip_stands_three_quarters_against_its_box() {
    let (mut session, _dir) = four_shapes();
    let t = saying(doc_of(&session), "T").id;
    set(&mut session, t, "FlipX", "1");
    set(&mut session, t, "TxtAngle", "90 deg");
    block_on_its_side(&mut session, t);
    let doc = doc_of(&session);
    let (was, was_outline) = (looks(doc, "T"), outline(doc, "T"));
    let (xml, saved) = save(doc);
    assert!(saved.written.notes.iter().all(|n| n.class != "drawio_write_text_moved"), "{:?}", saved.written.notes);
    let id = format!("s{t}");
    let style = style_of(&xml, &id);
    assert_eq!(key_of(&xml, &id, "flipH"), None, "{style}");
    assert_eq!(key_of(&xml, &id, "flipV").as_deref(), Some("1"), "{style}");
    assert_eq!(key_of(&xml, &id, "rotation").as_deref(), Some("180"), "{style}");
    assert_eq!(key_of(&xml, &id, "horizontal").as_deref(), Some("0"), "{style}");
    let again = reopen(&xml);
    same(&was, &looks(&again, "T"), "one flip");
    assert_eq!(outline(&again, "T"), was_outline, "the outline");
}

/// draw.io turns no members with their group: a group with members whose label is turned half round keeps its pose and is counted.
#[test]
fn a_group_with_members_with_a_turned_label_is_counted() {
    let (mut session, _dir) = four_shapes();
    let ids = [saying(doc_of(&session), "E").id, saying(doc_of(&session), "T").id];
    let made = run(&mut session, "shape.group", json!({"ids": ids}));
    let g = u32::try_from(made["id"].as_u64().expect("a group")).expect("an id");
    run(&mut session, "shape.set_text", json!({"id": g, "text": "G"}));
    set(&mut session, g, "TxtAngle", "180 deg");
    let (xml, saved) = save(doc_of(&session));
    assert!(saved.written.notes.iter().any(|n| n.class == "drawio_write_text_moved"), "{:?}", saved.written.notes);
    let id = format!("s{g}");
    assert_eq!(key_of(&xml, &id, "rotation"), None, "{}", style_of(&xml, &id));
    assert_eq!((key_of(&xml, &id, "flipH"), key_of(&xml, &id, "flipV")), (None, None), "{}", style_of(&xml, &id));
}

/// The places that stay through a save: an annotation inside a turned group, the label outside a flipped group's member, an annotation flipped by the Flip commands, and a heading on
/// its side whose words do not wrap and fit it.
#[test]
fn labels_of_turned_and_flipped_shapes_stay_where_they_were_through_a_save() {
    let annotation = "shape=mxgraph.flowchart.annotation_2;align=left;labelPosition=right;html=1;whiteSpace=wrap;";
    let below = "verticalLabelPosition=bottom;verticalAlign=top;html=1;";
    let cases: [Kept<'_>; 4] = [
        (
            "an annotation in a turned group",
            group(&vertex("a", "g", annotation, "note", (20.0, 40.0, 50.0, 100.0))),
            &[("shape.rotate", json!({"angle": 90}))],
            "note",
        ),
        (
            "a label below a member of a flipped group",
            group(&vertex("a", "g", below, "below", (20.0, 40.0, 100.0, 60.0))),
            &[("shape.flip", json!({"axis": "vertical"}))],
            "below",
        ),
        (
            "an annotation flipped by the commands",
            vertex("a", "1", annotation, "note", (100.0, 100.0, 50.0, 100.0)),
            &[("shape.flip", json!({"axis": "horizontal"})), ("shape.flip", json!({"axis": "vertical"}))],
            "note",
        ),
        ("words on their side that do not wrap", vertex("a", "1", "horizontal=0;html=1;", "Side", (100.0, 100.0, 50.0, 100.0)), &[], "Side"),
    ];
    for (what, cells, commands, text) in cases {
        let (mut session, _dir) = open(&file_on(&cells));
        let target = doc_of(&session).pages.get(0).expect("a page").shapes.iter().next().expect("a shape").id;
        for (command, params) in commands {
            let mut params = params.clone();
            params["ids"] = json!([target]);
            run(&mut session, command, params);
        }
        let doc = doc_of(&session);
        let was = looks(doc, text);
        let (xml, _) = save(doc);
        same(&was, &looks(&reopen(&xml), text), what);
    }
}
