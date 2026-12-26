//! A part of a master's shape that is deleted from an instance stays deleted (what an instance leaves out its
//! master gives), through `Session::execute` as the control channel calls the commands. The Cube of Basic Shapes draws its front as the group's own figure, and its top and its side as two members.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, ForeignData, Master, Media, Member, Owner, Resolver, Shape, ShapeList, ShapeRef, ShapeType, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::io::formats::drawiofile::drawio_library::{file_of, lab, named, opened as opened_drawio, saved as saved_drawio};
use crate::sheetview::sheet_cross_pages::session_of;
use crate::support::native_common::Dir;
use crate::support::odg_build::part_of;
use crate::{blank_session, check_session, run, snapshot};

/// The `ID` a file gives a deleted-member marker.
const MARKER_ID: u32 = u32::MAX;

/// A page with one blue Cube, whose top is a lighter blue and whose side is a darker one: the group and its members, the top and the side.
struct Cube {
    s: Session,
    group: u32,
    top: u32,
    side: u32,
}

/// The cube's two parts as a test knows them before it deletes one: each member's `ID` and the shape of the master it stands for, and the colour of each figure.
struct Parts {
    group: u32,
    members: [u32; 2],
    of: [u32; 2],
    front: String,
    colours: [String; 2],
}

impl Parts {
    fn of(s: &Session, group: u32, members: [u32; 2]) -> Parts {
        let of = members.map(|id| shape(doc(s), id).master_shape.unwrap());
        Parts { group, members, of, front: fill(doc(s), group), colours: members.map(|id| fill(doc(s), id)) }
    }

    /// Asserts that `s` holds the cube with its first `gone` parts deleted: the group shows and draws the others alone, and a marker says which each of those is.
    fn check(&self, s: &mut Session, gone: usize, what: &str) {
        let shows: Vec<Option<u32>> = self.members[gone..].iter().map(|&id| Some(id)).collect();
        assert_eq!(shown(doc(s), self.group), shows, "{what}: the members the group shows");
        assert_eq!(marked(doc(s), self.group), self.of[..gone], "{what}: the markers");
        let picture = svg(s);
        assert!(picture.contains(&self.front), "{what}: the front is drawn: {picture}");
        for (at, colour) in self.colours.iter().enumerate() {
            assert_eq!(picture.contains(colour), at >= gone, "{what}: the part of the colour {colour}: {picture}");
        }
        check_session(s).unwrap();
    }
}

fn cube() -> Cube {
    let mut s = blank_session();
    let group = drop_shape(&mut s, "cube", 4.0, 5.0);
    let parts = live(doc(&s), group);
    let [top, side] = parts[..] else { panic!("the cube has two parts: {parts:?}") };
    run(&mut s, "sheet.set_cell", json!({ "id": group, "page": 1, "cell": "FillForegnd", "formula": "RGB(60,120,216)" }));
    let colours = [group, top, side].map(|id| fill(doc(&s), id));
    let distinct: std::collections::BTreeSet<&str> = colours.iter().map(String::as_str).chain(["#ffffff"]).collect();
    assert_eq!(distinct.len(), 4, "each figure has a colour of its own, and none is the paper's: {colours:?}");
    Cube { s, group, top, side }
}

fn at(d: &Document, id: u32) -> ShapeRef {
    let page = d.first_foreground_page().unwrap().id;
    d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"))
}

fn shape(d: &Document, id: u32) -> &Shape {
    d.shape(&at(d, id)).unwrap()
}

/// The members of the group that are shapes, by `ID`.
fn live(d: &Document, group: u32) -> Vec<u32> {
    shape(d, group).children.iter().filter(|m| !m.del).map(|m| m.id).collect()
}

/// The shapes of the master that the group's markers name; a marker is nothing but that.
fn marked(d: &Document, group: u32) -> Vec<u32> {
    let markers = shape(d, group).children.iter().filter(|m| m.del);
    markers
        .map(|m| {
            let bare = m.sheet.cells.is_empty() && m.sheet.sections.is_empty() && m.text.is_none() && m.children.is_empty() && m.name.is_none();
            assert!(bare && m.id == MARKER_ID && m.master.is_none(), "a marker holds nothing: {m:?}");
            m.master_shape.expect("a marker names the shape of the master it deletes")
        })
        .collect()
}

/// What the group shows as its members once its master is put together with it: the `ID` of each, and `None` for one that the master gives because the group leaves it out.
fn shown(d: &Document, group: u32) -> Vec<Option<u32>> {
    let members = Resolver::new(d).effective_members(&at(d, group)).unwrap();
    members.iter().map(|m| if let Member::Local(at) = m { d.shape(at).map(|s| s.id) } else { None }).collect()
}

