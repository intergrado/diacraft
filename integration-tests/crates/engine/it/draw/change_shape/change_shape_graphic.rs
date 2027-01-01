//! Change Shape of a shape with a data graphic (`docs/commands/shapes.md`): the graphic is drawn again
//! on the changed shape, through `Session::execute` as the control channel, the CLI and MCP call the commands.

use diacraft_doc::{CellAddr, Document, FormulaSlot, Owner, Resolver, RowKey, SectionKey, Shape, ShapeRef, ShapeType, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape_with};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::stencil::store::stencil_open::{CT_STENCIL, Dir, box_cells, ids, open};
use crate::{blank_session, check_session, run, snapshot};

const RED: &str = "#ff0000";
const GREEN: &str = "#00ff00";
const OWN: &str = "#123456";

/// The three items of the vector: a Text callout, a Progress bar and Flags, each at a place of its own, all of Cost.
fn three_items() -> Json {
    json!([
        {"type": "text", "style": "Text callout", "field": "{Cost}", "horizontal": "far_right", "vertical": "middle"},
        {"type": "data_bar", "style": "Progress bar", "field": "{Cost}", "horizontal": "center", "vertical": "below"},
        {"type": "icon_set", "style": "Flags", "field": "{Cost}", "horizontal": "left", "vertical": "top", "rules": [
            {"operator": "greater_than", "operands": [30]}, {"operator": "less_than", "operands": [30]},
            {"operator": "not_used"}, {"operator": "not_used"}, {"operator": "not_used"}
        ]}
    ])
}

fn define(s: &mut Session, name: &str, items: Json) {
    run(s, "data_graphic.define", json!({"name": name, "items": items}));
}

fn give(s: &mut Session, name: &str, ids: &[u32]) {
    run(s, "data_graphic.apply", json!({"graphic": name, "ids": ids}));
}

fn cost(s: &mut Session, id: u32, value: &str) {
    run(s, "shapedata.define", json!({"id": id, "fields": [{"label": "Cost", "name": "Cost", "type": "number", "value": value}]}));
}

/// A rectangle with Cost 40 and the graphic of [`three_items`].
fn with_three(s: &mut Session) -> u32 {
    let a = drop_shape(s, "rectangle", 4.0, 5.0);
    cost(s, a, "40");
    define(s, "Three", three_items());
    give(s, "Three", &[a]);
    assert_eq!(members(s, a).len(), 3, "the vector: three members before the change");
    a
}

fn change(s: &mut Session, id: u32, master: &str) -> u32 {
    let said = run(s, "shape.change", json!({"ids": [id], "master": master}));
    now_of(&said, id)
}

/// The `ID` the shape that had `was` has after the change the answer `said` is of.
fn now_of(said: &Json, was: u32) -> u32 {
    let pair = said["renumbered"].as_array().and_then(|all| all.iter().find(|p| p["was"] == json!(was)));
    pair.and_then(|p| p["now"].as_u64()).and_then(|n| u32::try_from(n).ok()).unwrap_or_else(|| panic!("shape {was} took no new ID: {said}"))
}

fn place_of(d: &Document, id: u32) -> ShapeRef {
    d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"))
}

fn shape(s: &Session, id: u32) -> Shape {
    (**doc(s).shape(&place_of(doc(s), id)).unwrap()).clone()
}

fn text_at(s: &Session, id: u32, addr: &CellAddr) -> Option<String> {
    let found = Resolver::new(doc(s)).resolve(&SheetRef::Shape(place_of(doc(s), id)), addr)?;
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_ascii_lowercase())
}

fn fill_of(s: &Session, id: u32) -> String {
    text_at(s, id, &CellAddr::direct("FillForegnd")).unwrap_or_default()
}

fn has_row(shape: &Shape, row: &str) -> bool {
    shape.sheet.section(&SectionKey::new("User", None)).and_then(|s| s.row(&RowKey::name(row))).is_some_and(|r| !r.del)
}

