//! The stencil, its menus, and what the rest of the program makes of a part.

use diacraft_doc::{Owner, Resolver, SheetRef};
use serde_json::{Value, json};

use super::{PARTS, SMALL, branched, cell, choose, drop_at, drop_part, near, page, plan, run, text, us, user, views_of};
use crate::Session;
use crate::stencil::{Units, builtin_stencil, find_any};

/// The labels of the items of a menu, or of the submenu of the item `under`.
fn labels(items: &Value) -> Vec<&str> {
    items.as_array().unwrap().iter().map(|item| item["label"].as_str().unwrap()).collect()
}

fn menu(s: &mut Session, id: u32) -> Value {
    let page = page(s);
    run(s, "shape.actions", json!({"id": id, "page": page}))["items"].clone()
}

/// The submenu of the item `label`.
fn submenu(s: &mut Session, id: u32, label: &str) -> Vec<Value> {
    let items = menu(s, id);
    let item = items.as_array().unwrap().iter().find(|item| item["label"] == label).unwrap_or_else(|| panic!("{label}: {items}"));
    item["children"].as_array().unwrap().clone()
}

fn act(s: &mut Session, id: u32, row: &str) -> Value {
    let page = page(s);
    run(s, "shape.run_action", json!({"id": id, "page": page, "row": row}))
}

/// The labels of a submenu's items that are checked.
fn checked(items: &[Value]) -> Vec<&str> {
    items.iter().filter(|item| item["checked"] == true).map(|item| item["label"].as_str().unwrap()).collect()
}

/// The labels of a submenu's items that cannot be chosen.
fn greyed(items: &[Value]) -> Vec<&str> {
    items.iter().filter(|item| item["enabled"] == false).map(|item| item["label"].as_str().unwrap()).collect()
}

// ---- the stencil ---------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_stencil_stands_in_building_plan_with_its_parts_in_order_each_with_two_identities() {
    let stencil = builtin_stencil("dwv-fittings").expect("the stencil ships");
    assert_eq!((stencil.name, stencil.default_open), ("Drain, Waste and Vent Fittings", false));
    let mut s = us();
    run(&mut s, "stencil.open", json!({"id": "dwv-fittings"}));
    let listed = run(&mut s, "stencil.list", json!({}));
    let held = listed["stencils"].as_array().unwrap().iter().find(|e| e["id"] == "dwv-fittings").unwrap_or_else(|| panic!("{listed}"));
    let path: Vec<&str> = held["category_path"].as_array().unwrap().iter().map(|f| f["id"].as_str().unwrap()).collect();
    assert_eq!(path, ["maps-floor-plans", "building-plan"]);
    let masters: Vec<(&str, &str)> =
        held["masters"].as_array().unwrap().iter().map(|m| (m["id"].as_str().unwrap(), m["name"].as_str().unwrap())).collect();
    let ids: Vec<String> = PARTS.iter().map(|(id, ..)| format!("dwv-fittings.{id}")).collect();
    assert_eq!(masters, ids.iter().zip(PARTS).map(|(id, (_, name, ..))| (id.as_str(), name)).collect::<Vec<_>>());
    // The ordinals are the places in the stencil of 20.
    for (id, ordinal) in ids.iter().zip(1..=20) {
        let spec = find_any(id).unwrap();
        for (units, variant) in [(Units::Us, 1), (Units::Metric, 2)] {
            assert_eq!(spec.guid_for(units), format!("{{D1AC0438-{variant:04X}-4000-8000-{ordinal:012X}}}"), "{id}");
        }
        assert_eq!((spec.master_scale(Units::Us).denominator(), spec.master_scale(Units::Metric).denominator().round()), (12.0, 20.0), "{id}");
    }
    // AutoConnect's strip offers none of them.
    assert!(held["masters"].as_array().unwrap().iter().all(|m| m["autoconnect"] == false || m["one_d"] == true), "{held}");
}