fn listed(s: &mut Session, group: u32) -> Vec<u32> {
    let answer = run(s, "shape.members", json!({ "id": group }));
    answer["members"].as_array().unwrap().iter().map(|m| u32::try_from(m["id"].as_u64().unwrap()).unwrap()).collect()
}

/// The fill colour the shape reads, as a picture writes it.
fn fill(d: &Document, id: u32) -> String {
    let res = Resolver::new(d);
    let found = res.resolve(&SheetRef::Shape(at(d, id)), &CellAddr::direct("FillForegnd")).unwrap();
    found.value.cell.and_then(|c| c.value.as_ref()).unwrap().text().to_ascii_lowercase()
}

fn svg(s: &mut Session) -> String {
    let dir = Dir::new();
    run(s, "file.export", json!({ "path": dir.path("page.svg") }));
    String::from_utf8(dir.read("page.svg")).unwrap().to_ascii_lowercase()
}

fn delete(s: &mut Session, ids: &[u32]) -> Json {
    run(s, "shape.delete", json!({ "ids": ids }))
}

/// Opens the file `name` of `dir` in a session of its own.
fn open(dir: &Dir, name: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.path(name) }));
    s
}

// ---- delete ----------------------------------------------------------------------------------------------------------------------

/// The top of a cube is deleted: the group does not show it, no list names it, no picture has its colour and the rest of the cube is where it was. Catches a delete that only takes the member out
/// of the list, which gives it back from the master.
#[test]
fn a_part_deleted_from_a_cube_is_gone_until_undo_gives_it_back() {
    let Cube { mut s, group, top, side } = cube();
    let (colour, others) = (fill(doc(&s), top), [fill(doc(&s), group), fill(doc(&s), side)]);
    assert!(!others.contains(&colour), "the top has a colour of its own: {colour} {others:?}");
    let part = shape(doc(&s), top).master_shape.unwrap();
    assert!(svg(&mut s).contains(&colour), "the picture has the top's colour {colour}");
    let size = |s: &Session| ["Width", "Height", "PinX", "PinY"].map(|cell| crate::draw::shapes::edit::num(doc(s), group, cell));
    let before = size(&s);

    assert_eq!(delete(&mut s, &[top])["deleted"], json!(1));
    let gone = |s: &mut Session, when: &str| {
        assert_eq!(shown(doc(s), group), [Some(side)], "{when}: the members the group shows");
        assert_eq!(listed(s, group), [side], "{when}: the members a list names");
        assert_eq!(marked(doc(s), group), [part], "{when}: a marker says which part is gone");
        let picture = svg(s);
        assert!(!picture.contains(&colour), "{when}: no paint of the top's colour {colour}: {picture}");
        assert!(others.iter().all(|other| picture.contains(other)), "{when}: the front and the side are drawn");
        assert_eq!(size(s), before, "{when}: the cube has the frame it had");
        check_session(s).unwrap();
    };
    gone(&mut s, "deleted");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(doc(&s), group), [Some(top), Some(side)], "undo gives the top back");
    assert_eq!(marked(doc(&s), group), [0_u32; 0]);
    assert!(svg(&mut s).contains(&colour));
    run(&mut s, "edit.redo", json!({}));
    gone(&mut s, "redone");
}

/// Both parts are deleted, in one call and in two: the group stays, as a group that loses its last member by a delete does, and still draws its front.
#[test]
fn a_cube_that_loses_both_parts_stays_with_its_front() {
    for together in [true, false] {
        let Cube { mut s, group, top, side } = cube();
        let (front, parts) = (fill(doc(&s), group), [fill(doc(&s), top), fill(doc(&s), side)]);
        if together {
            assert_eq!(delete(&mut s, &[top, side])["deleted"], json!(2));
        } else {
            delete(&mut s, &[side]);
            delete(&mut s, &[top]);
        }
        assert!(shown(doc(&s), group).is_empty(), "together {together}: {:?}", shown(doc(&s), group));
        assert_eq!(marked(doc(&s), group).len(), 2, "together {together}");
        let picture = svg(&mut s);
        assert!(picture.contains(&front) && !parts.iter().any(|part| picture.contains(part)), "together {together}: {picture}");
        check_session(&s).unwrap();
    }
}