/// The `User` rows of a shape that keep what a data graphic wrote over.
fn kept_rows(shape: &Shape) -> Vec<String> {
    let user = shape.sheet.section(&SectionKey::new("User", None));
    user.into_iter()
        .flat_map(|s| s.rows.iter())
        .filter_map(|r| r.name.as_deref())
        .filter(|n| n.starts_with("DiaCraftDg"))
        .map(str::to_owned)
        .collect()
}

fn is_member(shape: &Shape) -> bool {
    has_row(shape, "visDGCalloutItem")
}

/// The members of a shape that draw its data graphic, in drawing order.
fn members(s: &Session, id: u32) -> Vec<Shape> {
    shape(s, id).children.iter().filter(|c| !c.del && is_member(c)).map(|c| (**c).clone()).collect()
}

/// What each member of a shape's graphic draws: its style, where and how big it is in the shape's own frame, and the value it shows.
fn picture(s: &Session, id: u32) -> Vec<(String, [i64; 4], String)> {
    let shown = CellAddr::in_row("Property", None, RowKey::name("msvCalloutField"), "Value");
    members(s, id)
        .iter()
        .map(|m| {
            let style = m.master.and_then(|m| doc(s).master(m)).and_then(|m| m.name_u.as_deref().map(str::to_owned)).unwrap_or_default();
            (style, ["PinX", "PinY", "Width", "Height"].map(|c| micro(num(doc(s), m.id, c))), text_at(s, m.id, &shown).unwrap_or_default())
        })
        .collect()
}

#[expect(clippy::cast_possible_truncation, reason = "a page coordinate in inches is far within i64 at a millionth of an inch")]
fn micro(v: f64) -> i64 {
    (v * 1.0e6).round() as i64
}

/// The shapes of page 1 the list says have a data graphic, each with its name.
fn listed(s: &mut Session) -> Vec<(u32, String)> {
    let said = run(s, "data_graphic.list", json!({"page": 1}));
    let shapes = said["shapes"].as_array().expect("`shapes` is a list");
    shapes.iter().map(|h| (u32::try_from(h["shape"].as_u64().unwrap()).unwrap(), h["definition"].as_str().unwrap_or("").to_owned())).collect()
}

/// The picture of the graphic `name` on a shape of `master` that never was another, with Cost 40.
fn fresh(s: &mut Session, master: &str, name: &str) -> Vec<(String, [i64; 4], String)> {
    let probe = drop_shape(s, master, 8.0, 9.0);
    cost(s, probe, "40");
    give(s, name, &[probe]);
    let drawn = picture(s, probe);
    for _ in 0..3 {
        run(s, "edit.undo", json!({}));
    }
    drawn
}

/// No formula of a shape or of what is inside it names the shape `gone`.
fn names_no_more(shape: &Shape, gone: u32) {
    let needle = format!("Sheet.{gone}!");
    let mut stack = vec![shape];
    while let Some(at) = stack.pop() {
        let own = at.sheet.cells.values();
        let rows = at.sheet.sections.iter().flat_map(|s| s.rows.iter()).flat_map(|r| r.cells.values());
        for cell in own.chain(rows) {
            if let FormulaSlot::Local(f) = &cell.formula {
                assert!(!f.source.contains(&needle), "shape {} names the shape that is gone: {}", at.id, f.source);
            }
        }
        stack.extend(at.children.iter().map(|c| &**c));
    }
}

// ---- the members ---------------------------------------------------------------------------------------------------------------

