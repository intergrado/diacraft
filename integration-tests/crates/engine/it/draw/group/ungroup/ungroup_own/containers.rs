//! Ungroup takes a container apart: the shapes that drew it are plain shapes where they were, the words of its heading with them, and what it held stays where it is and is held by
//! nobody, or by the container round it. Nothing is left that says container.

use diacraft_doc::{Document, RowKey, Shape, ShapeType, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, ShapeBuilder};
use serde_json::json;

use super::every_master::looks_otherwise;
use super::of_master::{assert_no_links, letter, next_undo, own_row, refused, ungroup};
use super::{draw, group, members, set_cell, shape_of, top};
use crate::draw::container::container::{add_container, members as held_by, ties};
use crate::draw::group::group::{assert_same_picture, render};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::draw::shapes::edit_foreign::Dir;
use crate::sheetview::sheet_cross_pages::session_of;
use crate::{blank_session, check_session, run};

/// How near two places on the page are the same one.
const NEAR: f64 = 1.0e-6;

/// The words of the heading of every container here.
const HEADING: &str = "Harbour";

/// Makes a page. → (session, a container on it, a shape that the container holds)
type Made = fn() -> (Session, u32, u32);

/// The names of the designs that draw a container with several shapes, those with the heading at the top and those with it up the left side.
fn designs() -> Vec<String> {
    let styles = run(&mut blank_session(), "container.styles", json!({}));
    let found: Vec<String> = styles["designs"].as_array().unwrap().iter().map(|design| design["id"].as_str().unwrap().to_owned()).collect();
    assert_eq!(found.len(), 15, "{found:?}");
    found
}

/// A page with two rectangles and a container of the design `style` round them. → (session, the rectangles, the container, the shapes that draw it)
fn designed(style: &str) -> (Session, [u32; 2], u32, Vec<u32>) {
    let mut s = blank_session();
    let held = [drop_shape(&mut s, "rectangle", 4.0, 4.0), drop_shape(&mut s, "rectangle", 6.5, 4.5)];
    let container = add_container(&mut s, json!({"ids": held, "style": style, "heading": HEADING}));
    let parts = members(doc(&s), container);
    (s, held, container, parts)
}