/// A cube inside a group a person made, and a part inside a group that is itself a part of the master: the marker is where the part was, and nothing else of the drawing changes.
#[test]
fn a_part_of_a_group_in_a_group_stays_deleted() {
    let Cube { mut s, group, top, side } = cube();
    let beside = drop_shape(&mut s, "rectangle", 8.0, 5.0);
    let outer = id_of(&run(&mut s, "shape.group", json!({ "ids": [group, beside] })));
    delete(&mut s, &[top]);
    assert_eq!(shown(doc(&s), group), [Some(side)]);
    assert_eq!(marked(doc(&s), group).len(), 1);
    assert_eq!((shown(doc(&s), outer), marked(doc(&s), outer)), (vec![Some(group), Some(beside)], vec![]), "the group round the cube has no marker");

    let mut s = nest_drawing();
    delete(&mut s, &[13]);
    assert_eq!((shown(doc(&s), 12), marked(doc(&s), 12)), (vec![Some(14)], vec![4]), "the part 4 of the inner group is gone");
    assert_eq!((shown(doc(&s), 10), marked(doc(&s), 10)), (vec![Some(11), Some(12)], vec![]));
    delete(&mut s, &[12]);
    assert_eq!((shown(doc(&s), 10), marked(doc(&s), 10)), (vec![Some(11)], vec![3]), "the inner group is gone with what it held");
    check_session(&s).unwrap();
}

/// A master of two shapes gives each of them to its instance as a member.
#[test]
fn a_part_of_an_instance_of_a_master_of_two_shapes_stays_deleted() {
    let master = MasterBuilder::new().name("Two").shape(boxed(5, "0.5")).shape(boxed(6, "1.5"));
    let sized = ShapeBuilder::new(10).master(1).group().cell("Width", "2").cell("Height", "1").cell("PinX", "4").cell("PinY", "4");
    let instance = sized.child(ShapeBuilder::new(11).master_shape(5)).child(ShapeBuilder::new(12).master_shape(6));
    let mut s = session_of(DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance)).build());
    delete(&mut s, &[11]);
    assert_eq!((shown(doc(&s), 10), marked(doc(&s), 10)), (vec![Some(12)], vec![5]));
}

/// A shape a person put in the cube, and a member of a group of their own, stand for nothing of a master: they go with no marker.
#[test]
fn a_member_that_stands_for_nothing_of_a_master_goes_with_no_marker() {
    let Cube { mut s, group, top, side } = cube();
    let added = drop_shape(&mut s, "rectangle", 4.0, 5.0);
    run(&mut s, "shape.add_to_group", json!({ "group": group, "ids": [added] }));
    assert_eq!(live(doc(&s), group), [top, side, added]);
    delete(&mut s, &[added]);
    assert_eq!((live(doc(&s), group), marked(doc(&s), group)), (vec![top, side], vec![]));

    let (a, b, c) = (drop_shape(&mut s, "rectangle", 1.0, 1.0), drop_shape(&mut s, "ellipse", 3.0, 1.0), drop_shape(&mut s, "diamond", 5.0, 1.0));
    let own = id_of(&run(&mut s, "shape.group", json!({ "ids": [a, b, c] })));
    delete(&mut s, &[b]);
    assert_eq!((live(doc(&s), own), marked(doc(&s), own)), (vec![a, c], vec![]));
}

// ---- the clipboard ---------------------------------------------------------------------------------------------------------------

/// A part of a master is not cut alone (it would lose its cells), and the refusal leaves the cube whole; the cube cut and pasted with a part deleted is one copy with the same part deleted.
#[test]
fn a_cube_with_a_deleted_part_is_cut_and_pasted_with_the_part_still_gone() {
    let Cube { mut s, group, top, .. } = cube();
    let before = snapshot(&s);
    let refused = s.execute("edit.cut", &json!({ "ids": [top] })).unwrap_err().to_string();
    assert!(refused.contains("it is copied with its group"), "{refused}");
    assert_eq!(snapshot(&s).document, before.document, "a refused cut changes nothing");

    delete(&mut s, &[top]);
    let part = marked(doc(&s), group);
    run(&mut s, "edit.cut", json!({ "ids": [group] }));
    let pasted = run(&mut s, "edit.paste", json!({}));
    let ids: Vec<u32> = pasted["ids"].as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect();
    let [copy] = ids[..] else { panic!("one copy: {pasted}") };
    let d = doc(&s);
    assert_eq!(shown(d, copy), live(d, copy).into_iter().map(Some).collect::<Vec<_>>(), "nothing comes back from the master");
    assert_eq!((live(d, copy).len(), marked(d, copy)), (1, part));
    check_session(&s).unwrap();
}

// ---- other ways out of the group -------------------------------------------------------------------------------------------------