/// The six Quick Shapes.
#[test]
fn the_quick_shapes_are_the_pipe_two_bends_the_sanitary_tee_the_wye_and_the_p_trap() {
    let mut s = us();
    let quick = run(&mut s, "stencil.quick", json!({"stencil": "dwv-fittings"}));
    let got: Vec<&str> = quick["stencils"][0]["masters"].as_array().unwrap().iter().filter_map(|m| m["id"].as_str()).collect();
    let want: Vec<String> =
        ["pipe", "quarter-bend", "eighth-bend", "sanitary-tee", "wye", "p-trap"].iter().map(|kind| format!("dwv-fittings.{kind}")).collect();
    assert_eq!(got, want, "{quick}");
}

/// The words of its own and those of the stencil's subject.
#[test]
fn a_search_finds_a_part_by_its_own_words_and_by_the_subject() {
    let mut s = us();
    for (words, kind) in [
        ("elbow 45", "eighth-bend"),
        ("santee", "sanitary-tee"),
        ("combo", "combination-wye-eighth-bend"),
        ("sewer wye", "wye"),
        ("cleanout tee", "test-tee"),
        ("union", "coupling"),
        ("increaser", "reducer"),
        ("access", "cleanout"),
        ("end plug", "cap"),
        ("sink trap", "p-trap"),
        ("water closet", "closet-flange"),
    ] {
        let found = run(&mut s, "stencil.search", json!({ "text": words }));
        let group = found["results"].as_array().unwrap().iter().find(|g| g["id"] == "dwv-fittings").unwrap_or_else(|| panic!("{words}: {found}"));
        let id = format!("dwv-fittings.{kind}");
        assert!(group["masters"].as_array().unwrap().iter().any(|m| m["id"] == id.as_str()), "{words}: {group}");
    }
}

/// What each part holds for the rules, whatever its master, and where a drop puts it.
#[test]
fn a_dropped_part_holds_the_cells_the_rules_read_and_lies_on_its_layers() {
    for units in ["us", "metric"] {
        for (kind, name, from, to, start) in PARTS {
            let mut s = plan(units, if units == "us" { 12.0 } else { 20.0 });
            let steps = s.history().unwrap().undo_len();
            let id = drop_part(&mut s, kind);
            assert_eq!(s.history().unwrap().undo_len(), steps + 1, "a drop is one step");
            let (pipe, branched, reducer) = (kind == "pipe", branched(kind), kind == "reducer");
            assert_eq!(text(&mut s, id, "User.DiaCraftPart"), if pipe { "dwv-pipe" } else { "dwv-fitting" });
            assert_eq!((text(&mut s, id, "User.Kind").as_str(), text(&mut s, id, "Prop.Type").as_str()), (kind, name));
            let held = ["SizeFrom", "SizeTo", "N", "Swap", "View", "JoinEnd", "ShowSize"].map(|row| user(&s, id, row));
            let place = |at: usize| at as f64;
            assert_eq!(held, [place(from), place(to), place(start), 0.0, 0.0, 0.0, f64::from(u8::from(pipe))], "{units} {kind}");
            if branched || reducer {
                let second = if reducer { SMALL.2 } else { start };
                assert_eq!(user(&s, id, "M"), place(second), "{kind}");
            }
            // A connector lays no route by a part: it is neither placeable nor routable.
            assert_eq!(cell(&s, id, "ObjType"), 4.0, "{kind}");
            near(cell(&s, id, "LocPinX"), cell(&s, id, "Width") / 2.0, kind);
            near(cell(&s, id, "LocPinY"), cell(&s, id, "Height") / 2.0, kind);
            let service = match kind {
                "vent-quarter-bend" | "vent-tee" => "Vent",
                "p-trap" => "Waste",
                _ => "Drain",
            };
            assert_eq!(text(&mut s, id, "Prop.Service"), service, "{kind}");
            let doc = s.document().unwrap();
            let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page(&s)), id).unwrap());
            let rows = Resolver::new(doc).effective_rows(&sheet, &diacraft_doc::SectionKey::new("Property", None)).unwrap();
            let names: Vec<String> = rows.iter().map(|row| format!("{:?}", row.key)).collect();
            let expected: &[&str] = match (pipe, branched, reducer) {
                (true, ..) => &["Size", "Material", "Service", "Type", "Length", "Part"],
                (_, true, _) => &["Size", "Branch", "Material", "Service", "Type", "Part"],
                (_, _, true) => &["Size", "Small", "Material", "Service", "Type", "Part"],
                _ => &["Size", "Material", "Service", "Type", "Part"],
            };
            assert_eq!(names.len(), expected.len(), "{kind}: {names:?}");
            assert!(names.iter().zip(expected).all(|(held, want)| held.contains(want)), "{kind}: {names:?}");
            assert!(!format!("{:?}", doc.masters.iter().next().unwrap()).contains("ShapeKeywords"), "{kind}: no such cell");
            let page = page(&s);
            let layers = run(&mut s, "layer.list", json!({ "page": page })).to_string();
            let own = if pipe { "Flow Segment" } else { "Flow Fitting" };
            assert!(layers.contains("Plumbing") && layers.contains(own), "{kind}: {layers}");
        }
    }
}

