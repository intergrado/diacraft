//! What a VSDX file says of our lists to a program that lays their items out by `User` rows (`docs/commands/file.md`): the member at the head says that it is the heading and that the
//! items are below it, and the list says which way they go. The rows are in the file and not in the drawing.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, RawAttrs, Resolver, RowKey, SectionKey, Shape, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::all_masters;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The masters with a list under a band.
const CLASSES: [&str; 3] = ["uml-class.class", "uml-class.interface", "uml-class.enumeration"];

/// The two rows of the band, and what they say.
const ROWS: [(&str, &str); 2] = [("msvStructureType", "Heading"), ("msvSDContainerHeadingEdge", "Bottom")];

/// The row of a list that says which way its items go.
const WAY: &str = "msvSDListDirection";

/// The place of the band among the parts of a class: the outline is before it, the keyword line and the box of the parameters behind it.
const BAND: usize = 1;

/// The other lists with a member at their head, each with the place of it, and all lists whose master does not say which way they go, with the number of the way: 0 to the right and 2 down.
const HEADS: [(&str, usize); 7] = [
    ("uml-sequence.alternative-fragment", 1),
    ("todo-list.task-list", 0),
    ("todo-list.task-list-2", 0),
    ("todo-list.task-list-3", 1),
    ("todo-list.task-list-4", 0),
    ("ui-controls.list-box", 0),
    ("data-legend.outer-list", 1),
];
const WAYS: [(&str, &str); 11] = [
    ("uml-sequence.alternative-fragment", "2"),
    ("todo-list.task-list", "2"),
    ("todo-list.task-list-2", "2"),
    ("todo-list.task-list-3", "2"),
    ("todo-list.task-list-4", "2"),
    ("ui-controls.list-box", "2"),
    ("ui-controls.tree-control", "2"),
    ("ui-toolbars.drop-down-menu", "2"),
    ("ui-toolbars.menu-bar", "0"),
    ("ui-dialogs.tab-bar", "0"),
    ("ui-dialogs.status-bar", "0"),
];

/// The lists whose master does not say at which side its items stand, and the side: 0 at the left or the top and 2 at the right or the bottom.
const SIDES: [(&str, &str); 5] = [
    ("ui-controls.list-box", "0"),
    ("ui-controls.tree-control", "0"),
    ("ui-toolbars.drop-down-menu", "0"),
    ("ui-dialogs.tab-bar", "0"),
    ("ui-dialogs.status-bar", "2"),
];

/// The entities with attributes on a drop, whose head the file adds as their first member.
const ENTITIES: [&str; 2] = ["crows-foot.entity", "crows-foot.entity-with-attributes"];

/// The stencils with a list among their masters.
const STENCILS: [&str; 11] = [
    "crows-foot",
    "data-legend",
    "idef1x",
    "todo-list",
    "ui-controls",
    "ui-dialogs",
    "ui-toolbars",
    "uml-class",
    "uml-database",
    "uml-sequence",
    "xfunc",
];

pub(super) fn blank() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    s
}

pub(super) fn drop_at(s: &mut Session, master: &str, (x, y): (f64, f64)) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y})))
}

/// The drawing as the file `name` holds it.
pub(super) fn in_the_file(dir: &Dir, name: &str) -> Document {
    diacraft_vsdx::read(&dir.read(name), &diacraft_vsdx::Limits::default()).expect("the file reads").0
}

/// Saves the drawing as `name`, which leaves it as it was. → the drawing as the file holds it.
pub(super) fn saved(s: &mut Session, dir: &Dir, name: &str) -> Document {
    let (pages, masters) = (doc(s).pages.clone(), doc(s).masters.clone());
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
    assert!(doc(s).pages == pages && doc(s).masters == masters, "the drawing in the session is as it was");
    in_the_file(dir, name)
}

/// What the shape itself holds in the two rows, "" for a row it lacks.
fn own(shape: &Shape) -> [String; 2] {
    let held = |row: &str| {
        let section = shape.sheet.section(&SectionKey::new("User", None))?;
        Some(section.row(&RowKey::name(row))?.cells.get("Value")?.value.as_ref()?.text().to_owned())
    };
    ROWS.map(|(row, _)| held(row).unwrap_or_default())
}

