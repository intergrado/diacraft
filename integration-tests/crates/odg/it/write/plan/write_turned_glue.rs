//! **A connector glued to a side of a turned callout, 3-D scene or framed text box names that side** (the bullet on objects written again, item 7; vectors with
//! a turn): a callout and a scene stand upright in the markup, so the glue id is that of the side a row faces once the turn and the flips of the page are on it, while the frame of a text box
//! says its turn itself. Read back, each connector is on its row. In a group, the turn and the flips are those the page shows.
//!
//! `ODGSPLICEFLIP_OUT` names a folder into which some of the files are written, for a look by LibreOffice.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Shape, Value};
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::write::plan::write_core::{Open, num_of, open, real, shape_mut};
use crate::write::plan::write_splice_flip::{attr, drawing, element, flips, id_of, keep_for_a_look, same_turn, saved, start_tag};
use crate::write::plan::write_splice_flip2::{content, with};
use crate::write::shapes::write_new::{connector as new_connector, glue, push_shape};

/// A callout 2 by 1 in.
const CALLOUT: &str = r#"<draw:caption draw:style-name="gr1" draw:layer="layout" draw:name="Q" xml:id="q" draw:id="q" svg:x="3in" svg:y="3in" svg:width="2in" svg:height="1in" draw:caption-point-x="-0.5in" draw:caption-point-y="2in"><text:p>CAP</text:p></draw:caption>"#;

/// A 3-D scene of one box seen straight on, in a frame 2 by 1 in.
const SCENE: &str = r##"<dr3d:scene draw:style-name="gr1" draw:layer="layout" draw:name="Q" xml:id="q" draw:id="q" svg:x="3in" svg:y="3in" svg:width="2in" svg:height="1in" dr3d:projection="parallel"><dr3d:cube draw:style-name="gr1" dr3d:min-edge="(-2000 -1000 -500)" dr3d:max-edge="(2000 1000 500)"/></dr3d:scene>"##;

/// A text box beside an image map, 2 by 1 in.
const TEXT_BOX: &str = r#"<draw:frame draw:style-name="gr1" draw:layer="layout" draw:name="Q" xml:id="q" draw:id="q" svg:x="3in" svg:y="3in" svg:width="2in" svg:height="1in"><draw:text-box><text:p>T</text:p></draw:text-box><draw:image-map><draw:area-rectangle svg:x="0cm" svg:y="0cm" svg:width="1cm" svg:height="1cm" xlink:href="https://example.org/" xlink:type="simple"/></draw:image-map></draw:frame>"#;

/// The other member of a group.
const BESIDE: &str =
    r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="B" svg:x="3in" svg:y="5in" svg:width="2in" svg:height="1in"/>"#;

/// The turns tried, in degrees, each with the quarter turns it counts as: the nearest, and at half way the one below it.
const TURNS: [(f64, usize); 12] =
    [(0.0, 0), (30.0, 0), (45.0, 0), (46.0, 1), (90.0, 1), (100.0, 1), (135.0, 1), (180.0, 2), (225.0, 2), (270.0, 3), (315.0, 3), (-30.0, 0)];

const FLIPS: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)];

/// **The glue ids of the rows 0 to 3** (the shape's own top, left, bottom and right), worked out by hand: for 0 to 3 quarter turns counterclockwise, and for no flip, `FlipX`, `FlipY` and both, as
/// [`FLIPS`] has them. An id is the side of the page the row faces: 0 the top, 1 the right, 2 the bottom, 3 the left.
const SIDES: [[[&str; 4]; 4]; 4] = [
    [["0", "3", "2", "1"], ["0", "1", "2", "3"], ["2", "3", "0", "1"], ["2", "1", "0", "3"]],
    [["3", "2", "1", "0"], ["3", "0", "1", "2"], ["1", "2", "3", "0"], ["1", "0", "3", "2"]],
    [["2", "1", "0", "3"], ["2", "3", "0", "1"], ["0", "1", "2", "3"], ["0", "3", "2", "1"]],
    [["1", "0", "3", "2"], ["1", "2", "3", "0"], ["3", "0", "1", "2"], ["3", "2", "1", "0"]],
];