// ---- the menu ------------------------------------------------------------------------------------------------------------------------------

/// For the items that write the part's own rows.
#[test]
fn the_menu_of_each_kind_of_part_lists_its_items_in_order() {
    for (kind, ..) in PARTS {
        // A drawing for each: two parts at one place join on the drop.
        let mut s = us();
        let branch = if branched(kind) { Some("Branch Size") } else { None };
        let small = (kind == "reducer").then_some("Small End Size");
        // The parts with two sides that differ (2 to 8, 10 to 12, 14, 16 and 19).
        let swaps = !matches!(kind, "pipe" | "double-sanitary-tee" | "double-wye" | "coupling" | "cleanout" | "cap" | "closet-flange");
        let mut want = vec!["Size"];
        want.extend(branch);
        want.extend(small);
        want.extend(swaps.then_some("Swap Sides"));
        want.extend((!views_of(kind).is_empty()).then_some("View"));
        want.extend((kind != "pipe").then_some("Turn 45°"));
        // A part that is not joined shows Join to Nearest End; Join by Next End and Let Go show while it is joined.
        want.extend(["Join to Nearest End", "Show Size Label", "Properties"]);
        let id = drop_part(&mut s, kind);
        assert_eq!(labels(&menu(&mut s, id)), want, "{kind}");
    }
}

#[test]
fn a_view_is_chosen_from_the_menu_by_its_name() {
    for (kind, ..) in PARTS.into_iter().filter(|(kind, ..)| !views_of(kind).is_empty()) {
        let mut s = us();
        let id = drop_part(&mut s, kind);
        let names: Vec<&str> = std::iter::once("From the Side").chain(views_of(kind).iter().copied()).collect();
        let held = submenu(&mut s, id, "View");
        assert_eq!(held.iter().map(|item| item["label"].as_str().unwrap()).collect::<Vec<_>>(), names, "{kind}");
        let rows: Vec<String> = held.iter().map(|item| item["row"].as_str().unwrap().to_owned()).collect();
        assert_eq!(rows, (0..names.len()).map(|at| format!("View{at}")).collect::<Vec<_>>(), "{kind}");
        assert_eq!(checked(&held), ["From the Side"], "{kind}");
        for (at, name) in names.iter().enumerate().rev() {
            let steps = s.history().unwrap().undo_len();
            act(&mut s, id, &format!("View{at}"));
            assert_eq!(user(&s, id, "View"), at as f64, "{kind}: {name}");
            assert_eq!(s.history().unwrap().undo_len(), steps + 1, "{kind}: one step");
            assert_eq!(checked(&submenu(&mut s, id, "View")), [*name], "{kind}");
        }
    }
}

