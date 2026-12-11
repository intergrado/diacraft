//! The tree of More Shapes in the window: categories, folders inside folders and stencils, driven as a person drives them (the pointer and the keys) on the engine's own
//! stencils and, for folders that no shipped stencil stands in yet, on descriptors a test gives the window (`with_stencil_list`) and on the synthetic catalogue of the engine's test support.
//! Nothing here ships a stencil: the descriptors and the synthetic families exist in tests alone.

use diacraft_engine::stencil::synthetic;
use diacraft_engine::stencil::work;
use diacraft_ui_egui::DiacraftApp;
use egui::{Key, Modifiers, Rect, pos2, vec2};
use serde_json::{Value, json};

use crate::editing::{drag_tile_to, edit_window, edit_window_with, key, shape_ids};
use crate::support::{Rest, TempDir, Window, click, elements_named, move_to, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

fn at(w: &Window, name: &str) -> egui::Pos2 {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn: {:?}", menu_names(w))).rect.center()
}

fn hit(w: &mut Window, name: &str) {
    let pos = at(w, name);
    click(w, pos);
    w.rest();
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn: {:?}", menu_names(w))).rect
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

/// The names of the elements the window drew whose name starts with `prefix`, with the prefix off, left to right and top to bottom.
fn names(w: &Window, prefix: &str) -> Vec<String> {
    let mut found = elements_named(w, prefix);
    found.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y).then(a.1.min.x.total_cmp(&b.1.min.x)));
    found.into_iter().map(|(name, ..)| name.strip_prefix(prefix).unwrap_or(&name).to_owned()).collect()
}

/// Every element of the menus the last frame drew: for the words of a failure.
fn menu_names(w: &Window) -> Vec<String> {
    w.state()
        .elements()
        .iter()
        .filter(|e| ["shapes.more", "shapes.category", "shapes.submenuOf"].iter().any(|p| e.name.starts_with(p)))
        .map(|e| e.name.clone())
        .collect()
}

/// More Shapes, then each folder of `path` in turn.
fn open_folder(w: &mut Window, path: &[&str]) {
    if !drawn(w, "shapes.moreMenu.myShapes") {
        hit(w, "shapes.more");
    }
    for folder in path {
        hit(w, &format!("shapes.category.{folder}"));
    }
}

/// Escape closes one menu at a time: enough of them closes all.
fn close_menus(w: &mut Window) {
    for _ in 0..6 {
        key(w, Key::Escape, Modifiers::NONE);
    }
}

/// The ids the engine has open, in the order of the list.
fn engine_open(w: &mut Window) -> Vec<String> {
    let list = w.state_mut().execute("stencil.list", &json!({})).expect("stencil.list");
    list["stencils"].as_array().expect("stencils").iter().filter_map(|s| s["id"].as_str().map(str::to_owned)).collect()
}

fn shown_stencil(w: &Window) -> Value {
    w.state().window_state()["stencil"].clone()
}

fn titles(w: &mut Window) -> Vec<String> {
    crate::stencil_files::rows(w)
}

/// A folder of a descriptor.
fn folder(id: &str, name: &str) -> Value {
    json!({"id": id, "name": name})
}

/// An open stencil of a test's own with one master, standing under `path`.
fn opened(id: &str, name: &str, path: &[Value]) -> Value {
    json!({"id": id, "name": name, "builtin": true, "category": path[0]["name"], "category_path": path,
        "masters": [{"id": format!("{id}.one"), "name": "One", "width": 1.0, "height": 1.0}]})
}

/// A closed stencil of a test's own, standing under `path`.
fn closed(id: &str, name: &str, path: &[Value]) -> Value {
    json!({"id": id, "name": name, "builtin": true, "category": path[0]["name"], "category_path": path, "masters_total": 3})
}