/// The poses of a group and of the member in it, and what the page shows of the member: the quarter turns its turn counts as and the place of its flips in [`FLIPS`].
const MEMBERS: [(Posed, Posed, usize, usize); 8] = [
    ((0.0, (0.0, 0.0)), (90.0, (0.0, 0.0)), 1, 0),
    ((0.0, (0.0, 0.0)), (200.0, (1.0, 0.0)), 2, 1),
    ((90.0, (0.0, 0.0)), (90.0, (0.0, 0.0)), 2, 0),
    ((90.0, (0.0, 0.0)), (-90.0, (0.0, 1.0)), 0, 2),
    ((30.0, (0.0, 0.0)), (30.0, (0.0, 0.0)), 1, 0),
    ((0.0, (1.0, 0.0)), (90.0, (0.0, 0.0)), 3, 1),
    ((90.0, (1.0, 0.0)), (90.0, (1.0, 0.0)), 0, 0),
    ((180.0, (0.0, 1.0)), (-90.0, (1.0, 0.0)), 3, 3),
];

/// A turn in degrees and the flips beside it.
type Posed = (f64, (f64, f64));

/// Connectors `C0` to `C3`, each glued by its end to the row of its number of the shape `q`, whose points the file names as an upright shape's.
fn connectors() -> String {
    let ends = [("0", 4.0, 3.0), ("3", 3.0, 3.5), ("2", 4.0, 4.0), ("1", 5.0, 3.5)];
    let made = ends.iter().enumerate().map(|(row, (id, x, y))| {
        let (hx, hy) = ((x * 2540.0) as i32, (y * 2540.0) as i32);
        format!(
            r#"<draw:connector draw:style-name="gr1" draw:layer="layout" draw:name="C{row}" draw:type="line" svg:x1="1cm" svg:y1="1cm" svg:x2="{x}in" svg:y2="{y}in" draw:end-shape="q" draw:end-glue-point="{id}" svg:d="M 1000 1000 L {hx} {hy}" svg:viewBox="0 0 {} {}"><text:p/></draw:connector>"#,
            hx - 999,
            hy - 999
        )
    });
    made.collect()
}

/// The glue ids of the connectors `C0` to `C3` in the markup.
fn ids_in(content: &str) -> Vec<String> {
    (0..4).map(|row| attr(start_tag(&element(content, &format!("C{row}"))), "draw:end-glue-point").expect("a glue point")).collect()
}

/// The row each connection of the page is to, in the order of the connectors.
fn rows_in(doc: &Document) -> Vec<Option<u32>> {
    let page = doc.pages.get(0).unwrap();
    page.connects.iter().map(|c| c.to_part.and_then(|part| part.checked_sub(100))).collect()
}

/// The shape of `name`, at the top of the page or in a group there.
fn shape_of<'a>(doc: &'a Document, name: &str) -> &'a Shape {
    let top = &doc.pages.get(0).unwrap().shapes;
    let inside = top.iter().flat_map(|s| s.children.iter());
    top.iter().chain(inside).find(|s| s.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape {name}"))
}

/// Gives the member `Q` of the group `group` a turn and flips of its own.
fn turn_member(doc: &mut Document, group: u32, turn: f64, flip: (f64, f64)) {
    put_in_member(doc, group, &[("Angle", turn), ("FlipX", flip.0), ("FlipY", flip.1)]);
}

/// Puts numbers into cells of the member `Q` of the group `group`.
fn put_in_member(doc: &mut Document, group: u32, cells: &[(&str, f64)]) {
    let members = &mut shape_mut(doc, 0, group).children;
    let at = members.iter().position(|s| s.name_u.as_deref() == Some("Q")).expect("the member");
    let sheet = Arc::make_mut(&mut Arc::make_mut(members.get_mut(at).expect("the member")).sheet);
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&value.to_string())));
    }
}