/// A container of a master, as a file holds one: the shape 10, 6 by 4 in with its middle at (5, 4), that its two members draw. They are the group 11, the border, and 13, which holds the words of the
/// heading and is guarded to the top of the group. The rectangles 20 and 21 are held by it.
fn of_a_master() -> Session {
    let named = |name: &str| RowKey::name(name);
    let host = ShapeBuilder::new(5).group().cell("PinX", "3").cell("PinY", "2").cell("Width", "6").cell("Height", "4");
    let host = host.formula("LocPinX", "Width*0.5", "3").formula("LocPinY", "Height*0.5", "2");
    let host = host.row_formula("User", None, named("msvStructureType"), "Value", "\"Container\"", "Container");
    let host = host.row_cell("User", None, named("msvSDContainerMargin"), "Value", "0.25").row_cell("User", None, named("Mine"), "Value", "7");
    let framed = |shape: ShapeBuilder, group: u32, side: &str, height: &str| {
        let shape =
            shape.formula("Width", &format!("Sheet.{group}!Width*1"), "6").formula("Height", side, height).cell("PinX", "0").cell("LocPinX", "0");
        let shape = shape.cell("LocPinY", "0").cell("LinePattern", "1").cell("LineWeight", "0.02").cell("FillPattern", "0");
        let rows = [("MoveTo", "0", "0"), ("LineTo", "6", "0"), ("LineTo", "6", height), ("LineTo", "0", height), ("LineTo", "0", "0")];
        (1_u32..).zip(rows).fold(shape, |shape, (ix, (kind, x, y))| {
            let row = || RowKey::Ix(ix);
            let across = if x == "0" { "Width*0" } else { "Width*1" };
            let up = if y == "0" { "Height*0" } else { "Height*1" };
            let shape = shape.row_type("Geometry", Some(0), row(), kind);
            shape.row_formula("Geometry", Some(0), row(), "X", across, x).row_formula("Geometry", Some(0), row(), "Y", up, y)
        })
    };
    let border = ShapeBuilder::new(6).group().formula("Width", "Sheet.5!Width*1", "6").formula("Height", "Sheet.5!Height*1", "4");
    let border = border.cell("PinX", "0").cell("PinY", "0").cell("LocPinX", "0").cell("LocPinY", "0");
    let border = border.child(framed(ShapeBuilder::new(8).cell("PinY", "0"), 6, "Sheet.6!Height*1", "4"));
    let heading = framed(ShapeBuilder::new(7).formula("PinY", "GUARD(Sheet.5!Height-Height)", "3.5"), 5, "0.5", "0.5").text(HEADING);
    let master = MasterBuilder::new().name("Harbor Frame").shape(host.child(border).child(heading));
    let part = |id: u32, of: u32, kind: ShapeType| ShapeBuilder::new(id).master_shape(of).kind(kind);
    let drawn = part(11, 6, ShapeType::Group).child(part(12, 8, ShapeType::Shape));
    let frame = ShapeBuilder::new(10).named("Harbor Frame", "Harbor Frame").master(1).group().cell("PinX", "5").cell("PinY", "4");
    let held = |id: u32, x: &str| {
        let shape = ShapeBuilder::new(id).cell("PinX", x).cell("PinY", "3.5").cell("Width", "1").cell("Height", "1").cell("LinePattern", "1");
        let rows = [("MoveTo", "0", "0"), ("LineTo", "1", "0"), ("LineTo", "1", "1"), ("LineTo", "0", "1"), ("LineTo", "0", "0")];
        (1_u32..).zip(rows).fold(shape.cell("LocPinX", "0.5").cell("LocPinY", "0.5"), |shape, (ix, (kind, x, y))| {
            let shape = shape.row_type("Geometry", Some(0), RowKey::Ix(ix), kind);
            shape.row_cell("Geometry", Some(0), RowKey::Ix(ix), "X", x).row_cell("Geometry", Some(0), RowKey::Ix(ix), "Y", y)
        })
    };
    let page = letter().shape(frame.child(drawn).child(part(13, 7, ShapeType::Shape))).shape(held(20, "4")).shape(held(21, "6"));
    let mut s = session_of(DocBuilder::new().master(1, master).page(1, page).build());
    run(&mut s, "container.add_member", json!({"ids": [20, 21], "container": 10}));
    assert_eq!(held_by(&mut s, 10), [20, 21], "the frame holds the two rectangles");
    s
}

fn a_design() -> (Session, u32, u32) {
    let (s, [held, _], container, _) = designed("elm-ledger");
    (s, container, held)
}

fn a_master() -> (Session, u32, u32) {
    (of_a_master(), 10, 20)
}

/// The corners of the shape on the page.
fn corners(s: &Session, id: u32) -> [(f64, f64); 4] {
    shape_corners(doc(s), 1, id).unwrap_or_else(|| panic!("no shape {id}"))
}

fn assert_stands(s: &Session, id: u32, was: [(f64, f64); 4], what: &str) {
    let now = corners(s, id);
    assert!(now.iter().zip(&was).all(|(a, b)| (a.0 - b.0).abs() < NEAR && (a.1 - b.1).abs() < NEAR), "{what}: shape {id} from {was:?} to {now:?}");
}

/// Every shape of the first page, at every depth. A reader may number its pages from 0.
fn shapes_of(d: &Document) -> Vec<&Shape> {
    let mut found = Vec::new();
    let mut stack: Vec<&Shape> = d.pages.get(0).unwrap().shapes.iter().map(AsRef::as_ref).collect();
    while let Some(shape) = stack.pop() {
        stack.extend(shape.children.iter().map(AsRef::as_ref));
        found.push(shape);
    }
    found
}

/// The shape of the page that holds the words of the heading.
fn titled(d: &Document) -> u32 {
    let is_heading = |shape: &Shape| {
        let parts = shape.text.as_ref().map(|text| text.parts.as_slice()).unwrap_or_default();
        parts.iter().map(|part| if let TextPart::Chars(chars) = part { &**chars } else { "" }).collect::<String>().trim() == HEADING
    };
    let found: Vec<u32> = shapes_of(d).into_iter().filter(|shape| is_heading(shape)).map(|shape| shape.id).collect();
    assert_eq!(found.len(), 1, "one shape holds the words of the heading: {found:?}");
    found[0]
}