/// Descriptors of stencils that stand in folders the shipped catalogue has none in: two documented paths (Business > Charts and Graphs and Maps
/// and Floor Plans > Building Plan), the drawing aids' category, and places that hold nothing to see.
fn nested() -> Value {
    let business = folder("business", "Business");
    let charts = folder("charts-graphs", "Charts and Graphs");
    let maps = folder("maps", "Maps and Floor Plans");
    let building = folder("building-plan", "Building Plan");
    let mut aids = folder("drawing-aids", "Drawing Aids");
    aids["last"] = json!(true);
    json!({
        "stencils": [
            opened("basic", "Basic Shapes", &[folder("general", "General")]),
            opened("t-walls", "Test Walls", &[maps.clone(), building.clone()]),
            // Open and with no master to see: it makes no folder.
            json!({"id": "t-blank", "name": "Test Blank", "builtin": true, "category": "Blank Place",
                "category_path": [folder("blank", "Blank Place")], "masters": []})
        ],
        "available": [
            closed("t-charting", "Test Charting", &[business.clone(), charts]),
            closed("t-org", "Test Org", std::slice::from_ref(&business)),
            closed("t-aid", "Test Aid", &[aids]),
            json!({"id": "t-empty", "name": "Test Empty", "category": "Empty Place", "category_path": [folder("empty", "Empty Place")], "masters_total": 0}),
            json!({"id": "t-void", "name": "Test Void", "category": "Business",
                "category_path": [business, folder("void", "Void Folder")], "masters_total": 0})
        ]
    })
}

fn window_with(list: Value) -> Window {
    edit_window_with(SIZE, move |app: DiacraftApp| app.with_stencil_list(&list))
}