/// Two parts of the cube grouped by themselves are parts of the new group and no more of the cube, which the master would else give a second top and a second side.
#[test]
fn parts_grouped_by_themselves_are_not_drawn_a_second_time() {
    let Cube { mut s, group, top, side } = cube();
    let inner = id_of(&run(&mut s, "shape.group", json!({ "ids": [top, side] })));
    assert_eq!(shown(doc(&s), group), [Some(inner)], "the cube shows the new group alone");
    assert_eq!(live(doc(&s), inner), [top, side]);
    check_session(&s).unwrap();
}

/// A part added to a group beside it in the same instance is a part of that group alone.
#[test]
fn a_part_added_to_another_group_of_its_instance_is_not_drawn_a_second_time() {
    let mut s = nest_drawing();
    run(&mut s, "shape.add_to_group", json!({ "group": 12, "ids": [11] }));
    assert_eq!(shown(doc(&s), 10), [Some(12)], "the instance shows the inner group alone");
    assert_eq!(live(doc(&s), 12), [13, 14, 11]);
    check_session(&s).unwrap();
}

/// A part that is a picture becomes a group of the shapes it draws, which stands for the part no more: the master does not give the picture again beside it. A part that is no picture is not converted.
#[test]
fn a_picture_that_is_a_part_and_is_converted_is_not_drawn_a_second_time() {
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96"><rect x="8" y="8" width="40" height="40" fill="red"/></svg>"#;
    let media = Media { part: Arc::from("/media/image1.svg"), content_type: Arc::from("image/svg+xml"), bytes: Arc::from(&svg[..]) };
    let picture = ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() };
    let sized = ShapeBuilder::new(1).group().cell("Width", "2").cell("Height", "1").cell("LocPinX", "1").cell("LocPinY", "0.5");
    let group = sized.cell("PinX", "1").cell("PinY", "0.5").child(boxed(2, "0.5"));
    let master = MasterBuilder::new().name("Framed").shape(group.child(boxed(3, "1.5").kind(ShapeType::Foreign).foreign(picture.clone())));
    let instance = ShapeBuilder::new(10)
        .master(1)
        .group()
        .cell("PinX", "4")
        .cell("PinY", "4")
        .child(ShapeBuilder::new(11).master_shape(2).kind(ShapeType::Shape));
    let instance = instance.child(ShapeBuilder::new(12).master_shape(3).kind(ShapeType::Foreign).foreign(picture));
    let mut s = session_of(DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance)).build());

    let refused = s.execute("shape.convert_to_group", &json!({ "ids": [11], "break_master": true })).unwrap_err().to_string();
    assert!(refused.contains("is in a group"), "{refused}");
    run(&mut s, "shape.convert_to_group", json!({ "ids": [12] }));
    let d = doc(&s);
    let members = live(d, 10);
    assert_eq!((members.len(), members[0]), (2, 11), "{members:?}");
    assert!(shape(d, members[1]).has_members(), "the picture is a group now");
    assert_eq!(shown(d, 10), members.into_iter().map(Some).collect::<Vec<_>>(), "and the master gives the picture no more");
    check_session(&s).unwrap();
}

/// A part of a master is not taken out of its group, so Remove from Group leaves no hole.
#[test]
fn a_part_is_not_removed_from_its_group() {
    let Cube { mut s, group, top, side } = cube();
    let refused = s.execute("shape.remove_from_group", &json!({ "ids": [top] })).unwrap_err().to_string();
    assert!(refused.contains("it cannot be removed from the group"), "{refused}");
    assert_eq!(shown(doc(&s), group), [Some(top), Some(side)]);
}

// ---- an Update of the master -----------------------------------------------------------------------------------------------------

/// A box of 1 by 1 whose pin is at (`x`, 0.5).
fn boxed(id: u32, x: &str) -> ShapeBuilder {
    let sized = ShapeBuilder::new(id).cell("Width", "1").cell("Height", "1").cell("LocPinX", "0.5").cell("LocPinY", "0.5");
    sized.cell("PinX", x).cell("PinY", "0.5")
}