/// The sizes of the small end of a reducer, those from the large end up greyed.
#[test]
fn a_small_end_is_chosen_from_the_menu_and_no_end_as_large_as_the_part() {
    for (units, scale, names) in [("us", 12.0, super::US), ("metric", 20.0, super::METRIC)] {
        let mut s = plan(units, scale);
        let id = drop_part(&mut s, "reducer");
        assert_eq!(submenu(&mut s, id, "Size").iter().map(|item| item["label"].as_str().unwrap()).collect::<Vec<_>>(), names[1..]);
        let small = submenu(&mut s, id, "Small End Size");
        assert_eq!(small.iter().map(|item| item["label"].as_str().unwrap()).collect::<Vec<_>>(), names[..=SMALL.1]);
        assert_eq!(
            small.iter().map(|item| item["row"].as_str().unwrap()).collect::<Vec<_>>(),
            ["Small0", "Small1", "Small2", "Small3", "Small4", "Small5"]
        );
        assert_eq!((checked(&small), greyed(&small)), (vec![names[2]], names[3..=SMALL.1].to_vec()), "the run is at {}", names[3]);
        act(&mut s, id, "Small0");
        assert_eq!((text(&mut s, id, "Prop.Small").as_str(), user(&s, id, "M")), (names[0], 0.0));
        let page = page(&s);
        assert!(s.execute("shape.run_action", &json!({"id": id, "page": page, "row": "Small3"})).is_err(), "a greyed size is refused");
        act(&mut s, id, "Size5");
        assert_eq!(greyed(&submenu(&mut s, id, "Small End Size")), [names[5]]);
    }
}

#[test]
fn a_size_is_chosen_from_the_menu_in_the_words_of_the_units() {
    for (units, scale, names) in [("us", 12.0, super::US), ("metric", 20.0, super::METRIC)] {
        let mut s = plan(units, scale);
        let id = drop_part(&mut s, "wye");
        let sizes = submenu(&mut s, id, "Size");
        assert_eq!(sizes.iter().map(|item| item["label"].as_str().unwrap()).collect::<Vec<_>>(), names);
        assert_eq!((checked(&sizes), greyed(&sizes)), (vec![names[3]], Vec::<&str>::new()));
        let branches = submenu(&mut s, id, "Branch Size");
        assert_eq!((checked(&branches), greyed(&branches)), (vec![names[3]], names[4..].to_vec()), "sizes above the run are greyed");
        let steps = s.history().unwrap().undo_len();
        act(&mut s, id, "Size4");
        assert_eq!((text(&mut s, id, "Prop.Size").as_str(), user(&s, id, "N")), (names[4], 4.0));
        act(&mut s, id, "Branch2");
        assert_eq!((text(&mut s, id, "Prop.Branch").as_str(), user(&s, id, "M")), (names[2], 2.0));
        assert_eq!(s.history().unwrap().undo_len(), steps + 2, "each item is one step");
        assert_eq!(checked(&submenu(&mut s, id, "Size")), [names[4]]);
        assert_eq!(checked(&submenu(&mut s, id, "Branch Size")), [names[2]]);
        let page = page(&s);
        assert!(s.execute("shape.run_action", &json!({"id": id, "page": page, "row": "Branch6"})).is_err(), "a greyed size is refused");
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "edit.undo", json!({}));
        assert_eq!((user(&s, id, "N"), user(&s, id, "M")), (3.0, 3.0));
    }
    // A master has the rows of its own list only, by their places in the whole list.
    let mut s = us();
    let id = drop_part(&mut s, "vent-quarter-bend");
    let rows: Vec<String> = submenu(&mut s, id, "Size").iter().map(|item| item["row"].as_str().unwrap().to_owned()).collect();
    assert_eq!(rows, ["Size1", "Size2", "Size3"]);
}