#[test]
fn a_shape_with_a_data_graphic_keeps_it_when_it_is_changed_to_another_shape() {
    let mut s = blank_session();
    let a = with_three(&mut s);
    let before = doc(&s).clone();
    let steps = snapshot(&s).undo_steps;
    let n = change(&mut s, a, "ellipse");
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one undo step");
    let drawn = picture(&s, n);
    assert_eq!(drawn.len(), 3, "the bar, the icon and the text are on the changed shape: {drawn:?}");
    assert!(drawn.iter().all(|(_, _, shown)| shown == "40"), "each shows Cost: {drawn:?}");
    assert_eq!(listed(&mut s), [(n, "Three".to_owned())], "the list names the changed shape and no other");
    let now = shape(&s, n);
    assert_eq!(now.kind, ShapeType::Group);
    assert_eq!(now.master.and_then(|m| doc(&s).master(m)).and_then(|m| m.name.as_deref()), Some("Ellipse"));
    names_no_more(&now, a);
    check_session(&s).unwrap();
    // The members follow the data as before.
    run(&mut s, "shapedata.set", json!({"id": n, "row": "Cost", "value": "7"}));
    assert!(picture(&s, n).iter().all(|(_, _, shown)| shown == "7"), "{:?}", picture(&s, n));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(drawn, fresh(&mut s, "ellipse", "Three"), "each stands where a graphic given to a fresh ellipse has it");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one undo gives back the shape, its graphic and every ID");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(picture(&s, n), drawn);
    check_session(&s).unwrap();
}

#[test]
fn a_member_moved_by_hand_stands_at_its_items_own_place_again_on_the_changed_shape() {
    let mut s = blank_session();
    let a = with_three(&mut s);
    let moved = members(&s, a)[1].id;
    run(&mut s, "sheet.set_cell", json!({"id": moved, "cell": "PinX", "formula": "3.25 in"}));
    run(&mut s, "sheet.set_cell", json!({"id": moved, "cell": "PinY", "formula": "2.5 in"}));
    let n = change(&mut s, a, "ellipse");
    let drawn = picture(&s, n);
    assert_eq!(drawn, fresh(&mut s, "ellipse", "Three"));
}

#[test]
fn the_members_take_ids_no_shape_of_the_page_ever_had() {
    let mut s = blank_session();
    let a = with_three(&mut s);
    let last = drop_shape(&mut s, "rectangle", 8.0, 2.0);
    run(&mut s, "shape.delete", json!({"ids": [last]}));
    let n = change(&mut s, a, "ellipse");
    let given: Vec<u32> = members(&s, n).iter().map(|m| m.id).collect();
    assert_eq!(given.len(), 3);
    assert!(given.iter().all(|id| *id > last), "{given:?} are above {last}, which the page had");
    // A later shape takes none of theirs, whatever becomes of them.
    run(&mut s, "data_graphic.remove", json!({"ids": [n]}));
    let later = drop_shape(&mut s, "rectangle", 8.0, 2.0);
    assert!(given.iter().all(|id| *id < later), "{later} is above {given:?}");
}

#[test]
fn a_group_master_gives_its_own_members_first_and_the_graphics_come_after_them() {
    let mut s = blank_session();
    let a = with_three(&mut s);
    let n = change(&mut s, a, "uml-class.class");
    let order: Vec<bool> = shape(&s, n).children.iter().filter(|c| !c.del).map(|c| is_member(c)).collect();
    let own = order.iter().filter(|member| !**member).count();
    assert!(own > 0, "the master's own members");
    assert_eq!(order.len(), own + 3, "and the three of the graphic");
    assert!(order.iter().take(own).all(|member| !member), "the graphic's are the last: {order:?}");
    assert_eq!(picture(&s, n).len(), 3);
    check_session(&s).unwrap();
    // Changed again, to a shape with no member of its own.
    let last = change(&mut s, n, "ellipse");
    assert_eq!(shape(&s, last).children.iter().filter(|c| !c.del).count(), 3);
    check_session(&s).unwrap();
}

#[test]
fn a_shape_inside_a_group_keeps_its_data_graphic() {
    let mut s = blank_session();
    let a = with_three(&mut s);
    let b = drop_shape(&mut s, "rectangle", 1.5, 2.0);
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    let before = doc(&s).clone();
    let n = change(&mut s, a, "ellipse");
    assert_eq!(place_of(doc(&s), n).path.len(), 2, "still inside the group {group}");
    let drawn = picture(&s, n);
    assert_eq!(drawn.len(), 3, "{drawn:?}");
    assert!(drawn.iter().all(|(_, _, shown)| shown == "40"), "{drawn:?}");
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
}