/// The master "Nest": the group 1 with the box 2 and the group 3, which holds the boxes 4 and 5; and an instance of it: the group 10 with the member 11 and the group 12 of the members 13 and 14.
fn nest_drawing() -> Session {
    let framed = |id: u32, width: &str, x: &str| {
        let sized = ShapeBuilder::new(id).group().cell("Width", width).cell("Height", "1").cell("LocPinX", "0.5").cell("LocPinY", "0.5");
        sized.cell("PinX", x).cell("PinY", "0.5")
    };
    let inner = framed(3, "2", "1.5").child(boxed(4, "0.5")).child(boxed(5, "1.5"));
    let master = MasterBuilder::new().name("Nest").shape(framed(1, "3", "0.5").child(boxed(2, "0.5")).child(inner));
    let of = |id: u32, part: u32| ShapeBuilder::new(id).master_shape(part);
    let instance = ShapeBuilder::new(10).master(1).group().cell("PinX", "4").cell("PinY", "4");
    let instance = instance.child(of(11, 2)).child(of(12, 3).group().child(of(13, 4)).child(of(14, 5)));
    session_of(DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance)).build())
}

/// Opens Nest in a window, deletes the shapes `gone` of it, adds a rectangle to its outer group and updates the master and its instance → the answer.
fn update_nest(s: &mut Session, gone: &[u32]) -> Json {
    run(s, "master.edit", json!({ "master": "Nest" }));
    if !gone.is_empty() {
        delete(s, gone);
    }
    let added = id_of(&run(s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[3.0, 3.0], [4.0, 4.0]] })));
    run(s, "shape.add_to_group", json!({ "group": 1, "ids": [added] }));
    run(s, "master.close", json!({ "update": true }))
}

/// A part the person deleted stays deleted after an Update, a group of the master among them, which gets no members inside its marker. Catches new members made for the shapes that a deleted
/// group of the master holds.
#[test]
fn an_update_gives_nothing_back_to_a_part_that_was_deleted() {
    let mut s = nest_drawing();
    delete(&mut s, &[12]);
    let closed = update_nest(&mut s, &[]);
    assert_eq!((closed["members_added"].clone(), closed["members_removed"].clone()), (json!(1), json!(0)), "{closed}");
    assert_eq!(marked(doc(&s), 10), [3], "the marker of the inner group is as it was");
    let members = live(doc(&s), 10);
    assert_eq!((members.len(), members[0]), (2, 11), "the member 11 and the one for the new shape: {members:?}");
    check_session(&s).unwrap();
}

/// A shape the master lost is no part of the instance: the Update leaves no marker for it, whether the instance still had it or had it deleted.
#[test]
fn an_update_leaves_no_marker_for_a_shape_the_master_lost() {
    for deleted_before in [false, true] {
        let mut s = nest_drawing();
        if deleted_before {
            delete(&mut s, &[11]);
            assert_eq!(marked(doc(&s), 10), [2]);
        }
        let closed = update_nest(&mut s, &[2]);
        assert_eq!(marked(doc(&s), 10), [0_u32; 0], "deleted before {deleted_before}");
        assert_eq!(closed["members_removed"], json!(u32::from(!deleted_before)), "a part that was deleted is not taken away again: {closed}");
        check_session(&s).unwrap();
    }
}

// ---- a master made of a shape with a deleted part --------------------------------------------------------------------------------

/// Whether a marker stands anywhere in `list`.
fn holds_a_marker(list: &ShapeList) -> bool {
    list.iter().any(|shape| shape.del || holds_a_marker(&shape.children))
}

fn master_named<'d>(d: &'d Document, name: &str) -> &'d Master {
    d.masters.iter().find(|master| master.name.as_deref() == Some(name)).unwrap_or_else(|| panic!("no master {name}"))
}

/// A master's shapes name no master, so the marker of a part that was deleted goes with the link: the master made of the cube holds the side alone and a drop of it draws no top. Catches a
/// marker that is made plain with the other members and is left naming nothing.
#[test]
fn a_master_made_of_a_cube_with_a_deleted_part_holds_no_marker() {
    let Cube { mut s, group, top, .. } = cube();
    let colour = fill(doc(&s), top);
    delete(&mut s, &[top]);
    run(&mut s, "master.from_shapes", json!({ "page": 1, "shapes": [group], "name": "Cut cube" }));
    let master = master_named(doc(&s), "Cut cube");
    assert!(!holds_a_marker(&master.shapes), "{:?}", master.shapes);
    assert_eq!(master.shapes.iter().map(|shape| shape.children.len()).collect::<Vec<_>>(), [1], "the side alone");
    assert_eq!(marked(doc(&s), group).len(), 1, "the cube on the page keeps its own");
    delete(&mut s, &[group]);
    run(&mut s, "shape.drop", json!({ "stencil": "document", "master": "Cut cube", "page": 1, "x": 6.0, "y": 6.0 }));
    assert!(!svg(&mut s).contains(&colour), "no top comes back");
    check_session(&s).unwrap();
}