#[test]
fn swap_turn_and_label_each_write_the_part_and_nothing_else() {
    let mut s = us();
    let id = drop_part(&mut s, "sanitary-tee");
    act(&mut s, id, "SwapSides");
    assert_eq!((user(&s, id, "Swap"), user(&s, id, "Side")), (1.0, -1.0));
    act(&mut s, id, "SwapSides");
    assert_eq!((user(&s, id, "Swap"), user(&s, id, "Side")), (0.0, 1.0));
    let pin = (cell(&s, id, "PinX"), cell(&s, id, "PinY"));
    for turned in [45.0_f64, 90.0, 135.0] {
        act(&mut s, id, "Turn");
        near(cell(&s, id, "Angle"), turned.to_radians(), "turned");
    }
    assert_eq!((cell(&s, id, "PinX"), cell(&s, id, "PinY")), pin, "about its pin");
    let shown = |s: &mut Session| menu(s, id).as_array().unwrap().iter().any(|item| item["label"] == "Show Size Label" && item["checked"] == true);
    assert!(!shown(&mut s));
    act(&mut s, id, "ShowSize");
    assert!(shown(&mut s) && user(&s, id, "ShowSize") == 1.0);
    let answer = act(&mut s, id, "Properties");
    assert_eq!(answer["opens"], "shape_data", "{answer}");
    // A joined part is turned by its join (a bend let go beside the branch of a tee).
    let mut s = us();
    drop_at(&mut s, "sanitary-tee", 96.0, 60.0);
    let bend = drop_at(&mut s, "quarter-bend", 99.6, 60.6);
    assert!(user(&s, bend, "JoinEnd") > 0.0, "the bend joined the tee");
    let page = page(&s);
    let refused = s.execute("shape.run_action", &json!({"id": bend, "page": page, "row": "Turn"})).unwrap_err().to_string();
    assert!(refused.contains("cannot be chosen"), "greyed while the part is joined: {refused}");
}

// ---- connectors ----------------------------------------------------------------------------------------------------------------------------

/// AutoConnect takes no part, by either end, from a master or as a neighbour.
#[test]
fn autoconnect_takes_no_pipe_and_no_fitting() {
    let mut s = us();
    let on = page(&s);
    let (tee, pipe) = (drop_part(&mut s, "sanitary-tee"), super::drop_at(&mut s, "pipe", 60.0, 20.0));
    let answer = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": on, "x": 8.0, "y": 4.0}));
    let rect = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    let steps = s.history().unwrap().undo_len();
    for (call, part) in [
        (json!({"from": tee, "direction": "right"}), "a pipe fitting"),
        (json!({"from": tee, "direction": "right", "existing": true}), "a pipe fitting"),
        (json!({"from": pipe, "direction": "right"}), "a drain pipe"),
        (json!({"from": rect, "direction": "left", "to": tee}), "a pipe fitting"),
        (json!({"from": rect, "direction": "left", "to": pipe}), "a drain pipe"),
        (json!({"from": rect, "direction": "down", "master": "dwv-fittings.wye"}), "a pipe fitting"),
        (json!({"from": rect, "direction": "down", "master": "dwv-fittings.pipe"}), "a drain pipe"),
    ] {
        let refused = s.execute("connector.autoconnect", &call).expect_err(&format!("{call}")).to_string();
        assert!(refused.contains(part), "{call}: {refused}");
    }
    assert_eq!(s.history().unwrap().undo_len(), steps, "a refusal changes nothing");
    let found = run(&mut s, "connector.neighbour", json!({"from": rect, "direction": "left"}));
    assert_eq!(found["neighbour"], Value::Null, "the tee is no neighbour: {found}");
    // The word on the shape says it, not the master: a shape that is given the word is taken no more.
    choose(&mut s, tee, "Material", "ABS");
    assert!(crate::draw::is_unjoined(s.document().unwrap(), on, tee) && !crate::draw::is_unjoined(s.document().unwrap(), on, rect));
    assert!(crate::draw::is_unjoined_master("dwv-fittings.pipe") && crate::draw::is_unjoined_master("garden-planning.raised-bed"));
    assert!(!crate::draw::is_unjoined_master("rectangle") && !crate::draw::is_unjoined_master("garden-planning.planting-key"));
}