#[test]
fn an_item_of_a_list_keeps_its_data_graphic_and_its_place_in_the_list() {
    let mut s = blank_session();
    let class = drop_shape(&mut s, "uml-class.class", 4.0, 6.0);
    let items = |s: &mut Session| {
        let said = run(s, "list.info", json!({"id": class, "page": 1}));
        said["items"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect::<Vec<u32>>()
    };
    let was = items(&mut s);
    let separator = was[1];
    cost(&mut s, separator, "40");
    define(&mut s, "Bar", json!([{"type": "data_bar", "style": "Progress bar", "field": "{Cost}", "horizontal": "far_right", "vertical": "middle"}]));
    give(&mut s, "Bar", &[separator]);
    let n = change(&mut s, separator, "uml-class.member");
    assert_eq!(items(&mut s), [was[0], n, was[2]], "in the old item's place");
    let drawn = picture(&s, n);
    assert_eq!(drawn.len(), 1, "{drawn:?}");
    assert_eq!(drawn[0].2, "40");
    check_session(&s).unwrap();
}

#[test]
fn two_shapes_with_two_graphics_change_in_one_call_each_with_its_own() {
    let mut s = blank_session();
    let a = with_three(&mut s);
    let b = drop_shape(&mut s, "rectangle", 1.5, 2.0);
    let plain = drop_shape(&mut s, "rectangle", 8.0, 2.0);
    cost(&mut s, b, "12");
    define(&mut s, "One", json!([{"type": "text", "style": "Text callout", "field": "{Cost}"}]));
    give(&mut s, "One", &[b]);
    let steps = snapshot(&s).undo_steps;
    let said = run(&mut s, "shape.change", json!({"ids": [b, plain, a], "master": "ellipse"}));
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    let [b, plain, a] = [b, plain, a].map(|id| now_of(&said, id));
    assert_eq!((picture(&s, a).len(), picture(&s, b).len(), picture(&s, plain).len()), (3, 1, 0));
    assert_eq!(picture(&s, b)[0].2, "12");
    let mut named = listed(&mut s);
    named.sort_unstable();
    let mut want = vec![(a, "Three".to_owned()), (b, "One".to_owned())];
    want.sort_unstable();
    assert_eq!(named, want);
    check_session(&s).unwrap();
}

#[test]
fn a_connector_with_a_data_graphic_keeps_its_route_and_the_members_it_has() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let b = drop_shape(&mut s, "rectangle", 7.0, 6.0);
    let line = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    cost(&mut s, line, "40");
    define(&mut s, "One", json!([{"type": "text", "style": "Text callout", "field": "{Cost}"}]));
    give(&mut s, "One", &[line]);
    let was: Vec<u32> = members(&s, line).iter().map(|m| m.id).collect();
    assert_eq!(was.len(), 1);
    let route = crate::draw::shapes::edit::geometry(doc(&s), line);
    let said = run(&mut s, "shape.change", json!({"ids": [line], "master": "gane-sarson.data-flow"}));
    let n = now_of(&said, line);
    assert_eq!(crate::draw::shapes::edit::geometry(doc(&s), n), route, "the route is the connector's own");
    assert_eq!(members(&s, n).iter().map(|m| m.id).collect::<Vec<_>>(), was, "its frame is the same, so its member stays");
    assert_eq!(picture(&s, n)[0].2, "40");
    assert_eq!(doc(&s).page(1).unwrap().connects.iter().filter(|c| c.from_sheet == n).count(), 2, "both ends stay glued");
    names_no_more(&shape(&s, n), line);
    check_session(&s).unwrap();
}

// ---- the colours a graphic gives its shape ---------------------------------------------------------------------------------------

/// A graphic that colours a shape by Cost: red up to 50, green from there.
fn heat(s: &mut Session) {
    define(
        s,
        "Heat",
        json!([{"type": "color_by_value", "field": "{Cost}", "coloring_method": "range", "assignments": [
            {"from": 0, "to": 50, "fill": RED, "text_color": GREEN}, {"from": 50, "to": 100, "fill": GREEN}]}]),
    );
}

