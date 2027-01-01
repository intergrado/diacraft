//! What a VSDX file says of the head of an entity of the database stencils (`docs/commands/file.md`): the entity is a group there with one member that has the box of the name and says
//! that it is the heading. The drawing has single shapes, before the save and after an opening.

use diacraft_doc::{Document, Owner, Shape, ShapeType, Value as Held};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of};
use crate::run;
use crate::support::native_common::{Dir, opened};

const ENTITIES: [&str; 4] = ["crows-foot.entity", "crows-foot.entity-with-attributes", "uml-database.entity", "idef1x.entity"];

/// The number of the member in a master, whose own shape has the one before.
const IN_THE_MASTER: u32 = 6;

fn blank() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    s
}

fn drop_at(s: &mut Session, master: &str, (x, y): (f64, f64)) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y})))
}

fn in_the_file(dir: &Dir, name: &str) -> Document {
    diacraft_vsdx::read(&dir.read(name), &diacraft_vsdx::Limits::default()).expect("the file reads").0
}

/// Saves the drawing as `name`, which leaves it as it was. → the drawing as the file holds it.
fn saved(s: &mut Session, dir: &Dir, name: &str) -> Document {
    let (pages, masters) = (doc(s).pages.clone(), doc(s).masters.clone());
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
    assert!(doc(s).pages == pages && doc(s).masters == masters, "the drawing in the session is as it was");
    in_the_file(dir, name)
}

fn shape(d: &Document, id: u32) -> &Shape {
    d.shape(&d.find_shape(Owner::Page(1), id).expect("the shape")).expect("the shape")
}

/// The first shape of the master of the shape `id`.
fn top(d: &Document, id: u32) -> &Shape {
    d.master(shape(d, id).master.expect("a master")).expect("the master").shapes.get(0).expect("its shape")
}

fn number(shape: &Shape, cell: &str) -> f64 {
    held(shape, cell).unwrap_or_else(|| panic!("no number in {cell}"))
}

fn held(shape: &Shape, cell: &str) -> Option<f64> {
    shape.sheet.cell(cell).and_then(|cell| cell.value.as_ref()).and_then(Held::number)
}

/// What the member says in its two rows.
fn words(member: &Shape) -> Vec<(String, String)> {
    let rows = member.sheet.sections.iter().filter(|section| section.name.as_str() == "User").flat_map(|section| section.rows.iter());
    let word = |cells: &diacraft_doc::Row| cells.cells.get("Value").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned());
    rows.map(|row| (row.name.as_deref().unwrap_or_default().to_owned(), word(row).unwrap_or_default())).collect()
}

/// Checks that the entity `id` of the file is a group with the one member, `high` high at its top, and its master too. → the number of the member.
fn check(file: &Document, id: u32, high: f64) -> u32 {
    let entity = shape(file, id);
    for (group, named) in [(entity, Some(IN_THE_MASTER)), (top(file, id), None)] {
        assert_eq!((group.kind.clone(), group.children.len()), (ShapeType::Group, 1), "{id}");
        let member = group.children.get(0).unwrap();
        assert_eq!((member.kind.clone(), member.master_shape, member.master, member.text.is_none()), (ShapeType::Shape, named, None, true), "{id}");
        let said = [("msvStructureType", "Heading"), ("msvSDContainerHeadingEdge", "Bottom")].map(|(row, word)| (row.to_owned(), word.to_owned()));
        assert_eq!(words(member), said, "{id}");
        assert_eq!((number(member, "FillPattern"), number(member, "LinePattern")), (0.0, 0.0), "{id}");
    }
    let member = entity.children.get(0).unwrap();
    let close = |a: f64, b: f64| (a - b).abs() < 1.0e-6;
    // (A side that the entity does not hold itself is its master's.)
    let side = |cell: &str| held(entity, cell).unwrap_or_else(|| number(top(file, id), cell));
    assert!(close(number(member, "Height"), high) && close(number(member, "Width"), side("Width")), "{id}: the box of the name");
    assert!(close(number(member, "PinY"), side("Height") - high / 2.0), "{id}: at the top");
    member.id
}

fn is_plain(d: &Document, id: u32) -> bool {
    [shape(d, id), top(d, id)].iter().all(|shape| shape.kind == ShapeType::Shape && shape.children.is_empty())
}

/// The numbers of all shapes of the page, in order.
fn numbers(d: &Document) -> Vec<u32> {
    let mut all: Vec<u32> = d.page(1).unwrap().shapes.walk().map(|(shape, _)| shape.id).collect();
    all.sort_unstable();
    all
}