/// A part deleted from a master that was dropped in a master window: the Update puts the shapes into the master with no marker.
#[test]
fn a_part_deleted_in_a_master_window_leaves_no_marker_in_the_master() {
    let mut s = blank_session();
    let first = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    run(&mut s, "master.from_shapes", json!({ "page": 1, "shapes": [first], "name": "Box" }));
    run(&mut s, "master.edit", json!({ "master": "Box" }));
    let cube = drop_shape(&mut s, "cube", 3.0, 3.0);
    let top = shape_on_first_page(doc(&s), cube).children.iter().next().unwrap().id;
    delete(&mut s, &[top]);
    assert!(holds_a_marker(&shape_on_first_page(doc(&s), cube).children), "in the window the cube still stands for its master");
    run(&mut s, "master.close", json!({ "update": true }));
    let master = master_named(doc(&s), "Box");
    assert!(!holds_a_marker(&master.shapes), "{:?}", master.shapes);
    check_session(&s).unwrap();
}

/// The top-level shape `id` of the first page of any kind, which is what a master window draws on.
fn shape_on_first_page(d: &Document, id: u32) -> &Shape {
    d.pages.iter().next().unwrap().shapes.iter().find(|shape| shape.id == id).unwrap_or_else(|| panic!("no shape {id}"))
}

// ---- the files -------------------------------------------------------------------------------------------------------------------

/// Saved, opened, saved on as a `.vsdx` and opened again: the part is still gone, and no picture has its colour.
#[test]
fn a_deleted_part_stays_deleted_through_every_file_of_our_own() {
    for name in ["cube.vsdx", "cube.odg", "cube.diacraft"] {
        let Cube { mut s, group, top, side } = cube();
        let (colour, others) = (fill(doc(&s), top), [fill(doc(&s), group), fill(doc(&s), side)]);
        delete(&mut s, &[top]);
        let part = marked(doc(&s), group);
        let dir = Dir::new();
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let mut back = open(&dir, name);
        run(&mut back, "file.save_as", json!({ "path": dir.path("on.vsdx") }));
        for (s, what) in [(&mut back, name), (&mut open(&dir, "on.vsdx"), "on.vsdx")] {
            assert_eq!(shown(doc(s), group), [Some(side)], "{name}, {what}: the members the group shows");
            assert_eq!(marked(doc(s), group), part, "{name}, {what}: the marker is kept");
            let picture = svg(s);
            assert!(!picture.contains(&colour), "{name}, {what}: the top is not drawn: {picture}");
            assert!(others.iter().all(|other| picture.contains(other)), "{name}, {what}: the front and the side are drawn: {picture}");
            check_session(s).unwrap();
        }
    }
}

/// Runs each of `steps` on `s` (a command, its parameters and the parts that are deleted after it), saves over the file of `s` and opens it in a session of its own.
fn saved_and_opened_after_each(s: &mut Session, parts: &Parts, dir: &Dir, name: &str, steps: &[(&str, Json, usize)]) {
    for (step, (command, params, gone)) in steps.iter().enumerate() {
        run(s, command, params.clone());
        run(s, "file.save", json!({}));
        parts.check(s, *gone, &format!("{name}, step {step}, {command}, the session"));
        parts.check(&mut open(dir, name), *gone, &format!("{name}, step {step}, {command}, opened again"));
    }
}

/// The top and then the side are deleted from a cube saved as `name`, the cube that has lost both is moved, each step is undone and done again, and the file is saved over after every step: what
/// is opened from it is the state that was saved. Then the same in a drawing that is opened from a file which holds a marker already, and in one whose cube holds nothing but markers.
fn survives_save_reopen_undo_and_redo(name: &str) {
    let Cube { mut s, group, top, side } = cube();
    let parts = Parts::of(&s, group, [top, side]);
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
    parts.check(&mut open(&dir, name), 0, name);
    let delete_of = |id: u32| json!({ "ids": [id] });
    let moved = || json!({ "ids": [group], "dx": 0.5, "dy": 0.5 });
    let steps = [
        ("shape.delete", delete_of(top), 1),
        ("shape.delete", delete_of(side), 2),
        ("shape.move_by", moved(), 2),
        ("edit.undo", json!({}), 2),
        ("edit.undo", json!({}), 1),
        ("edit.undo", json!({}), 0),
        ("edit.redo", json!({}), 1),
        ("edit.redo", json!({}), 2),
        ("edit.redo", json!({}), 2),
        ("edit.undo", json!({}), 2),
        ("edit.undo", json!({}), 1),
    ];
    saved_and_opened_after_each(&mut s, &parts, &dir, name, &steps);

    let mut back = open(&dir, name);
    parts.check(&mut back, 1, &format!("{name}, opened with the top deleted"));
    let steps = [("shape.delete", delete_of(side), 2), ("edit.undo", json!({}), 1), ("edit.redo", json!({}), 2)];
    saved_and_opened_after_each(&mut back, &parts, &dir, name, &steps);

    let mut bare = open(&dir, name);
    parts.check(&mut bare, 2, &format!("{name}, opened with both deleted"));
    saved_and_opened_after_each(&mut bare, &parts, &dir, name, &[("shape.move_by", moved(), 2), ("edit.undo", json!({}), 2)]);
}