#[test]
fn a_changed_shape_has_the_colour_of_its_value_and_no_data_graphic_gives_it_the_new_masters_own() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 4.0, 5.0);
    let plain = drop_shape(&mut s, "ellipse", 8.0, 5.0);
    cost(&mut s, a, "40");
    heat(&mut s);
    give(&mut s, "Heat", &[a]);
    assert_eq!(fill_of(&s, a), RED);
    let n = change(&mut s, a, "ellipse");
    assert_eq!(fill_of(&s, n), RED, "the colour of its value");
    run(&mut s, "shapedata.set", json!({"id": n, "row": "Cost", "value": "80"}));
    assert_eq!(fill_of(&s, n), GREEN, "and it follows the value");
    run(&mut s, "data_graphic.remove", json!({"ids": [n]}));
    let (now, fresh) = (shape(&s, n), shape(&s, plain));
    assert_eq!(fill_of(&s, n), fill_of(&s, plain), "the new master's own fill");
    assert_eq!(now.sheet.cell("FillForegnd"), fresh.sheet.cell("FillForegnd"), "with no cell of the graphic's left");
    assert_eq!(now.sheet.cell("FillBkgnd"), fresh.sheet.cell("FillBkgnd"));
    assert_eq!(kept_rows(&now), Vec::<String>::new());
    check_session(&s).unwrap();
}

#[test]
fn a_fill_of_the_shapes_own_under_the_colour_of_its_value_goes_with_the_shape() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 4.0, 5.0);
    cost(&mut s, a, "40");
    run(&mut s, "shape.format", json!({"ids": [a], "fill": OWN}));
    heat(&mut s);
    give(&mut s, "Heat", &[a]);
    let n = change(&mut s, a, "ellipse");
    assert_eq!(fill_of(&s, n), RED);
    run(&mut s, "data_graphic.remove", json!({"ids": [n]}));
    assert_eq!(fill_of(&s, n), OWN, "the fill a person gave it");
}

/// A stencil file whose one master is blue and says that a swap to it takes its formatting.
fn locking_stencil(dir: &Dir) -> String {
    let inner = format!(
        r##"<Cell N="LinePattern" V="1"/><Cell N="LineColor" V="0"/><Cell N="LineWeight" V="0.01"/><Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="#0000AA"/><Cell N="ReplaceLockFormat" V="1"/>{}"##,
        box_cells(1.5, 1.0)
    );
    let master = MasterSpec::new(8, "Locked").attrs(&ids(108, 208)).shapes(&shape_with(5, r#" Type="Shape""#, &inner));
    dir.write("locking.vssx", &VsdxBuilder::new().document_type(CT_STENCIL).master(master).build())
}

#[test]
fn a_master_that_locks_format_gives_its_own_fill_under_the_colour_of_the_value() {
    let dir = Dir::new();
    let mut s = blank_session();
    let stencil = open(&mut s, &locking_stencil(&dir))["id"].clone();
    let a = drop_shape(&mut s, "rectangle", 4.0, 5.0);
    cost(&mut s, a, "40");
    run(&mut s, "shape.format", json!({"ids": [a], "fill": OWN}));
    let colour =
        json!({"type": "color_by_value", "field": "{Cost}", "coloring_method": "range", "assignments": [{"from": 0, "to": 50, "fill": RED}]});
    let mut items = three_items();
    items.as_array_mut().unwrap().push(colour);
    define(&mut s, "Both", items);
    give(&mut s, "Both", &[a]);
    let said = run(&mut s, "shape.change", json!({"ids": [a], "master": "Locked", "stencil": stencil}));
    let n = now_of(&said, a);
    assert_eq!(fill_of(&s, n), RED, "the colour of its value");
    assert_eq!(picture(&s, n).len(), 3);
    run(&mut s, "data_graphic.remove", json!({"ids": [n]}));
    assert_eq!(fill_of(&s, n), "#0000aa", "the new master's fill, not the shape's own (ReplaceLockFormat)");
    check_session(&s).unwrap();
}

/// A shape that its graphic only colours: the lock takes the shape's own fill, and the colour of the value is none of the shape's own.
#[test]
fn a_master_that_locks_format_leaves_the_colour_of_the_value_to_a_shape_with_no_items() {
    let dir = Dir::new();
    let mut s = blank_session();
    let stencil = open(&mut s, &locking_stencil(&dir))["id"].clone();
    let a = drop_shape(&mut s, "rectangle", 4.0, 5.0);
    cost(&mut s, a, "40");
    run(&mut s, "shape.format", json!({"ids": [a], "fill": OWN}));
    heat(&mut s);
    give(&mut s, "Heat", &[a]);
    let said = run(&mut s, "shape.change", json!({"ids": [a], "master": "Locked", "stencil": stencil}));
    let n = now_of(&said, a);
    assert_eq!(fill_of(&s, n), RED, "the colour of its value");
    run(&mut s, "data_graphic.remove", json!({"ids": [n]}));
    assert_eq!(fill_of(&s, n), "#0000aa", "the new master's fill");
    check_session(&s).unwrap();
}

// ---- a graphic with nothing on the shape, and one the drawing has not -------------------------------------------------------------

#[test]
fn a_graphic_that_draws_nothing_on_the_shape_stays_its_graphic() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 4.0, 5.0);
    define(&mut s, "Three", three_items());
    give(&mut s, "Three", &[a]);
    assert!(members(&s, a).is_empty());
    let n = change(&mut s, a, "ellipse");
    assert_eq!(listed(&mut s), [(n, "Three".to_owned())]);
    let now = shape(&s, n);
    assert_eq!((now.kind.clone(), now.children.len()), (ShapeType::Shape, 0));
    check_session(&s).unwrap();
}