/// The rows of the shape's own that say it is a container or a part of one.
fn marks(shape: &Shape) -> Vec<&str> {
    let is_mark = |name: &&str| *name == "msvStructureType" || name.starts_with("msvSDContainer") || name.starts_with("DiaCraftContainer");
    let user = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "User");
    user.flat_map(|section| section.rows.iter()).filter_map(|row| row.name.as_deref()).filter(is_mark).collect()
}

/// Nothing on the page is a container, is held by one or has a mark of one.
fn assert_no_container(s: &mut Session, what: &str) {
    let page = doc(s).pages.get(0).unwrap();
    let (page, all): (u32, Vec<u32>) = (page.id, page.shapes.iter().map(|shape| shape.id).collect());
    assert_eq!(run(s, "container.info", json!({"ids": all, "page": page}))["containers"], json!([]), "{what}: a container is left");
    for shape in shapes_of(doc(s)) {
        assert!(shape.sheet.cell("Relationships").is_none(), "{what}: the ties of shape {}", shape.id);
        assert_eq!(marks(shape), Vec::<&str>::new(), "{what}: the rows of shape {}", shape.id);
    }
}

/// The frame of a master: refused until the call says `break_master`, then four shapes at the top of the page, the two that drew it and the two that it held. The heading stands where it was seen,
/// and one step gives all of it back. A move of the border leaves the rectangles.
#[test]
fn a_container_of_a_master_is_taken_apart_into_what_drew_it_and_lets_go_of_what_it_held() {
    let mut s = of_a_master();
    let (before, picture) = (doc(&s).clone(), render(&s));
    let stood = [11, 13, 20, 21].map(|id| (id, corners(&s, id)));
    assert!(refused(&mut s, "shape.ungroup", &json!({"ids": [10]})).contains("pass break_master true"));

    let answer = ungroup(&mut s, &[10]);
    assert_eq!((answer["ungrouped"].clone(), answer["ids"].clone()), (json!(1), json!([11, 13])));
    assert_eq!(top(doc(&s)), [11, 13, 20, 21], "at the place of the container, behind what it held");
    assert_eq!(members(doc(&s), 11), [12], "a group among them stays a group");
    assert_eq!(titled(doc(&s)), 13);
    assert_no_links(doc(&s), "the frame");
    assert_no_container(&mut s, "the frame");
    for (id, was) in stood {
        assert_stands(&s, id, was, "after Ungroup");
    }
    assert_same_picture(&s, &picture, "the frame");
    assert_eq!(next_undo(&s).as_deref(), Some("Ungroup"));
    assert_eq!(check_session(&s), Ok(()));

    let rectangles = [corners(&s, 20), corners(&s, 21)];
    run(&mut s, "shape.move", json!({"page": 1, "ids": [11], "dx": 0.0, "dy": 2.0}));
    assert_stands(&s, 20, rectangles[0], "after a move of the border");
    assert_stands(&s, 21, rectangles[1], "after a move of the border");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one Undo gives back the container, its members and its master");
}

/// A design of DiaCraft's own has no master: it is taken apart with no `break_master`, in one step, wherever its heading is and however it is turned.
#[test]
fn a_design_is_taken_apart_at_once_and_its_heading_stays_where_it_is_seen() {
    for (place, style) in designs().into_iter().enumerate() {
        // Every other one is turned.
        let turn = place % 2 * 30;
        let what = format!("{style}, turned by {turn}");
        let (mut s, held, container, parts) = designed(&style);
        if turn != 0 {
            set_cell(&mut s, container, "Angle", &format!("{turn} deg"));
        }
        let (before, picture) = (doc(&s).clone(), render(&s));
        let title = titled(doc(&s));
        let stood: Vec<_> = parts.iter().chain(&held).map(|id| (*id, corners(&s, *id))).collect();
        let answer = run(&mut s, "shape.ungroup", json!({"ids": [container]}));
        assert_eq!((answer["ungrouped"].clone(), answer["ids"].clone()), (json!(1), json!(parts)), "{what}");
        assert_eq!(top(doc(&s)), parts.iter().chain(&held).copied().collect::<Vec<_>>(), "{what}");
        assert_eq!(titled(doc(&s)), title, "{what}: the words stay on the shape that showed them");
        assert_no_container(&mut s, &what);
        for (id, was) in stood {
            assert_stands(&s, id, was, &what);
        }
        assert_eq!(looks_otherwise(&s, &picture), None, "{what}");
        assert_eq!(next_undo(&s).as_deref(), Some("Ungroup"), "{what}");
        assert_eq!(check_session(&s), Ok(()), "{what}");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(doc(&s), &before, "{what}: one step");
    }
}