#[test]
fn a_deleted_part_survives_save_reopen_undo_and_redo_in_a_vsdx() {
    survives_save_reopen_undo_and_redo("cube.vsdx");
}

#[test]
fn a_deleted_part_survives_save_reopen_undo_and_redo_in_a_diacraft_file() {
    survives_save_reopen_undo_and_redo("cube.diacraft");
}

#[test]
fn a_deleted_part_survives_save_reopen_undo_and_redo_in_an_odg() {
    survives_save_reopen_undo_and_redo("cube.odg");
}

/// The page part of a `.vsdx` holds the marker as other programs write one: the `ID` 4294967295, the shape of the master and `Del`, with no `Type`.
#[test]
fn the_marker_of_a_deleted_part_is_written_as_a_file_holds_one() {
    let Cube { mut s, group, top, .. } = cube();
    delete(&mut s, &[top]);
    let part = marked(doc(&s), group)[0];
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({ "path": dir.path("cube.vsdx") }));
    let package = diacraft_opc::Package::read(&dir.read("cube.vsdx"), &diacraft_opc::Limits::default()).unwrap();
    let page = package.parts().find(|name| name.ends_with("/page1.xml")).unwrap().to_owned();
    let xml = String::from_utf8(package.part(&page).unwrap().to_vec()).unwrap();
    assert!(xml.contains(&format!(r#"<Shape ID="4294967295" MasterShape="{part}" Del="1"/>"#)), "{xml}");
}

/// Draw.io's cube with a face deleted is draw.io's cube no more: it is written as the group it is, the front as the group's own cell and the side as a cell in it, and not under the library name,
/// which draws all three.
#[test]
fn a_draw_io_cube_with_a_deleted_part_is_written_as_what_is_left_of_it() {
    let cell = lab("a", "shape=mxgraph.basic.isocube;fillColor=#3c78d8;", "", 100.0, 100.0, 100.0, 100.0);
    let (mut s, _dir, _) = opened_drawio("cube.drawio", &file_of(&cell));
    let group = named(doc(&s)).remove(0).id;
    let whole = saved_drawio(doc(&s));
    assert!(whole.contains("mxgraph.basic.isocube"), "{whole}");
    let parts = live(doc(&s), group);
    let (colour, side) = (fill(doc(&s), parts[0]), fill(doc(&s), parts[1]));
    assert!(colour != side && colour != "#ffffff" && colour != "#3c78d8", "the face that goes has a colour of its own: {colour} {side}");
    delete(&mut s, &parts[..1]);
    let xml = saved_drawio(doc(&s)).to_ascii_lowercase();
    assert!(!xml.contains("mxgraph.basic.isocube"), "{xml}");
    assert_eq!(xml.matches(&format!("parent=\"s{group}\"")).count(), 1, "the side alone is a cell in the group: {xml}");
    assert!(xml.contains("fillcolor=#3c78d8"), "the front is the group's own cell: {xml}");
    assert!(!xml.contains(&colour), "nothing has the colour of the face that went, {colour}: {xml}");
}

/// The two shapes that the inner group of the master Nest holds, by the numbers they have in this drawing: a `.vsdx` numbers the shapes of a master from 5, and
/// the others keep the numbers they had.
fn inner_parts(d: &Document) -> Vec<u32> {
    let master = d.masters.iter().find(|master| master.name.as_deref() == Some("Nest")).unwrap();
    let outer = master.shapes.get(0).unwrap();
    let inner = outer.children.iter().find(|member| member.kind == ShapeType::Group).unwrap();
    inner.children.iter().map(|member| member.id).collect()
}

/// A group of the master that is inside the instance and loses all its members holds its markers alone, inside the group round it: in each file, and after an undo.
#[test]
fn a_group_in_a_group_that_loses_its_members_keeps_their_markers_in_each_file() {
    for (name, parts) in [("nest.vsdx", vec![8, 9]), ("nest.diacraft", vec![4, 5]), ("nest.odg", vec![4, 5])] {
        let mut s = nest_drawing();
        let dir = Dir::new();
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        delete(&mut s, &[13, 14]);
        assert_eq!(marked(doc(&s), 12), [4, 5], "{name}: the drawing on the screen keeps its numbers");
        let steps = [("", vec![], parts.clone()), ("edit.undo", vec![Some(13), Some(14)], vec![]), ("edit.redo", vec![], parts.clone())];
        for (step, members, markers) in steps {
            if !step.is_empty() {
                run(&mut s, step, json!({}));
            }
            run(&mut s, "file.save", json!({}));
            let back = open(&dir, name);
            assert_eq!(inner_parts(doc(&back)), parts, "{name}, after {step:?}: the numbers of the master's shapes");
            assert_eq!((shown(doc(&back), 12), marked(doc(&back), 12)), (members, markers), "{name}, after {step:?}");
            assert_eq!((shown(doc(&back), 10), marked(doc(&back), 10)), (vec![Some(11), Some(12)], vec![]), "{name}, after {step:?}");
            check_session(&back).unwrap();
        }
    }
}

/// A connector glued to the cube and a comment on it stay with it when a save into an `.odg` writes the cube anew, as it has lost both parts, and when an undo brings one back.
#[test]
fn what_is_tied_to_a_cube_stays_with_it_when_an_odg_save_writes_it_anew() {
    let Cube { mut s, group, top, side } = cube();
    let beside = drop_shape(&mut s, "rectangle", 8.0, 5.0);
    run(&mut s, "connector.add", json!({ "from": { "id": beside }, "to": { "id": group } }));
    run(&mut s, "comment.add", json!({ "id": group, "text": "on the cube" }));
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({ "path": dir.path("tied.odg") }));
    let ties = |s: &mut Session| {
        let glued = doc(s).pages.iter().next().unwrap().connects.iter().filter(|c| c.to_sheet == group).count();
        (glued, run(s, "comment.list", json!({})).to_string().contains("on the cube"))
    };
    let tied = ties(&mut s);
    assert_eq!(tied, (1, true));
    delete(&mut s, &[top, side]);
    for step in ["", "edit.undo"] {
        if !step.is_empty() {
            run(&mut s, step, json!({}));
        }
        run(&mut s, "file.save", json!({}));
        let mut back = open(&dir, "tied.odg");
        assert_eq!(ties(&mut back), tied, "after {step:?}");
        check_session(&back).unwrap();
    }
}

/// The path of the front of a cube in the markup of `content`, which holds a whole cube alone: the one of its three figures with no slanted edge.
fn front_path(content: &str) -> String {
    let paths = content.split("draw:enhanced-path=\"").skip(1).filter_map(|rest| rest.split('"').next());
    let upright = |path: &&str| {
        let numbers: Vec<f64> = path.split(' ').filter_map(|word| word.parse().ok()).collect();
        let corners = numbers.as_chunks::<2>().0;
        corners.windows(2).all(|leg| leg[0][0] == leg[1][0] || leg[0][1] == leg[1][1])
    };
    let fronts: Vec<&str> = paths.filter(upright).collect();
    let [front] = fronts[..] else { panic!("a cube has one figure with no slanted edge: {fronts:?} in {content}") };
    format!("draw:enhanced-path=\"{front}\"")
}

/// Another program draws what the markup says. A cube that has lost both parts in a drawing opened from an `.odg` is one element there, and that element still draws the front (the path a cube
/// dropped and saved has): the cube by itself and one inside a group.
#[test]
fn another_program_still_draws_the_front_of_a_cube_that_lost_both_parts_in_an_opened_odg() {
    let mut front = String::new();
    for nested in [false, true] {
        let Cube { mut s, group, top, side } = cube();
        if nested {
            let beside = drop_shape(&mut s, "rectangle", 8.0, 5.0);
            run(&mut s, "shape.group", json!({ "ids": [group, beside] }));
        }
        let dir = Dir::new();
        run(&mut s, "file.save_as", json!({ "path": dir.path("cube.odg") }));
        let whole = part_of(&dir.read("cube.odg"), "content.xml");
        if !nested {
            front = front_path(&whole);
        }
        assert!(whole.contains(&front), "nested {nested}: a whole cube draws its front, {front}: {whole}");
        let mut back = open(&dir, "cube.odg");
        for part in [top, side] {
            delete(&mut back, &[part]);
            run(&mut back, "file.save", json!({}));
        }
        let content = part_of(&dir.read("cube.odg"), "content.xml");
        assert!(content.contains(&front), "nested {nested}: {front}: {content}");
        check_session(&back).unwrap();
    }
}