/// What the `User` row `row` of the shape at `at` says, by its master where the shape holds nothing itself, "" for no row.
pub(super) fn row_of(d: &Document, at: &ShapeRef, row: &str) -> String {
    let (res, sheet) = (Resolver::new(d), SheetRef::Shape(at.clone()));
    let found = res.resolve(&sheet, &CellAddr::in_row("User", None, RowKey::name(row), "Value"));
    found.and_then(|found| found.value.cell?.value.as_ref()).map(|value| value.text().to_owned()).unwrap_or_default()
}

/// The number in the cell `cell` of the shape at `at`, or in its `User` row of that name, 0 for none.
pub(super) fn number_of(d: &Document, at: &ShapeRef, cell: &str) -> f64 {
    let (res, sheet) = (Resolver::new(d), SheetRef::Shape(at.clone()));
    let addr = if cell.starts_with("msv") { CellAddr::in_row("User", None, RowKey::name(cell), "Value") } else { CellAddr::direct(cell) };
    res.resolve(&sheet, &addr).and_then(|found| found.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

/// What the member at `place` of the list `id` of page 1 says.
pub(super) fn head(d: &Document, id: u32, place: usize) -> [String; 2] {
    let list = d.find_shape(Owner::Page(1), id).expect("the list");
    ROWS.map(|(row, _)| row_of(d, &list.child(u32::try_from(place).unwrap()), row))
}

/// What the band of the class `id` of page 1 says.
fn said(d: &Document, id: u32) -> [String; 2] {
    head(d, id, BAND)
}

fn heading() -> [String; 2] {
    ROWS.map(|(_, word)| word.to_owned())
}

fn nothing() -> [String; 2] {
    [String::new(), String::new()]
}

/// The shapes of the drawing that say themselves that they are a heading, or name its edge: `m<master>:<path>` and `p<page>:<path>`. (A list and a container say in the first row what they are.)
pub(super) fn holders(d: &Document) -> Vec<String> {
    let owners = d.masters.iter().map(|m| (Owner::Master(m.id), &m.shapes)).chain(d.pages.iter().map(|p| (Owner::Page(p.id), &p.shapes)));
    let mut out = Vec::new();
    for (owner, shapes) in owners {
        let mut work: Vec<(ShapeRef, &Shape)> = shapes.iter().zip(0..).map(|(shape, at)| (ShapeRef::top(owner, at), &**shape)).collect();
        while let Some((at, shape)) = work.pop() {
            let [structure, edge] = own(shape);
            if structure == "Heading" || !edge.is_empty() {
                out.push(match owner {
                    Owner::Master(id) => format!("m{id}:{:?}", at.path),
                    Owner::Page(id) => format!("p{id}:{:?}", at.path),
                });
            }
            work.extend(shape.children.iter().zip(0..).map(|(member, n)| (at.child(n), &**member)));
        }
    }
    out.sort();
    out
}

fn class_master(d: &Document) -> u32 {
    d.masters.iter().find(|m| CLASSES.iter().any(|class| m.name_u.as_deref() == class.split('.').nth(1).map(capital).as_deref())).expect("a class").id
}

fn capital(word: &str) -> String {
    word[..1].to_uppercase() + &word[1..]
}

#[test]
fn the_band_of_a_class_says_in_the_file_that_it_is_the_heading_and_the_drawing_does_not() {
    for master in CLASSES {
        for name in ["class.vsdx", "class.vstx", "class.vssx"] {
            let (dir, mut s) = (Dir::new(), blank());
            let id = drop_at(&mut s, master, (3.0, 8.0));
            let file = saved(&mut s, &dir, name);
            assert_eq!(holders(doc(&s)), Vec::<String>::new(), "{master}: the drawing");
            assert_eq!(holders(&file), [format!("m{}:[0, {BAND}]", class_master(&file))], "{master}, {name}: the band of the master alone");
            // A stencil holds the masters and no shape of a page.
            if !name.ends_with(".vssx") {
                assert_eq!(said(&file, id), heading(), "{master}, {name}: the band of the class");
            }
        }
    }
}

#[test]
fn a_list_with_a_member_at_its_head_says_so_and_every_list_says_which_way_it_goes() {
    let (dir, mut s) = (Dir::new(), blank());
    let mut lists = Vec::new();
    for (n, master) in all_masters().filter(|master| master.id.split_once('.').is_some_and(|(stencil, _)| STENCILS.contains(&stencil))).enumerate() {
        let (x, y) = (3.0 + 6.0 * f64::from(u32::try_from(n % 12).unwrap()), 3.0 + 6.0 * f64::from(u32::try_from(n / 12).unwrap()));
        let Ok(made) = s.execute("shape.drop", &json!({"master": master.id, "page": 1, "x": x, "y": y})) else { continue };
        // (A drop that fills a shape or makes a structure of several answers no shape of its own.)
        let Some(id) = made["id"].as_u64().and_then(|id| u32::try_from(id).ok()) else { continue };
        let Some(at) = doc(&s).find_shape(Owner::Page(1), id) else { continue };
        if row_of(doc(&s), &at, "msvStructureType") == "List" {
            lists.push((master.id, id, row_of(doc(&s), &at, WAY)));
        }
    }
    let unsaid: Vec<&str> = lists.iter().filter(|(.., way)| way.is_empty()).map(|(master, ..)| *master).collect();
    let mut listed = WAYS.map(|(master, _)| master);
    listed.sort_unstable();
    let mut found = unsaid.clone();
    found.sort_unstable();
    assert_eq!(found, listed, "the lists whose master does not say it");
    let file = saved(&mut s, &dir, "lists.vsdx");
    for (master, id, way) in &lists {
        let at = file.find_shape(Owner::Page(1), *id).unwrap();
        let want = WAYS.iter().find(|(listed, _)| listed == master).map_or(way.as_str(), |(_, way)| way);
        assert_eq!(row_of(&file, &at, WAY), want, "{master}");
        if let Some((_, place)) = HEADS.iter().find(|(listed, _)| listed == master) {
            assert_eq!((head(&file, *id, *place), head(doc(&s), *id, *place)), (heading(), nothing()), "{master}");
        }
    }
    assert!(HEADS.iter().all(|(master, _)| lists.iter().any(|(list, ..)| list == master)), "every one of them was made: {lists:?}");
    // The file opened again is the drawing without them.
    let again = opened(&dir.path("lists.vsdx"));
    assert!(lists.iter().all(|(_, id, way)| row_of(doc(&again), &doc(&again).find_shape(Owner::Page(1), *id).unwrap(), WAY) == *way));
    assert_eq!(holders(doc(&again)), Vec::<String>::new());
}

/// A program that lays the items out by what the file says finds the box that is drawn: the head, the items, the room between them and the margin round them.
#[test]
fn the_box_of_a_list_is_the_one_that_its_rows_make() {
    let (dir, mut s) = (Dir::new(), blank());
    let mut lists = Vec::new();
    let made = HEADS.map(|(master, _)| master).into_iter().chain(WAYS.map(|(master, _)| master)).chain(CLASSES).chain(ENTITIES);
    let mut masters: Vec<&str> = made.collect();
    masters.sort_unstable();
    masters.dedup();
    for (n, master) in masters.into_iter().enumerate() {
        let place = f64::from(u32::try_from(n).unwrap());
        let id = drop_at(&mut s, master, (3.0 + 6.0 * (place % 5.0), 3.0 + 6.0 * (place / 5.0).floor()));
        let info = run(&mut s, "list.info", json!({"page": 1, "id": id}));
        let items: Vec<u32> = info["items"].as_array().unwrap().iter().map(|item| u32::try_from(item.as_u64().unwrap()).unwrap()).collect();
        lists.push((master, id, items));
    }
    let file = saved(&mut s, &dir, "boxes.vsdx");
    let place = |id: u32| file.find_shape(Owner::Page(1), id).unwrap();
    for (master, id, items) in lists.iter().filter(|(.., items)| !items.is_empty()) {
        let at = place(*id);
        let (spacing, margin) = (number_of(&file, &at, "msvSDListSpacing"), number_of(&file, &at, "msvSDContainerMargin"));
        let (along, across) = if number_of(&file, &at, WAY) == 0.0 { ("Width", "Height") } else { ("Height", "Width") };
        let band = HEADS.iter().find(|(listed, _)| listed == master).map(|(_, place)| *place);
        let band = band.or(CLASSES.contains(master).then_some(BAND)).or(ENTITIES.contains(master).then_some(0));
        let head = band.map_or(0.0, |place| number_of(&file, &at.child(u32::try_from(place).unwrap()), "Height"));
        let sizes: Vec<f64> = items.iter().map(|item| number_of(&file, &place(*item), along)).collect();
        let gaps = spacing * f64::from(u32::try_from(items.len() - 1).unwrap());
        let long = head + sizes.iter().sum::<f64>() + gaps + 2.0 * margin;
        let wide = items.iter().map(|item| number_of(&file, &place(*item), across)).fold(0.0, f64::max) + 2.0 * margin;
        for (what, drawn, made) in [(along, number_of(&file, &at, along), long), (across, number_of(&file, &at, across), wide)] {
            assert!((drawn - made).abs() < 0.001, "{master}: {what} is {drawn} and its rows make {made}");
        }
    }
    assert!(lists.iter().filter(|(.., items)| !items.is_empty()).count() >= 15, "{lists:?}");
    for (master, side) in SIDES {
        let id = lists.iter().find(|(list, ..)| *list == master).unwrap().1;
        let there = |d: &Document| row_of(d, &d.find_shape(Owner::Page(1), id).unwrap(), "msvSDListAlignment");
        assert_eq!((there(&file).as_str(), there(doc(&s)).as_str()), (side, ""), "{master}");
        assert_eq!(there(doc(&opened(&dir.path("boxes.vsdx")))), "", "{master}: opened");
    }
}

#[test]
fn a_class_with_a_stereotype_in_a_container_or_in_a_group_says_it_too() {
    let (dir, mut s) = (Dir::new(), blank());
    let plain = drop_at(&mut s, "uml-class.class", (2.0, 9.0));
    let marked = drop_at(&mut s, "uml-class.class", (6.0, 9.0));
    run(&mut s, "shape.run_action", json!({"page": 1, "id": marked, "row": "Row_2"}));
    let held = drop_at(&mut s, "uml-class.interface", (2.0, 5.0));
    run(&mut s, "container.add", json!({"page": 1, "ids": [held]}));
    let (inner, beside) = (drop_at(&mut s, "uml-class.enumeration", (6.0, 5.0)), drop_at(&mut s, "rectangle", (6.0, 2.0)));
    run(&mut s, "shape.group", json!({"page": 1, "ids": [inner, beside]}));
    let file = saved(&mut s, &dir, "classes.vsdx");
    for id in [plain, marked, held, inner] {
        assert_eq!(said(&file, id), heading(), "class {id}");
    }
    // The masters say it for all of them. On the page stands the title of the container alone, which has no master.
    let on_the_page: Vec<String> = holders(&file).into_iter().filter(|at| at.starts_with('p')).collect();
    assert_eq!(on_the_page, ["p1:[0, 0]"]);
}

/// A class whose parts take after no master, as a copy that another program cut loose holds them.
#[test]
fn a_band_that_takes_after_no_master_says_it_itself() {
    let (dir, mut s) = (Dir::new(), blank());
    let id = drop_at(&mut s, "uml-class.class", (3.0, 8.0));
    s.edit("cut the band loose", |d| {
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        let master = d.shape(&at).unwrap().master.unwrap();
        let band = Arc::clone(&d.master(master).unwrap().shapes.get(0).unwrap().children.get(BAND).unwrap().sheet);
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        page.edit_shapes(|shapes| {
            let class = Arc::make_mut(shapes.get_mut(at.path[0] as usize).unwrap());
            let part = Arc::make_mut(class.children.get_mut(BAND).unwrap());
            (part.master_shape, part.sheet) = (None, band);
        });
        Ok(())
    })
    .unwrap();
    let file = saved(&mut s, &dir, "loose.vsdx");
    assert_eq!(said(&file, id), heading());
    assert!(holders(&file).contains(&format!("p1:[0, {BAND}]")), "{:?}", holders(&file));
}

#[test]
fn the_class_of_another_program_gets_nothing_and_a_band_with_a_word_of_its_own_keeps_it() {
    let (dir, mut s) = (Dir::new(), blank());
    let id = drop_at(&mut s, "uml-class.class", (3.0, 8.0));
    s.edit("another program's", |d| {
        for at in 0..d.masters.len() {
            let master = Arc::make_mut(d.masters.get_mut(at).unwrap());
            master.unique_id = Some(format!("{{11111111-2222-4333-8444-{at:012}}}").into());
            let mut raw = RawAttrs::default();
            for (name, value) in master.raw.iter() {
                raw.push(name, if name == "BaseID" { "{55555555-2222-4333-8444-000000000001}" } else { value });
            }
            master.raw = raw;
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(holders(&saved(&mut s, &dir, "theirs.vsdx")), Vec::<String>::new());

    let mut s = blank();
    let ours = drop_at(&mut s, "uml-class.class", (3.0, 8.0));
    assert_eq!(ours, id);
    let master = class_master(doc(&s));
    let band = doc(&s).master(master).unwrap().shapes.get(0).unwrap().children.get(BAND).unwrap().id;
    run(&mut s, "sheet.add_row", json!({"master": master, "id": band, "section": "User", "name": ROWS[0].0}));
    run(&mut s, "sheet.set_cell", json!({"master": master, "id": band, "cell": format!("User.{}.Value", ROWS[0].0), "formula": "\"Callout\""}));
    assert_eq!(said(&saved(&mut s, &dir, "word.vsdx"), ours), ["Callout".to_owned(), String::new()]);
}

/// A person says by a formula which way the items of a bar go. It comes to the number of the bar as it lies there, and to the other one when the bar is turned up.
#[test]
fn a_way_that_a_formula_works_out_is_kept_by_an_open_and_by_the_next_save() {
    for master in ["ui-dialogs.tab-bar", "ui-dialogs.status-bar"] {
        let (dir, mut s) = (Dir::new(), blank());
        let id = drop_at(&mut s, master, (8.0, 8.0));
        run(&mut s, "sheet.add_row", json!({"id": id, "page": 1, "section": "User", "name": WAY}));
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": format!("User.{WAY}"), "formula": "IF(Width>Height,0,2)"}));
        let way = |d: &Document| row_of(d, &d.find_shape(Owner::Page(1), id).unwrap(), WAY);
        assert_eq!(way(&saved(&mut s, &dir, "bar.vsdx")), "0", "{master}: the file");
        let mut again = opened(&dir.path("bar.vsdx"));
        run(&mut again, "shape.resize", json!({"id": id, "page": 1, "x": 8.0, "y": 8.0, "width": 1.0, "height": 4.0}));
        assert_eq!(way(doc(&again)), "2", "{master}: the bar turned up in the drawing that was opened");
        assert_eq!(way(&saved(&mut again, &dir, "again.vsdx")), "2", "{master}: the next save");
    }
}

/// The file opened again is the drawing that was saved, whichever of the two is compared with the other, and it is written again with one row of each name.
#[test]
fn the_file_reads_as_the_drawing_that_was_saved() {
    let (dir, mut s) = (Dir::new(), blank());
    let id = drop_at(&mut s, "uml-class.class", (3.0, 8.0));
    let first = saved(&mut s, &dir, "class.vsdx");
    run(&mut s, "file.save_as", json!({ "path": dir.path("class.diacraft") }));
    let compared = |s: &mut Session, name: &str| run(s, "drawing.compare", json!({ "other": dir.path(name) }));
    let told = |answer: &Value| answer["same"] == true;
    let answer = compared(&mut s, "class.vsdx");
    assert!(told(&answer), "the drawing with its file: {answer:#}");
    let mut again = opened(&dir.path("class.vsdx"));
    let answer = compared(&mut again, "class.diacraft");
    assert!(told(&answer), "the file with the drawing: {answer:#}");
    let twice = saved(&mut again, &dir, "again.vsdx");
    assert_eq!((said(&twice, id), holders(&twice)), (heading(), holders(&first)));
    let count = |d: &Document| {
        let band = d.master(class_master(d)).unwrap().shapes.get(0).unwrap().children.get(BAND).unwrap();
        band.sheet.section(&SectionKey::new("User", None)).unwrap().rows.len()
    };
    assert_eq!(count(&twice), count(&first));
    // The members are laid out as before in the file opened again.
    let heights = |d: &Document| -> Vec<Option<f64>> {
        let page = d.page(1).unwrap();
        page.shapes.iter().map(|shape| shape.sheet.cell("PinY")?.value.as_ref()?.number()).collect()
    };
    assert_eq!(heights(doc(&again)), heights(doc(&s)));
}