/// The height of the box of the name.
fn header(d: &Document, id: u32) -> f64 {
    let rows = shape(d, id).sheet.sections.iter().chain(top(d, id).sheet.sections.iter()).filter(|section| section.name.as_str() == "User");
    let of = |row: &std::sync::Arc<diacraft_doc::Row>| row.cells.get("Value").and_then(|cell| cell.value.as_ref()).and_then(Held::number);
    rows.flat_map(|section| section.rows.iter()).find(|row| row.name.as_deref() == Some("HdrHgt")).and_then(of).unwrap_or(0.393_700_787)
}

#[test]
fn an_entity_is_a_group_with_its_head_in_the_file_and_a_single_shape_in_the_drawing() {
    for master in ENTITIES {
        for name in ["entity.vsdx", "entity.vstx"] {
            let (dir, mut s) = (Dir::new(), blank());
            let id = drop_at(&mut s, master, (3.0, 8.0));
            assert!(is_plain(doc(&s), id), "{master}: the drawing");
            let (before, ties) = (numbers(doc(&s)), doc(&s).page(1).unwrap().shapes.len());
            let file = saved(&mut s, &dir, name);
            let member = check(&file, id, header(doc(&s), id));
            assert!(!before.contains(&member), "{master}: a number of its own");
            assert_eq!(file.page(1).unwrap().shapes.len(), ties, "{master}: nothing stands beside the entity that did not before");
            let identity = |d: &Document| {
                let master = d.master(shape(d, id).master.unwrap()).unwrap();
                (master.unique_id.clone(), master.raw.get("BaseID").map(str::to_owned))
            };
            assert_eq!(identity(&file), identity(doc(&s)), "{master}");
        }
    }
}

#[test]
fn the_file_opens_as_the_drawing_that_was_saved_and_a_save_with_no_edit_writes_the_same_bytes() {
    for master in ENTITIES {
        let (dir, mut s) = (Dir::new(), blank());
        let id = drop_at(&mut s, master, (3.0, 8.0));
        saved(&mut s, &dir, "entity.vsdx");
        run(&mut s, "file.save_as", json!({ "path": dir.path("entity.diacraft") }));
        let mut again = opened(&dir.path("entity.vsdx"));
        assert!(is_plain(doc(&again), id), "{master}: opened");
        assert_eq!(numbers(doc(&again)), numbers(doc(&s)), "{master}");
        for (s, other) in [(&mut s, "entity.vsdx"), (&mut again, "entity.diacraft")] {
            let answer = run(s, "drawing.compare", json!({ "other": dir.path(other) }));
            assert_eq!(answer["same"], true, "{master}: {answer:#}");
        }
        let bytes = dir.read("entity.vsdx");
        run(&mut again, "file.save", json!({}));
        assert!(dir.read("entity.vsdx") == bytes, "{master}: a save with no edit");
    }
}

/// The member keeps its number while the entity grows, and the entities in a group and in a container have one too, each with a number of its own.
#[test]
fn the_member_follows_its_entity_and_keeps_its_number() {
    let (dir, mut s) = (Dir::new(), blank());
    let first = drop_at(&mut s, "crows-foot.entity", (3.0, 9.0));
    let grouped = drop_at(&mut s, "uml-database.entity", (8.0, 9.0));
    let beside = drop_at(&mut s, "rectangle", (8.0, 5.0));
    run(&mut s, "shape.group", json!({"page": 1, "ids": [grouped, beside]}));
    let held = drop_at(&mut s, "idef1x.entity", (3.0, 4.0));
    run(&mut s, "container.add", json!({"page": 1, "ids": [held]}));
    let file = saved(&mut s, &dir, "entities.vsdx");
    let members = [first, grouped, held].map(|id| check(&file, id, header(doc(&s), id)));
    let mut all = numbers(&file);
    all.dedup();
    assert_eq!(all.len(), numbers(&file).len(), "no number twice");
    let low = header(doc(&s), first);
    run(
        &mut s,
        "shape.set_text",
        json!({"page": 1, "id": first, "text": "A name that is much too long for one line of an entity of this width, and so has three of them"}),
    );
    let high = header(doc(&s), first);
    assert!(high > low + 0.05, "the head grew: {low} {high}");
    drop_at(&mut s, "rectangle", (12.0, 5.0));
    run(&mut s, "file.save", json!({}));
    let file = in_the_file(&dir, "entities.vsdx");
    assert_eq!([(first, high), (grouped, header(doc(&s), grouped)), (held, header(doc(&s), held))].map(|(id, high)| check(&file, id, high)), {
        // The rectangle took the number of the member that comes after the highest of the drawing, which gets another one.
        let mut now = members;
        now[0] = shape(&file, first).children.get(0).unwrap().id;
        now
    });
    let mut all = numbers(&file);
    all.dedup();
    assert_eq!(all.len(), numbers(&file).len(), "no number twice");
}