/// The graphic a shape names went with its master. The shape is not changed, since its items could not be drawn again, and the answer says why.
#[test]
fn a_shape_whose_data_graphic_the_drawing_has_not_stays_as_it_is_and_says_why() {
    let mut s = blank_session();
    let a = with_three(&mut s);
    let other = drop_shape(&mut s, "rectangle", 8.0, 2.0);
    run(&mut s, "sheet.set_cell", json!({"id": a, "cell": "User.visDGDisplayFormat", "formula": "USE({00000000-0000-0000-0000-000000000000})"}));
    let was = shape(&s, a);
    let said = run(&mut s, "shape.change", json!({"ids": [a, other], "master": "ellipse"}));
    assert_eq!(said["changed"].as_array().map(Vec::len), Some(1), "the other shape is changed: {said}");
    let why = said["skipped"][0]["why"].as_str().unwrap_or_default().to_owned();
    assert_eq!(said["skipped"][0]["id"], json!(a), "{said}");
    assert!(why.contains("data graphic") && why.contains("No Data Graphic"), "{why}");
    assert_eq!(shape(&s, a), was);
    // With its items taken off it is changed as any shape is.
    run(&mut s, "data_graphic.remove", json!({"ids": [a]}));
    let n = change(&mut s, a, "ellipse");
    assert!(shape(&s, n).children.is_empty());
    check_session(&s).unwrap();
}

/// A group of a person's own shapes is still left as it is, a data graphic on it or not.
#[test]
fn a_group_of_a_persons_own_shapes_with_a_data_graphic_is_not_changed() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let b = drop_shape(&mut s, "rectangle", 5.0, 2.0);
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    cost(&mut s, group, "40");
    define(&mut s, "Three", three_items());
    give(&mut s, "Three", &[group]);
    let before = snapshot(&s);
    let why = s.execute("shape.change", &json!({"ids": [group], "master": "ellipse"})).expect_err("nothing to change").to_string();
    assert!(why.contains("a group of shapes of your own"), "{why}");
    assert_eq!(snapshot(&s), before);
}

// ---- the layer -------------------------------------------------------------------------------------------------------------------

/// A lock of the layer of data graphics does not stop a graphic from being drawn again.
#[test]
fn a_locked_data_graphic_layer_does_not_stop_the_change() {
    let mut s = blank_session();
    let a = with_three(&mut s);
    run(&mut s, "layer.set", json!({"layer": "Data Graphic", "lock": true}));
    let n = change(&mut s, a, "ellipse");
    assert_eq!(picture(&s, n).len(), 3);
    check_session(&s).unwrap();
}