fn assert_pose(shape: &Shape, turn: f64, flip: (f64, f64), what: &str) {
    same_turn(num_of(shape, "Angle"), turn, what);
    assert_eq!(flips(shape), flip, "{what}: the flips");
}

/// What `doc` is written as over the file it was opened from, and as a copy: each file, with what it reads back as.
#[track_caller]
fn both_routes(o: &Open, doc: &Document, what: &str) -> [(String, String, Document); 2] {
    let (written, back) = saved(o, doc);
    if what.ends_with("turned 90 with the flips (0.0, 0.0)") {
        keep_for_a_look(&format!("{}.odg", what.replace(' ', "_")), &written.bytes);
    }
    let copy = write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{what}: the copy was refused: {e}"));
    let (read_copy, report) = read(&copy.bytes, &Limits::default()).unwrap_or_else(|e| panic!("{what}: the copy did not read: {e}"));
    let again = real(&read_copy, &copy.bytes, &report.index).unwrap_or_else(|e| panic!("{what}: the copy was not saved again: {e}"));
    assert!(!again.edited, "{what}: a save of the copy with no edit is none");
    [(format!("{what}, the file"), content(&written.bytes), back.doc), (format!("{what}, a copy"), content(&copy.bytes), read_copy)]
}

/// Checks the ids and the rows of `C0` to `C3` on both routes, and gives what each route reads back.
#[track_caller]
fn assert_sides(o: &Open, doc: &Document, sides: [&str; 4], what: &str) -> Vec<(String, Document)> {
    let routes = both_routes(o, doc, what);
    let check = |(what, text, back): (String, String, Document)| {
        assert_eq!(ids_in(&text), sides, "{what}: the sides the rows face");
        assert_eq!(rows_in(&back), [Some(0), Some(1), Some(2), Some(3)], "{what}: the rows read back");
        (what, back)
    };
    routes.into_iter().map(check).collect()
}

#[test]
fn a_connector_of_a_turned_callout_or_scene_names_the_side_its_row_faces() {
    for (kind, shape) in [("callout", CALLOUT), ("scene", SCENE)] {
        let o = open(&drawing(&format!("{shape}{}", connectors())));
        assert_eq!(rows_in(&o.doc), [Some(0), Some(1), Some(2), Some(3)], "{kind}: the file as it is opened");
        for (degrees, quarters) in TURNS {
            for (at, flip) in FLIPS.into_iter().enumerate().filter(|(at, _)| (degrees, *at) != (0.0, 0)) {
                let what = format!("a {kind} turned {degrees} with the flips {flip:?}");
                let doc = with(&o, id_of(&o, "Q"), &[("Angle", degrees.to_radians()), ("FlipX", flip.0), ("FlipY", flip.1)]);
                for (what, back) in assert_sides(&o, &doc, SIDES[quarters][at], &what) {
                    assert_pose(shape_of(&back, "Q"), degrees.to_radians(), flip, &what);
                }
            }
        }
    }
}

/// The frame of a text box is written turned (`draw:transform`), and its points turn with it: the flips alone change what they are called.
#[test]
fn a_connector_of_a_turned_text_box_beside_an_image_map_follows_the_flips_alone() {
    let o = open(&drawing(&format!("{TEXT_BOX}{}", connectors())));
    for (degrees, _) in TURNS {
        for (at, flip) in FLIPS.into_iter().enumerate().filter(|(at, _)| (degrees, *at) != (0.0, 0)) {
            let what = format!("a text box turned {degrees} with the flips {flip:?}");
            let doc = with(&o, id_of(&o, "Q"), &[("Angle", degrees.to_radians()), ("FlipX", flip.0), ("FlipY", flip.1)]);
            for (what, back) in assert_sides(&o, &doc, SIDES[0][at], &what) {
                assert_pose(shape_of(&back, "Q"), degrees.to_radians(), flip, &what);
            }
        }
    }
}