/// The group of a container that has a figure or words of its own stays as a plain shape with them, and is no container: it keeps its other rows, and a move of it leaves what the container held.
#[test]
fn a_container_with_a_figure_or_words_of_its_own_leaves_a_plain_shape_that_is_no_container() {
    for master in ["ui-dialogs.application-form", "wireframe-web-containers.container", "uml-component.component"] {
        let mut s = blank_session();
        let frame = drop_shape(&mut s, master, 5.0, 4.5);
        let inside = draw(&mut s, "ellipse", (4.6, 4.2), (5.4, 4.8));
        if !held_by(&mut s, frame).contains(&inside) {
            run(&mut s, "container.add_member", json!({"ids": [inside], "container": frame}));
        }
        own_row(&mut s, frame);
        let picture = render(&s);
        ungroup(&mut s, &[frame]);
        assert_eq!(shape_of(doc(&s), frame).kind, ShapeType::Shape, "{master}");
        assert_no_links(doc(&s), master);
        assert!(
            shape_of(doc(&s), frame).sheet.sections.iter().flat_map(|held| held.rows.iter()).any(|row| row.name.as_deref() == Some("Mine")),
            "{master}"
        );
        assert_no_container(&mut s, master);
        assert_eq!(looks_otherwise(&s, &picture), None, "{master}");
        assert_eq!(check_session(&s), Ok(()), "{master}");
        let stood = corners(&s, inside);
        run(&mut s, "shape.move", json!({"page": 1, "ids": [frame], "dx": 0.5, "dy": 0.0}));
        assert_stands(&s, inside, stood, master);
    }
}

/// What Disband Container refuses is refused here, in its words, whether the container has a master or not, and before the question about the link.
#[test]
fn a_container_that_a_lock_keeps_is_refused_as_a_disband_refuses_it() {
    for (what, made) in [("a design", a_design as Made), ("a master", a_master as Made)] {
        let refuses = |s: &mut Session, container: u32, want: &[&str]| {
            for breaks in [false, true] {
                let says = refused(s, "shape.ungroup", &json!({"ids": [container], "break_master": breaks}));
                assert!(want.iter().all(|part| says.contains(part)) && !says.contains("break_master"), "{what}: {says}");
            }
        };
        let (mut s, container, _) = made();
        run(&mut s, "container.lock", json!({"ids": [container], "locked": true}));
        refuses(&mut s, container, &[&format!("container {container} is locked, so it cannot be ungrouped: unlock it first")]);

        for of_the_container in [false, true] {
            let (mut s, container, held) = made();
            let (id, says) = if of_the_container { (container, "locked") } else { (held, "an ungroup would rewrite its ties to the container") };
            run(&mut s, "layer.add", json!({"name": "Frozen"}));
            run(&mut s, "layer.assign", json!({"ids": [id], "layers": ["Frozen"]}));
            run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
            refuses(&mut s, container, &[says, "Frozen"]);
        }

        let (mut s, container, _) = made();
        let outer = add_container(&mut s, json!({"ids": [container], "heading": "Round"}));
        run(&mut s, "container.lock", json!({"ids": [outer], "locked": true}));
        refuses(&mut s, container, &[&format!("shape {container} is a member of the locked container {outer}, so it cannot be ungrouped")]);
    }
}