#[test]
fn general_has_basic_shapes_and_flowchart_opens_bpmn_exactly_once() {
    let mut w = edit_window(SIZE);
    open_folder(&mut w, &["General"]);
    assert!(drawn(&w, "shapes.more.Basic Shapes") && drawn(&w, "shapes.open.Basic Shapes"), "an open stencil is checked");
    close_menus(&mut w);
    // BPMN Shapes is shipped and closed: it is offered without a check mark.
    open_folder(&mut w, &["Flowchart"]);
    assert!(drawn(&w, "shapes.more.BPMN Shapes") && !drawn(&w, "shapes.open.BPMN Shapes"));
    let before = engine_open(&mut w);
    assert!(!before.iter().any(|id| id == "bpmn"));
    hit(&mut w, "shapes.more.BPMN Shapes");
    assert_eq!(shown_stencil(&w), "bpmn");
    // Chosen again, checked, it closes; chosen once more it opens again, once.
    assert!(drawn(&w, "shapes.open.BPMN Shapes"), "now it is checked");
    hit(&mut w, "shapes.more.BPMN Shapes");
    assert!(!engine_open(&mut w).iter().any(|id| id == "bpmn"), "the checked entry closes it");
    assert!(!titles(&mut w).iter().any(|n| n == "BPMN Shapes"));
    assert!(!drawn(&w, "shapes.open.BPMN Shapes"));
    hit(&mut w, "shapes.more.BPMN Shapes");
    assert_eq!(shown_stencil(&w), "bpmn");
    let after = engine_open(&mut w);
    assert_eq!(after.iter().filter(|id| *id == "bpmn").count(), 1, "{after:?}");
    assert_eq!(after.len(), before.len() + 1);
    assert_eq!(titles(&mut w).iter().filter(|n| *n == "BPMN Shapes").count(), 1);
    assert!(w.state().element("shapes.tile.Task").is_some(), "its masters are on view");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn more_shapes_keeps_the_folder_open_and_marks_categories_until_the_last_stencil_closes() {
    let mut w = edit_window(SIZE);
    let category_check = "shapes.categoryOpen.Infographics";
    open_folder(&mut w, &["Infographics"]);
    assert!(!drawn(&w, category_check), "no stencil in the category is open");

    hit(&mut w, "shapes.more.Pictogram");
    assert!(drawn(&w, "shapes.open.Pictogram"), "the menu stays open and shows the new check");
    assert!(drawn(&w, category_check), "the category shows a check");
    hit(&mut w, "shapes.more.Statistical Infographic");
    assert!(drawn(&w, "shapes.open.Statistical Infographic"), "a second stencil opens without reopening the menu");

    hit(&mut w, "shapes.more.Pictogram");
    assert!(!drawn(&w, "shapes.open.Pictogram"));
    assert!(drawn(&w, category_check), "another stencil in the category is still open");
    hit(&mut w, "shapes.more.Statistical Infographic");
    assert!(!drawn(&w, category_check), "the last open stencil was closed");
    assert!(drawn(&w, "shapes.more.Statistical Infographic"), "closing a stencil also keeps the menu open");

    let canvas = rect_of(&w, "canvas");
    click(&mut w, canvas.right_center() - vec2(20.0, 0.0));
    w.rest();
    assert!(!drawn(&w, "shapes.category.Infographics"), "clicking the drawing closes the menu");
}

#[test]
fn nested_folders_open_one_after_another_and_a_row_acts_by_its_id() {
    let mut w = window_with(nested());
    open_folder(&mut w, &["Business"]);
    // Folders come first, then the stencils of the folder; the folder under Business is a row that opens.
    let rows: Vec<String> = names(&w, "shapes.category.").into_iter().filter(|n| n == "Charts and Graphs").collect();
    assert_eq!(rows.len(), 1, "{:?}", menu_names(&w));
    assert!(drawn(&w, "shapes.more.Test Org"));
    assert!(!drawn(&w, "shapes.more.Test Charting"), "its folder is not open yet");
    assert!(rect_of(&w, "shapes.category.Charts and Graphs").center().y < rect_of(&w, "shapes.more.Test Org").center().y, "folders first");
    hit(&mut w, "shapes.category.Charts and Graphs");
    assert!(drawn(&w, "shapes.more.Test Charting") && !drawn(&w, "shapes.open.Test Charting"));
    // The choice sends the id to the engine, which has no such stencil and says so, naming it.
    hit(&mut w, "shapes.more.Test Charting");
    assert!(w.state().notice().is_some_and(|n| n.contains("t-charting")), "{:?}", w.state().notice());
    close_menus(&mut w);
    open_folder(&mut w, &["Maps and Floor Plans", "Building Plan"]);
    assert!(drawn(&w, "shapes.more.Test Walls") && drawn(&w, "shapes.open.Test Walls"));
    assert!(drawn(&w, "shapes.categoryOpen.Maps and Floor Plans") && drawn(&w, "shapes.categoryOpen.Building Plan"));
    // Checked, the choice closes it: the id goes to the engine, which has no such stencil open and says so, naming it.
    hit(&mut w, "shapes.more.Test Walls");
    assert!(w.state().notice().is_some_and(|n| n.contains("t-walls")), "{:?}", w.state().notice());
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_folder_with_nothing_to_see_is_not_listed_and_the_drawing_aids_stand_last() {
    let mut w = window_with(nested());
    hit(&mut w, "shapes.more");
    assert_eq!(names(&w, "shapes.category."), ["Business", "General", "Maps and Floor Plans", "Drawing Aids"]);
    hit(&mut w, "shapes.category.Business");
    assert!(!drawn(&w, "shapes.category.Void Folder"), "a folder whose one stencil holds nothing is not there");
    assert!(!drawn(&w, "shapes.more.Test Void"));
    close_menus(&mut w);
    // No gathering of the window's own is in the menu.
    hit(&mut w, "shapes.more");
    assert!(!drawn(&w, "shapes.more.Quick Shapes"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Two stencils that share a name, in folders whose names then change so that their order turns round: the open folder, the stencil on view and the check marks stay with the ids.
#[test]
fn a_change_of_names_keeps_the_open_folder_and_the_stencil_on_view() {
    let list = |alpha: &str, beta: &str, shared: &str| {
        json!({"stencils": [
            opened("t-one", shared, &[folder("alpha", alpha)]),
            opened("t-two", shared, &[folder("beta", beta)])
        ], "available": []})
    };
    let mut w = window_with(list("Alpha", "Beta", "Parts"));
    open_folder(&mut w, &["Beta"]);
    hit(&mut w, "shapes.more.Parts");
    // A checked row closes its stencil: the engine, which has no such stencil open, names the id it was sent.
    assert!(w.state().notice().is_some_and(|n| n.contains("t-two")), "the row acts by its id, whatever its name: {:?}", w.state().notice());
    run_command(&mut w, "window.stencil", json!({"stencil": "t-two"}));
    // The folder of t-two stays open when its new name moves it to the top. The pointer is taken off the menu first: a row that comes under a resting pointer opens, as any menu's does.
    open_folder(&mut w, &["Beta"]);
    move_to(&mut w, pos2(1100.0, 700.0));
    w.rest();
    assert!(drawn(&w, "shapes.submenuOf.Beta"), "{:?}", menu_names(&w));
    w.state_mut().set_stencil_list(&list("Zulu", "Mike", "Pieces"));
    w.step();
    w.step();
    assert_eq!(shown_stencil(&w), "t-two", "the stencil on view is the same one");
    assert_eq!(names(&w, "shapes.category."), ["Mike", "Zulu"]);
    assert!(drawn(&w, "shapes.submenuOf.Mike") && !drawn(&w, "shapes.submenuOf.Zulu"), "the open folder is the same one: {:?}", menu_names(&w));
    // And a click on the row of that folder acts on its stencil, t-two, whatever the view was meanwhile.
    run_command(&mut w, "window.stencil", json!({"stencil": "t-one"}));
    w.step();
    hit(&mut w, "shapes.more.Pieces");
    assert!(w.state().notice().is_some_and(|n| n.contains("t-two")), "{:?}", w.state().notice());
    assert_eq!(shown_stencil(&w), "t-one", "the view stays where it was");
    assert_eq!(titles(&mut w), ["Pieces", "Pieces"]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Every open menu is inside the window and its rows can be seen and pressed, at two small sizes.
#[test]
fn nested_menus_stay_inside_a_small_window_and_every_row_works() {
    for size in [[700.0_f32, 600.0], [480.0, 340.0]] {
        let mut w = edit_window_with(size, |app| app.with_stencil_list(&nested()));
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(size[0], size[1]));
        open_folder(&mut w, &["Business", "Charts and Graphs"]);
        for name in ["shapes.category.Charts and Graphs", "shapes.more.Test Charting"] {
            let row = rect_of(&w, name);
            assert!(screen.contains_rect(row), "{size:?} {name}: {row:?} is inside {screen:?}");
            assert!(row.width() >= 100.0 && row.height() >= 20.0, "{size:?} {name} has room: {row:?}");
        }
        for (name, rect, _) in elements_named(&w, "shapes.submenuOf.") {
            assert!(screen.contains_rect(rect), "{size:?} {name}: {rect:?}");
        }
        hit(&mut w, "shapes.more.Test Charting");
        assert!(w.state().notice().is_some_and(|n| n.contains("t-charting")), "{size:?}: {:?}", w.state().notice());
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The name of the menu row that has the keyboard, if one does.
fn focused_row(w: &Window) -> Option<String> {
    let id = w.ctx.memory(|m| m.focused())?;
    let rect = w.ctx.read_response(id)?.rect;
    w.state()
        .elements()
        .iter()
        .find(|e| (e.name.starts_with("shapes.category.") || e.name.starts_with("shapes.more.")) && e.rect == rect)
        .map(|e| e.name.clone())
}

/// A stroke of the accent colour round `rect` is drawn: the ring of the row that has the keyboard.
fn has_ring(w: &Window, rect: Rect) -> bool {
    let accent = diacraft_ui_egui::theme::Tokens::get(&w.ctx).accent;
    w.output().shapes.iter().any(|clipped| {
        matches!(&clipped.shape, egui::Shape::Rect(r) if r.stroke.color == accent && (r.rect.min - rect.min).length() < 1.0 && (r.rect.max - rect.max).length() < 1.0)
    })
}

/// A key, and the frames egui takes to move the focus and open a menu.
fn press(w: &mut Window, k: Key) {
    key(w, k, Modifiers::NONE);
    w.step();
    w.step();
    w.rest();
}

#[test]
fn the_keyboard_reaches_every_level_with_a_visible_focus() {
    let mut w = window_with(nested());
    press(&mut w, Key::F6);
    press(&mut w, Key::Tab);
    press(&mut w, Key::Tab);
    assert_eq!(w.state().window_state()["shapesFocus"], "more");
    press(&mut w, Key::Enter);
    assert!(drawn(&w, "shapes.category.Business"), "Enter opens More Shapes");
    press(&mut w, Key::ArrowDown);
    assert_eq!(focused_row(&w).as_deref(), Some("shapes.category.Business"), "My Shapes is quiet and passed over");
    assert!(has_ring(&w, rect_of(&w, "shapes.category.Business")), "the focus is drawn");
    press(&mut w, Key::ArrowRight);
    assert_eq!(focused_row(&w).as_deref(), Some("shapes.category.Charts and Graphs"), "Right goes into the submenu");
    assert!(has_ring(&w, rect_of(&w, "shapes.category.Charts and Graphs")));
    press(&mut w, Key::ArrowRight);
    assert_eq!(focused_row(&w).as_deref(), Some("shapes.more.Test Charting"), "and into the folder inside");
    assert!(has_ring(&w, rect_of(&w, "shapes.more.Test Charting")));
    press(&mut w, Key::ArrowLeft);
    assert_eq!(focused_row(&w).as_deref(), Some("shapes.category.Charts and Graphs"), "Left goes back one menu");
    assert!(!drawn(&w, "shapes.more.Test Charting"));
    press(&mut w, Key::ArrowDown);
    assert_eq!(focused_row(&w).as_deref(), Some("shapes.more.Test Org"));
    press(&mut w, Key::ArrowUp);
    press(&mut w, Key::ArrowRight);
    press(&mut w, Key::Enter);
    assert!(w.state().notice().is_some_and(|n| n.contains("t-charting")), "Enter chooses: {:?}", w.state().notice());
    assert!(!drawn(&w, "shapes.category.Business"), "and the menus are closed");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_stencil_file_the_title_order_and_quick_shapes_are_as_before() {
    let dir = TempDir::new("tree-file");
    let path = crate::stencil_files::write_stencil(&dir, "Parts.vssx");
    let mut w = edit_window(SIZE);
    run_command(&mut w, "shapes.openStencil", json!({"path": path.to_str().unwrap()}));
    let before = titles(&mut w);
    assert_eq!(before.last().map(String::as_str), Some("Parts"), "{before:?}");
    open_folder(&mut w, &["Flowchart"]);
    assert!(!drawn(&w, "shapes.more.Parts"), "More Shapes lists no file");
    hit(&mut w, "shapes.more.BPMN Shapes");
    let after = titles(&mut w);
    assert_eq!(after.iter().filter(|n| *n != "BPMN Shapes").cloned().collect::<Vec<_>>(), before, "the titles there were keep their order");
    assert_eq!(engine_open(&mut w).iter().filter(|id| *id == "bpmn").count(), 1);
    // Quick Shapes, of the file and of a built-in stencil, are as they were.
    run_command(&mut w, "stencil.add_quick", json!({"stencil": "bpmn", "master": "bpmn.task"}));
    run_command(&mut w, "stencil.add_quick", json!({"stencil": "file-1", "master": "1"}));
    run_command(&mut w, "window.stencil", json!({"stencil": "quick"}));
    assert!(w.state().element("shapes.tile.Task").is_some() && w.state().element("shapes.tile.Box").is_some());
    run_command(&mut w, "window.stencil", json!({"stencil": "file-1"}));
    assert!(w.state().element("shapes.tile.Box").is_some());
    // The file closes and opens again from its path; the built-in stencils stay.
    run_command(&mut w, "stencil.close", json!({"id": "file-1"}));
    run_command(&mut w, "shapes.openStencil", json!({"path": path.to_str().unwrap()}));
    assert_eq!(shown_stencil(&w), "file-2");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_minimised_strip_reaches_the_folders() {
    let mut w = window_with(nested());
    hit(&mut w, "shapes.collapse");
    hit(&mut w, "shapes.stripMore");
    assert!(drawn(&w, "shapes.category.Maps and Floor Plans"), "{:?}", menu_names(&w));
    hit(&mut w, "shapes.category.Maps and Floor Plans");
    hit(&mut w, "shapes.category.Building Plan");
    hit(&mut w, "shapes.more.Test Walls");
    // Checked, the row closes it: the engine names the id it was sent, from the minimised strip too.
    assert!(w.state().notice().is_some_and(|n| n.contains("t-walls")), "{:?}", w.state().notice());
    assert!(drawn(&w, "shapes.strip"), "the pane stays minimised");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A catalogue of several hundred stencils is offered whole, a path that is too deep stops at the depth limit with the stencil still reachable, and a folder that has no name ends its path.
#[test]
fn many_stencils_and_hostile_paths_are_bounded_and_still_reachable() {
    let many: Vec<Value> = (0..300).map(|i| closed(&format!("t-{i}"), &format!("Many {i:03}"), &[folder("many", "Many")])).collect();
    let deep: Vec<Value> = (0..50).map(|i| folder(&format!("d{i}"), &format!("Depth {i}"))).collect();
    let mut available = many;
    available.push(closed("t-deep", "Deep Stencil", &deep));
    available.push(closed("t-blankname", "Half Named", &[folder("named", "Named"), folder("", "")]));
    let mut w = window_with(json!({"stencils": [], "available": available}));
    hit(&mut w, "shapes.more");
    assert_eq!(names(&w, "shapes.category."), ["Depth 0", "Many", "Named"]);
    hit(&mut w, "shapes.category.Many");
    assert_eq!(names(&w, "shapes.more.").iter().filter(|n| n.starts_with("Many ")).count(), 300, "every one of the many is in the menu");
    close_menus(&mut w);
    open_folder(&mut w, &["Depth 0", "Depth 1", "Depth 2", "Depth 3"]);
    assert!(drawn(&w, "shapes.more.Deep Stencil"), "the path stops at four folders: {:?}", menu_names(&w));
    assert!(!drawn(&w, "shapes.category.Depth 4"));
    close_menus(&mut w);
    open_folder(&mut w, &["Named"]);
    assert!(drawn(&w, "shapes.more.Half Named"), "a folder with no name is no folder: {:?}", menu_names(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Opening More Shapes and its folders over thousands of masters reads the stencils the window already has: no master is looked up, listed or made, and no descriptor is read. A closed
/// family chosen three folders deep is opened once, and its list is read as before.
#[test]
fn opening_the_menus_over_thousands_of_masters_looks_none_up() {
    let _installed = synthetic::install();
    let mut w = edit_window(SIZE);
    work::reset();
    open_folder(&mut w, &["Business", "Charts and Graphs"]);
    let opened_menus = work::counts();
    println!("COUNTS menu open Business > Charts and Graphs: {opened_menus:?}");
    assert_eq!(opened_menus, work::Counts::default(), "a menu reads no descriptor: {opened_menus:?}");
    assert!(drawn(&w, "shapes.more.Synthetic Family 07"), "{:?}", menu_names(&w));
    hit(&mut w, "shapes.category.Test Folder");
    assert!(drawn(&w, "shapes.more.Synthetic Family 12"));
    let deep = work::counts();
    println!("COUNTS menu open depth three: {deep:?}");
    assert_eq!(deep, work::Counts::default(), "{deep:?}");
    close_menus(&mut w);
    open_folder(&mut w, &["Maps and Floor Plans", "Building Plan"]);
    assert!(drawn(&w, "shapes.more.Synthetic Family 17"));
    assert_eq!(work::counts(), work::Counts::default());
    // The Building Plan holds the shipped stencils before the family: the wheel brings its row into view.
    for _ in 0..80 {
        let row = w.state().element("shapes.more.Synthetic Family 17").unwrap().rect;
        // The list shows what its scroll area holds in view, which may end above the window's edge.
        let list = w.state().element("shapes.submenuOf.Building Plan").map_or_else(|| w.ctx.content_rect(), |e| e.rect);
        if list.contains_rect(row) {
            break;
        }
        // The wheel over the list itself: its first rows scroll out of view as it turns (the Building Plan holds more stencils and B12).
        move_to(&mut w, list.center());
        w.input_mut().events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -400.0),
            phase: egui::TouchPhase::Move,
            modifiers: Modifiers::NONE,
            source: egui::MouseWheelSource::Unknown,
        });
        w.step();
    }
    assert_eq!(work::counts(), work::Counts::default());
    // Choosing it opens that one family, and the window lists the open stencils once more.
    work::reset();
    // (Not `hit`: the wheel left the pointer over a row whose tooltip is on its way, which asks for frames until it shows.)
    let row = at(&w, "shapes.more.Synthetic Family 17");
    click(&mut w, row);
    for _ in 0..20 {
        w.step();
    }
    let chosen = work::counts();
    println!("COUNTS choose a closed family: {chosen:?}");
    assert_eq!(shown_stencil(&w), "syn-17");
    assert_eq!(engine_open(&mut w).iter().filter(|id| *id == "syn-17").count(), 1);
    assert!(chosen.geometry <= 60 && chosen.masters <= 60, "only the tiles in view are made: {chosen:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A stencil in a second folder (`also_paths`): it is a row of each of its folders, the same stencil by either, opened once.
#[test]
fn a_stencil_with_a_second_path_is_a_row_of_both_folders_and_opens_once() {
    let business = folder("business", "Business");
    let process = folder("business-process", "Business Process");
    let flowchart = folder("flowchart", "Flowchart");
    let list = json!({"stencils": [], "available": [
        {"id": "t-arrows", "name": "Test Arrows", "category": "Flowchart", "category_path": [flowchart.clone()],
            "also_paths": [[business.clone(), process.clone()], [flowchart.clone()]], "masters_total": 3}
    ]});
    let mut w = window_with(list);
    open_folder(&mut w, &["Flowchart"]);
    let rows: Vec<String> = names(&w, "shapes.more.").into_iter().filter(|n| n != "open").collect();
    assert_eq!(rows, ["Test Arrows"], "once in a folder, though its paths name that folder twice");
    close_menus(&mut w);
    open_folder(&mut w, &["Business", "Business Process"]);
    assert!(drawn(&w, "shapes.more.Test Arrows"), "{:?}", menu_names(&w));
    hit(&mut w, "shapes.more.Test Arrows");
    assert!(w.state().notice().is_some_and(|n| n.contains("t-arrows")), "{:?}", w.state().notice());
    assert_eq!(w.state().ui_panics(), 0);
}

/// Arrow Shapes stands under Flowchart and under Business > Business Process: either path shows the one open stencil.
#[test]
fn arrow_shapes_opens_from_flowchart_and_from_business_process_as_one_stencil() {
    let mut w = edit_window(SIZE);
    open_folder(&mut w, &["Flowchart"]);
    assert!(drawn(&w, "shapes.open.Arrow Shapes"));
    // Checked, it closes from either path, and the other path shows it closed.
    hit(&mut w, "shapes.more.Arrow Shapes");
    assert!(!engine_open(&mut w).iter().any(|id| id == "arrows"));
    open_folder(&mut w, &["Business", "Business Process"]);
    assert!(!drawn(&w, "shapes.open.Arrow Shapes"), "{:?}", menu_names(&w));
    hit(&mut w, "shapes.more.Arrow Shapes");
    assert_eq!(shown_stencil(&w), "arrows");
    open_folder(&mut w, &["Flowchart"]);
    assert!(drawn(&w, "shapes.open.Arrow Shapes"), "one stencil, checked in both folders");
    close_menus(&mut w);
    assert_eq!(engine_open(&mut w).iter().filter(|id| *id == "arrows").count(), 1);
    assert_eq!(titles(&mut w).iter().filter(|n| *n == "Arrow Shapes").count(), 1);
    open_folder(&mut w, &["General"]);
    assert!(!drawn(&w, "shapes.more.Arrow Shapes"), "it is no longer under General");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A tile of a stencil that lists another's master with something that differs is dropped from that stencil, and a tile of an id past 64 bytes drops the master of that id.
#[test]
fn a_tile_of_a_member_drops_with_its_stencil_and_a_long_id_is_not_cut() {
    let _installed = synthetic::registry::install();
    let mut w = edit_window(SIZE);
    run_command(&mut w, "stencil.open", json!({"id": synthetic::registry::TWO}));
    run_command(&mut w, "window.stencil", json!({"stencil": synthetic::registry::TWO}));
    w.step();
    drag_tile_to(&mut w, "Registry Line", 4.0, 4.0);
    let line = *shape_ids(&w).last().expect("a shape was dropped");
    let doc = w.state().session().document().expect("a drawing");
    let page = doc.pages.get(0).expect("a page");
    let shape = page.shapes.iter().find(|s| s.id == line).expect("the line");
    let lock = shape.sheet.cell("LockHeight").and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned());
    assert_eq!(lock.as_deref(), Some("1"), "the membership's cell is the instance's own");
    run_command(&mut w, "stencil.open", json!({"id": synthetic::registry::ONE}));
    run_command(&mut w, "window.stencil", json!({"stencil": synthetic::registry::ONE}));
    w.step();
    drag_tile_to(&mut w, "Registry Long 128", 6.0, 4.0);
    assert_eq!(shape_ids(&w).len(), 2, "{:?}", w.state().notice());
    assert_eq!(w.state().notice(), None);
    // A former title of a stencil shows it.
    run_command(&mut w, "window.stencil", json!({"stencil": synthetic::registry::TWO}));
    run_command(&mut w, "window.stencil", json!({"stencil": synthetic::registry::FORMER_TITLE}));
    assert_eq!(shown_stencil(&w), synthetic::registry::ONE);
    assert_eq!(w.state().ui_panics(), 0);
}