/// A group of the callout, the scene or the text box `shape` and a rectangle, with the connectors beside it.
fn grouped(shape: &str) -> Open {
    open(&drawing(&format!(r#"<draw:g draw:name="G">{shape}{BESIDE}</draw:g>{}"#, connectors())))
}

#[test]
fn a_connector_of_a_member_of_a_turned_group_names_the_side_its_row_faces_on_the_page() {
    for (kind, shape) in [("callout", CALLOUT), ("scene", SCENE), ("text box", TEXT_BOX)] {
        let o = grouped(shape);
        for (degrees, quarters) in TURNS {
            for (at, flip) in FLIPS.into_iter().enumerate().filter(|(at, _)| (degrees, *at) != (0.0, 0)) {
                let what = format!("a {kind} in a group turned {degrees} with the flips {flip:?}");
                let doc = with(&o, id_of(&o, "G"), &[("Angle", degrees.to_radians()), ("FlipX", flip.0), ("FlipY", flip.1)]);
                let quarters = if kind == "text box" { 0 } else { quarters };
                for (what, back) in assert_sides(&o, &doc, SIDES[quarters][at], &what) {
                    assert_pose(shape_of(&back, "G"), degrees.to_radians(), flip, &format!("{what}: the group"));
                    assert_pose(shape_of(&back, "Q"), 0.0, (0.0, 0.0), &format!("{what}: the member"));
                    for name in ["PinX", "PinY", "Width", "Height"] {
                        let (is, was) = (num_of(shape_of(&back, "Q"), name), num_of(shape_of(&doc, "Q"), name));
                        assert!((is - was).abs() < 1e-6, "{what}: the member's {name} is {is} and was {was}");
                    }
                }
            }
        }
    }
}

/// A member with a turn and a flip of its own in a group with others: the page shows the group's turn and, the other way round beside one flip of the group, the member's.
#[test]
fn a_member_turned_in_its_own_group_is_named_by_the_turn_the_page_shows() {
    for (kind, shape) in [("callout", CALLOUT), ("scene", SCENE)] {
        let o = grouped(shape);
        for ((group, group_flip), (own, own_flip), quarters, at) in MEMBERS {
            let what = format!("a {kind} turned {own} with {own_flip:?} in a group turned {group} with {group_flip:?}");
            let mut doc = with(&o, id_of(&o, "G"), &[("Angle", group.to_radians()), ("FlipX", group_flip.0), ("FlipY", group_flip.1)]);
            turn_member(&mut doc, id_of(&o, "G"), own.to_radians(), own_flip);
            for (what, back) in assert_sides(&o, &doc, SIDES[quarters][at], &what) {
                assert_pose(shape_of(&back, "G"), group.to_radians(), group_flip, &format!("{what}: the group"));
                assert_pose(shape_of(&back, "Q"), own.to_radians(), own_flip, &format!("{what}: the member"));
            }
        }
    }
}

/// The file says the middle of a turned or flipped member and DiaCraft's data where its pin is in it: the pin comes back where the group has it.
#[test]
fn a_turned_member_whose_pin_is_off_its_middle_keeps_its_pin_and_its_sides() {
    for (kind, shape) in [("callout", CALLOUT), ("scene", SCENE), ("text box", TEXT_BOX)] {
        let o = grouped(shape);
        for ((group, group_flip), (own, own_flip), quarters, at) in MEMBERS {
            let what = format!("a {kind} with its pin off the middle, turned {own} with {own_flip:?} in a group turned {group} with {group_flip:?}");
            let mut doc = with(&o, id_of(&o, "G"), &[("Angle", group.to_radians()), ("FlipX", group_flip.0), ("FlipY", group_flip.1)]);
            turn_member(&mut doc, id_of(&o, "G"), own.to_radians(), own_flip);
            put_in_member(&mut doc, id_of(&o, "G"), &[("LocPinX", 0.25), ("LocPinY", 0.75)]);
            let quarters = if kind == "text box" { 0 } else { quarters };
            for (what, back) in assert_sides(&o, &doc, SIDES[quarters][at], &what) {
                assert_pose(shape_of(&back, "Q"), own.to_radians(), own_flip, &what);
                for name in ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height"] {
                    let (is, was) = (num_of(shape_of(&back, "Q"), name), num_of(shape_of(&doc, "Q"), name));
                    assert!((is - was).abs() < 1e-6, "{what}: the member's {name} is {is} and was {was}");
                }
            }
        }
    }
}

#[test]
fn a_callout_turned_again_and_back_names_its_sides_anew_and_the_turn_back_writes_the_files_own() {
    let o = open(&drawing(&format!("{CALLOUT}{}", connectors())));
    let was = content(&o.bytes);
    let turned = |o: &Open, degrees: f64| {
        let (written, back) = saved(o, &with(o, id_of(o, "Q"), &[("Angle", degrees.to_radians())]));
        Open { bytes: written.bytes, doc: back.doc, index: back.index }
    };
    let quarter = turned(&o, 90.0);
    keep_for_a_look("turned_glue_90.odg", &quarter.bytes);
    assert_eq!(ids_in(&content(&quarter.bytes)), SIDES[1][0]);
    let half = turned(&quarter, 180.0);
    keep_for_a_look("turned_glue_180.odg", &half.bytes);
    assert_eq!(ids_in(&content(&half.bytes)), SIDES[2][0]);
    assert_eq!(rows_in(&half.doc), [Some(0), Some(1), Some(2), Some(3)]);
    let upright = turned(&half, 0.0);
    let now = content(&upright.bytes);
    for row in 0..4 {
        let name = format!("C{row}");
        let ends = |text: &str| ["svg:x2", "svg:y2", "draw:end-shape", "draw:end-glue-point"].map(|a| attr(start_tag(&element(text, &name)), a));
        assert_eq!(ends(&now), ends(&was), "{name}: the end the file had");
    }
}

/// A connector put on the page, and an end glued elsewhere, name the side of a callout the save leaves as it stands in the file, turned.
#[test]
fn a_connector_glued_anew_to_a_callout_the_file_has_turned_names_the_side_its_row_faces() {
    let o = open(&drawing(&format!("{CALLOUT}{}", connectors())));
    for (degrees, quarters) in [(90.0, 1), (200.0, 2)] {
        let (written, back) = saved(&o, &with(&o, id_of(&o, "Q"), &[("Angle", f64::to_radians(degrees))]));
        let mut o2 = Open { bytes: written.bytes, doc: back.doc, index: back.index };
        let target = id_of(&o2, "Q");
        let first = o2.index.next_id(0).unwrap();
        for row in 0..4 {
            push_shape(&mut o2.doc, new_connector(first + row, (1.0, 1.0, 8.0, 9.5)));
            glue(&mut o2.doc, first + row, false, target, row);
        }
        let (written, again) = saved(&o2, &o2.doc);
        let text = content(&written.bytes);
        let ids: Vec<&str> = text.split("draw:end-glue-point=\"").skip(1).filter_map(|rest| rest.split('"').next()).collect();
        assert_eq!(ids[4..], SIDES[quarters][0], "{degrees}: the new connectors");
        assert_eq!(ids[..4], SIDES[quarters][0], "{degrees}: the connectors that were there");
        assert_eq!(rows_in(&again.doc), [0, 1, 2, 3, 0, 1, 2, 3].map(Some), "{degrees}");
    }
}

/// A callout whose element says its turn itself (`draw:transform`, as another program may write one) keeps the names of its points while it stands, and takes those of its sides once
/// DiaCraft writes it upright.
#[test]
fn a_callout_whose_element_says_its_turn_is_named_by_place_once_it_is_written_upright() {
    let turned = CALLOUT.replace(r#" svg:x="3in" svg:y="3in""#, r#" draw:transform="rotate (1.5707963267949) translate (3.5in 4.5in)""#);
    let o = open(&drawing(&format!("{turned}{}", connectors())));
    same_turn(num_of(shape_of(&o.doc, "Q"), "Angle"), 90f64.to_radians(), "the file's own turn");
    assert_eq!(rows_in(&o.doc), [Some(0), Some(1), Some(2), Some(3)]);

    let mut doc = o.doc.clone();
    let (target, id) = (id_of(&o, "Q"), o.index.next_id(0).unwrap());
    push_shape(&mut doc, new_connector(id, (1.0, 1.0, 8.0, 9.5)));
    glue(&mut doc, id, false, target, 3);
    let (written, back) = saved(&o, &doc);
    let text = content(&written.bytes);
    assert_eq!(ids_in(&text), SIDES[0][0], "the callout stands as the file has it");
    assert_eq!(text.split("draw:end-glue-point=\"").nth(5).and_then(|rest| rest.split('"').next()), Some("1"), "and so does the new end");
    assert_eq!(rows_in(&back.doc), [0, 1, 2, 3, 3].map(Some));

    let wider = with(&o, target, &[("Width", 3.0), ("LocPinX", 1.5)]);
    let (written, back) = saved(&o, &wider);
    let text = content(&written.bytes);
    assert_eq!(attr(start_tag(&element(&text, "Q")), "draw:transform"), None, "written upright");
    assert_eq!(ids_in(&text), SIDES[1][0], "the sides the rows face");
    assert_eq!(rows_in(&back.doc), [Some(0), Some(1), Some(2), Some(3)]);
}

/// Flips alone, and flips with a move, leave the frame of such a callout as the file has it, turned by its element: its points are named by the flips alone, and so are those of a new connector.
#[test]
fn a_callout_whose_element_says_its_turn_is_named_by_its_flips_when_they_change_and_its_frame_stays() {
    for (degrees, corner) in [(30.0, "3in 3in"), (90.0, "3.5in 4.5in"), (180.0, "5in 4in"), (270.0, "4.5in 2.5in")] {
        let says = format!(r#" draw:transform="rotate ({}) translate ({corner})""#, f64::to_radians(degrees));
        let o = open(&drawing(&format!("{}{}", CALLOUT.replace(r#" svg:x="3in" svg:y="3in""#, &says), connectors())));
        let (target, id) = (id_of(&o, "Q"), o.index.next_id(0).unwrap());
        for (at, flip) in FLIPS.into_iter().enumerate().skip(1) {
            for moved in [0.0, 1.0] {
                let what = format!("a callout its element turns by {degrees}, with the flips {flip:?}, moved by {moved}");
                let x = num_of(shape_of(&o.doc, "Q"), "PinX") + moved;
                let mut doc = with(&o, target, &[("FlipX", flip.0), ("FlipY", flip.1), ("PinX", x)]);
                push_shape(&mut doc, new_connector(id, (1.0, 1.0, 8.0, 9.5)));
                glue(&mut doc, id, false, target, 3);
                let (written, back) = saved(&o, &doc);
                let text = content(&written.bytes);
                assert!(
                    attr(start_tag(&element(&text, "Q")), "draw:transform").is_some_and(|says| says.starts_with("rotate")),
                    "{what}: the frame stays"
                );
                assert_eq!(rows_in(&back.doc), [0, 1, 2, 3, 3].map(Some), "{what}: the rows read back");
                assert_eq!(ids_in(&text), SIDES[0][at], "{what}: the names of its points");
                assert_pose(shape_of(&back.doc, "Q"), f64::to_radians(degrees), flip, &what);
            }
        }
    }
}