/// A container inside another one leaves the shapes that drew it and those that it held to the outer one, on both sides. Both taken apart in one call leave them to nobody, whichever is named first.
#[test]
fn a_container_inside_another_leaves_its_shapes_to_the_outer_one() {
    let sorted = |mut ids: Vec<u32>| {
        ids.sort_unstable();
        ids
    };
    let (mut s, held, inner, parts) = designed("elm-ledger");
    let outer = add_container(&mut s, json!({"ids": [inner], "style": "folio-tab", "heading": "Round"}));
    assert_eq!(held_by(&mut s, outer), [inner]);
    let before = doc(&s).clone();
    run(&mut s, "shape.ungroup", json!({"ids": [inner]}));
    let want = sorted(parts.iter().chain(&held).copied().collect());
    assert_eq!(sorted(held_by(&mut s, outer)), want, "the outer one holds them all");
    for id in &want {
        assert_eq!(ties(doc(&s), *id), format!("SUM(DEPENDSON(4,Sheet.{outer}!SheetRef()))"), "shape {id} names the outer one alone");
        assert_eq!(marks(shape_of(doc(&s), *id)), Vec::<&str>::new(), "shape {id}");
    }
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one step");

    for ids in [[inner, outer], [outer, inner]] {
        assert_eq!(run(&mut s, "shape.ungroup", json!({"ids": ids}))["ungrouped"], json!(2));
        assert_no_container(&mut s, "both in one call");
        assert_eq!(check_session(&s), Ok(()));
        run(&mut s, "edit.undo", json!({}));
    }
}

/// A container inside a group that a person made is taken apart in that group, and lets go of what it holds there.
#[test]
fn a_container_inside_a_group_is_taken_apart_there() {
    let (mut s, held, container, parts) = designed("elm-ledger");
    let mine = group(&mut s, &[container]);
    let picture = render(&s);
    run(&mut s, "shape.ungroup", json!({"ids": [container]}));
    assert_eq!(members(doc(&s), mine), parts.iter().chain(&held).copied().collect::<Vec<_>>());
    assert_no_container(&mut s, "inside a group");
    assert_eq!(looks_otherwise(&s, &picture), None, "inside a group");
    assert_eq!(check_session(&s), Ok(()));
}

/// A container that is one shape has nothing to take apart, and keeps what it holds.
#[test]
fn a_container_that_is_one_shape_is_left_alone() {
    let (mut s, a, b, container) = crate::draw::container::container::two_in_a_container();
    let before = doc(&s).clone();
    assert_eq!(run(&mut s, "shape.ungroup", json!({"ids": [container]}))["ungrouped"], json!(0));
    assert_eq!(doc(&s), &before);
    assert_eq!(held_by(&mut s, container), [a, b]);
}

/// The shapes that draw a container stay in it: Remove from Group on one of them is refused, whether the container has a master or not.
#[test]
fn a_shape_that_draws_a_container_is_not_removed_from_it() {
    let (mut s, _, _, parts) = designed("elm-ledger");
    let mut t = of_a_master();
    for (s, part) in [(&mut s, parts[0]), (&mut t, 11)] {
        for command in ["shape.remove_from_group", "shape.group"] {
            let says = refused(s, command, &json!({"ids": [part], "break_master": true}));
            assert!(says.contains("container"), "{command}: {says}");
        }
    }
}

/// The shapes that a container leaves are saved and opened again in each format as they are: none is a container, and none is held.
#[test]
fn a_container_taken_apart_is_saved_and_opened_again_in_each_format() {
    for name in ["apart.vsdx", "apart.odg", "apart.diacraft"] {
        let (design, _, container, _) = designed("elm-ledger");
        for (kind, mut s, container) in [("a design", design, container), ("a master", of_a_master(), 10)] {
            let what = format!("{name}, {kind}");
            ungroup(&mut s, &[container]);
            let count = top(doc(&s)).len();
            let dir = Dir::new();
            let path = dir.path(name);
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut t = Session::isolated();
            run(&mut t, "file.open", json!({"path": path}));
            assert_eq!(doc(&t).pages.get(0).unwrap().shapes.len(), count, "{what}");
            titled(doc(&t));
            assert_no_container(&mut t, &what);
            assert_eq!(check_session(&t), Ok(()), "{what}");
        }
    }
}