/// A member that a person put on a layer of theirs and locked is not taken away, nor is one that is locked against deletion.
#[test]
fn a_member_a_person_locked_refuses_the_change_in_words() {
    let mut s = blank_session();
    let a = with_three(&mut s);
    let member = members(&s, a)[0].id;
    let refused = |s: &mut Session| {
        let before = snapshot(s);
        let why = s.execute("shape.change", &json!({"ids": [a], "master": "ellipse"})).expect_err("the change is refused").to_string();
        assert_eq!(snapshot(s), before, "a refusal changes nothing");
        why
    };
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [member], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let why = refused(&mut s);
    assert!(why.contains("Frozen") && why.contains("locked"), "{why}");
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": false}));
    run(&mut s, "sheet.set_cell", json!({"id": member, "cell": "LockDelete", "formula": "1"}));
    let why = refused(&mut s);
    assert!(why.contains("LockDelete") || why.contains("deletion"), "{why}");
}

// ---- the Org Chart family switch -------------------------------------------------------------------------------------------------

#[test]
fn a_position_of_an_org_chart_keeps_its_data_graphic_when_the_family_changes() {
    let mut s = blank_session();
    let a = id_of(&run(&mut s, "shape.drop", json!({"master": "orgchart.position", "stencil": "orgchart", "page": 1, "x": 4, "y": 6})));
    let mut fields = run(&mut s, "shapedata.list", json!({"id": a, "hidden": true}))["fields"].as_array().unwrap().clone();
    let mut held: Vec<Json> = fields.drain(..).map(|f| json!({"row": f["row"]})).collect();
    held.push(json!({"label": "Cost", "name": "Cost", "type": "number", "value": "40"}));
    run(&mut s, "shapedata.define", json!({"id": a, "fields": held}));
    define(&mut s, "Three", three_items());
    give(&mut s, "Three", &[a]);
    assert_eq!(members(&s, a).len(), 3);
    run(&mut s, "orgchart.change_family", json!({"family": "round", "layout": false}));
    let drawn = picture(&s, a);
    assert_eq!(drawn.len(), 3, "{drawn:?}");
    assert!(drawn.iter().all(|(_, _, shown)| shown == "40"), "{drawn:?}");
    let given: Vec<u32> = members(&s, a).iter().map(|m| m.id).collect();
    let later = drop_shape(&mut s, "rectangle", 8.0, 2.0);
    assert!(given.iter().all(|id| *id < later), "no ID is given twice: {given:?}, {later}");
    check_session(&s).unwrap();
}

// ---- files -----------------------------------------------------------------------------------------------------------------------

#[test]
fn a_changed_shape_comes_back_from_each_format_with_its_data_graphic() {
    let dir = Dir::new();
    for name in ["changed.vsdx", "changed.odg", "changed.diacraft"] {
        let mut s = blank_session();
        let a = with_three(&mut s);
        let n = change(&mut s, a, "ellipse");
        let was = picture(&s, n);
        assert_eq!(was.len(), 3, "{name}");
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": dir.path(name)}));
        assert_eq!(listed(&mut again), [(n, "Three".to_owned())], "{name}");
        let now = picture(&again, n);
        assert_eq!(now.len(), 3, "{name}: {now:?}");
        for (a, b) in now.iter().zip(&was) {
            assert_eq!((&a.0, &a.2), (&b.0, &b.2), "{name}");
            for (x, y) in a.1.iter().zip(b.1) {
                assert!((x - y).abs() < 1_000, "{name} {}: {:?} and {:?}", a.0, a.1, b.1);
            }
        }
        run(&mut again, "shapedata.set", json!({"id": n, "row": "Cost", "value": "7"}));
        assert!(picture(&again, n).iter().all(|(_, _, shown)| shown == "7"), "{name} follows after the reopen");
        check_session(&again).unwrap();
    }
}
