//! Every group that DiaCraft makes ties its members before it is saved, so another program's resize moves the members with the group.

use std::path::PathBuf;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, Shape, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::decor::{self, Family};
use diacraft_engine::stencil::{Units, all_masters, ensure_master_in};
use serde_json::json;

use crate::draw::group::group_size::FOLLOWS;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{blank_session, run};

fn is_line(res: &Resolver<'_>, sheet: &SheetRef) -> bool {
    let has =
        |name: &str| res.resolve(sheet, &CellAddr::direct(name)).is_some_and(|found| found.formula.cell.is_some() || found.value.cell.is_some());
    ["BeginX", "BeginY", "EndX", "EndY"].into_iter().all(has)
}

fn is_plain(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> bool {
    res.resolve(sheet, &CellAddr::direct(name)).and_then(|found| found.formula.cell).and_then(|cell| cell.formula.text()).is_none()
}

fn label(prefix: &str, shape: &Shape) -> String {
    format!("{prefix} {} ({})", shape.id, shape.name.as_deref().unwrap_or(""))
}

fn check_groups_in(doc: &Document, owner: Owner, maker: &str, faults: &mut Vec<String>) {
    let res = Resolver::new(doc);
    let Some(list) = doc.shapes_of(owner) else { return };
    let mut stack: Vec<ShapeRef> = (0_u32..).zip(list.iter()).map(|(place, _)| ShapeRef::top(owner, place)).collect();
    while let Some(at) = stack.pop() {
        let Some(shape) = doc.shape(&at) else { continue };
        for (place, member) in (0_u32..).zip(shape.children.iter()) {
            if member.del {
                continue;
            }
            let child = at.child(place);
            let sheet = SheetRef::Shape(child.clone());
            if !is_line(&res, &sheet) {
                let plain: Vec<&str> = ["Width", "Height", "PinX", "PinY"].into_iter().filter(|name| is_plain(&res, &sheet, name)).collect();
                if !plain.is_empty() {
                    faults.push(format!("{maker}: group {} holds member {} with plain {}", label("", shape), label("", member), plain.join(", ")));
                }
            }
            if !member.children.is_empty() {
                stack.push(child);
            }
        }
    }
}

fn check_pages(doc: &Document, maker: &str, faults: &mut Vec<String>) {
    for page in doc.pages.iter() {
        check_groups_in(doc, Owner::Page(page.id), &format!("{maker} page {}", page.id), faults);
    }
}

fn check_builtin_masters(faults: &mut Vec<String>) {
    let mut doc = Document::new_blank();
    let mut named: Vec<(u32, &str)> = Vec::new();
    for spec in all_masters() {
        if spec.is_pattern_only() || spec.report().is_some() || spec.built().is_some() {
            continue;
        }
        let id = ensure_master_in(&mut doc, spec, Units::Us).unwrap_or_else(|e| panic!("{}: {e:?}", spec.id));
        named.push((id, spec.id));
    }
    for (id, name) in named {
        check_groups_in(&doc, Owner::Master(id), &format!("master {name}"), faults);
    }
}

fn configure_calendar(s: &mut Session, master: &str) -> u32 {
    let id = drop_shape(s, master, 4.25, 5.5);
    let params = match master {
        "calendar.day" => json!({"id": id, "date": "2028-02-08"}),
        "calendar.week" => json!({"id": id, "start": "2028-02-07", "first_weekday": "monday"}),
        "calendar.multiple-week" => json!({"id": id, "start": "2028-02-07", "end": "2028-02-20", "first_weekday": "monday"}),
        "calendar.year" => json!({"id": id, "year": 2028}),
        _ => json!({"id": id, "month": 2, "year": 2028, "first_weekday": "monday"}),
    };
    run(s, "calendar.configure", params);
    id
}

fn place_schedule(s: &mut Session, report: &str, master: &str) -> u32 {
    drop_shape(s, master, 3.25, 4.5);
    let answer = run(s, "report.run", json!({"report": report, "page": 1, "place": true}));
    assert!(answer["id"].as_u64().is_some(), "{report}: no table placed: {answer}");
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn check_makers(faults: &mut Vec<String>) {
    for master in ["calendar.day", "calendar.week", "calendar.multiple-week", "calendar.month", "calendar.thumbnail-month", "calendar.year"] {
        let mut s = blank_session();
        configure_calendar(&mut s, master);
        check_pages(doc(&s), &format!("calendar {master}"), faults);
    }
    for (report, master) in [("door-schedule", "walls-shell-structure.door"), ("window-schedule", "walls-shell-structure.window")] {
        let mut s = blank_session();
        place_schedule(&mut s, report, master);
        check_pages(doc(&s), &format!("schedule {report}"), faults);
    }
    let mut s = blank_session();
    drop_shape(&mut s, "garden-planning.planting-key", 5.0, 4.0);
    check_pages(doc(&s), "planting key", faults);
    for family in [Family::Background, Family::Border] {
        for design in decor::designs(family) {
            let doc = decor::sample(family, design.id).unwrap();
            check_pages(&doc, &format!("design {}", design.id), faults);
        }
    }
    for sample in diacraft_engine::template::sample::SAMPLES.iter() {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"sample": sample.id}));
        check_pages(doc(&s), &format!("sample {}", sample.id), faults);
    }
    for spec in diacraft_engine::template::templates() {
        let built = diacraft_engine::template::build("group ties test", spec).unwrap();
        check_pages(&built.document, &format!("template {}", spec.id), faults);
    }
}

fn stencil_files() -> Vec<PathBuf> {
    let folder = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/stencils"));
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()).collect();
    files.retain(|path| path.extension().is_some_and(|extension| extension == "diacraft-stencil"));
    files.sort();
    files
}

fn check_stencils(faults: &mut Vec<String>) {
    for path in stencil_files() {
        let stem = path.file_stem().and_then(|name| name.to_str()).unwrap_or("stencil").to_owned();
        let bytes = std::fs::read(&path).unwrap();
        let (doc, _) = diacraft_native::read(&bytes, &diacraft_native::Limits::default()).unwrap_or_else(|e| panic!("{stem}: {e}"));
        for master in doc.masters.iter() {
            let name = master.name.as_deref().unwrap_or("");
            check_groups_in(&doc, Owner::Master(master.id), &format!("stencil {stem} master {name}"), faults);
        }
    }
}

#[test]
fn no_group_made_by_diacraft_holds_a_plain_number_member() {
    let mut faults = Vec::new();
    check_builtin_masters(&mut faults);
    check_makers(&mut faults);
    check_stencils(&mut faults);
    assert!(faults.is_empty(), "{} groups hold members with plain numbers:\n{}", faults.len(), faults.join("\n"));
}

fn resolved_number(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> f64 {
    let found = res.resolve(sheet, &CellAddr::direct(name)).unwrap_or_else(|| panic!("no cell {name}"));
    found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).unwrap_or_else(|| panic!("{name} holds no number"))
}

fn cell_number(doc: &Document, page: u32, id: u32, name: &str) -> f64 {
    let at = doc.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    let res = Resolver::new(doc);
    resolved_number(&res, &SheetRef::Shape(at), name)
}

/// The four cells of every member directly in `group`, by shape id, in member order.
fn member_numbers(doc: &Document, page: u32, group: u32) -> Vec<(u32, [f64; 4])> {
    let at = doc.find_shape(Owner::Page(page), group).unwrap_or_else(|| panic!("no group {group} on page {page}"));
    let shape = doc.shape(&at).unwrap_or_else(|| panic!("no group {group} on page {page}"));
    let res = Resolver::new(doc);
    let mut out = Vec::new();
    for (place, member) in (0_u32..).zip(shape.children.iter()) {
        if member.del {
            continue;
        }
        let child = at.child(place);
        let sheet = SheetRef::Shape(child);
        if is_line(&res, &sheet) {
            continue;
        }
        out.push((member.id, FOLLOWS.map(|(name, _)| resolved_number(&res, &sheet, name))));
    }
    out
}

fn set_width(s: &mut Session, page: u32, group: u32, formula: &str) {
    run(s, "sheet.set_cell", json!({"page": page, "id": group, "cell": "Width", "formula": formula, "force": true}));
}

fn assert_close(maker: &str, what: &str, got: [f64; 4], want: [f64; 4]) {
    for (((name, _), a), b) in FOLLOWS.iter().zip(got).zip(want) {
        assert!((a - b).abs() <= 1.0e-9 * b.abs().max(1.0), "{maker}: {what} {name} is {a}, wanted {b}");
    }
}

#[track_caller]
fn assert_follows_width(s: &mut Session, maker: &str, page: u32, group: u32) {
    let before = member_numbers(doc(s), page, group);
    assert!(!before.is_empty(), "{maker}: group {group} has no members");
    let width = cell_number(doc(s), page, group, "Width");
    set_width(s, page, group, &format!("{}", width * 0.6));
    let after = member_numbers(doc(s), page, group);
    assert_eq!(after.len(), before.len(), "{maker}: the member list changed");
    for ((id, old), (other, new)) in before.iter().zip(after.iter()) {
        assert_eq!(id, other, "{maker}: the member order changed");
        assert_close(maker, &format!("member {id}"), *new, [old[0] * 0.6, old[1], old[2] * 0.6, old[3]]);
    }
}

#[track_caller]
fn assert_resize_same(s: &mut Session, maker: &str, page: u32, group: u32) {
    let d = doc(s);
    let (w0, h0) = (cell_number(d, page, group, "Width"), cell_number(d, page, group, "Height"));
    let left = cell_number(d, page, group, "PinX") - cell_number(d, page, group, "LocPinX");
    let bottom = cell_number(d, page, group, "PinY") - cell_number(d, page, group, "LocPinY");
    let k = diacraft_engine::draw::units_per_inch(d, page);
    let before = member_numbers(d, page, group);
    let (x, y) = ((left + 0.125 * k) / k, (bottom + 0.0625 * k) / k);
    run(s, "shape.resize", json!({"page": page, "id": group, "x": x, "y": y, "width": w0 * 0.75 / k, "height": h0 * 0.8 / k}));
    let d = doc(s);
    let (w1, h1) = (cell_number(d, page, group, "Width"), cell_number(d, page, group, "Height"));
    let (sx, sy) = (w1 / w0, h1 / h0);
    let after = member_numbers(d, page, group);
    assert_eq!(after.len(), before.len(), "{maker}: the member list changed");
    for ((id, old), (other, new)) in before.iter().zip(after.iter()) {
        assert_eq!(id, other, "{maker}: the member order changed");
        assert_close(maker, &format!("member {id} resized"), *new, [old[0] * sx, old[1] * sy, old[2] * sx, old[3] * sy]);
    }
}

fn assert_calendars_follow() {
    for master in ["calendar.day", "calendar.week", "calendar.multiple-week", "calendar.month", "calendar.thumbnail-month", "calendar.year"] {
        let mut s = blank_session();
        let group = configure_calendar(&mut s, master);
        assert_follows_width(&mut s, &format!("calendar {master}"), 1, group);
    }
}

fn assert_schedules_follow() {
    for (report, master) in [("door-schedule", "walls-shell-structure.door"), ("window-schedule", "walls-shell-structure.window")] {
        let mut s = blank_session();
        let group = place_schedule(&mut s, report, master);
        assert_follows_width(&mut s, &format!("schedule {report}"), 1, group);
    }
}

#[test]
fn every_maker_member_follows_a_width_written_in_its_group() {
    assert_calendars_follow();
    assert_schedules_follow();
    let mut s = blank_session();
    let group = drop_shape(&mut s, "garden-planning.planting-key", 5.0, 4.0);
    assert_follows_width(&mut s, "planting key", 1, group);
}

fn assert_calendars_resize_same() {
    for master in ["calendar.day", "calendar.week", "calendar.multiple-week", "calendar.month", "calendar.thumbnail-month", "calendar.year"] {
        let mut s = blank_session();
        let group = configure_calendar(&mut s, master);
        assert_resize_same(&mut s, &format!("calendar {master}"), 1, group);
    }
}

#[test]
fn every_maker_resize_keeps_the_same_places() {
    assert_calendars_resize_same();
    assert_schedules_resize_same();
    let mut s = blank_session();
    let group = drop_shape(&mut s, "garden-planning.planting-key", 5.0, 4.0);
    assert_resize_same(&mut s, "planting key", 1, group);
}

/// A report table is locked against sizing (`LockWidth`, `LockHeight`, `LockAspect`).
fn assert_schedules_resize_same() {
    for (report, master) in [("door-schedule", "walls-shell-structure.door"), ("window-schedule", "walls-shell-structure.window")] {
        let mut s = blank_session();
        let group = place_schedule(&mut s, report, master);
        assert!(cell_number(doc(&s), 1, group, "LockWidth") != 0.0 && cell_number(doc(&s), 1, group, "LockHeight") != 0.0, "{report}: locked");
    }
}

#[test]
fn a_calendar_configured_after_a_resize_still_builds_tied_members() {
    let mut s = blank_session();
    let group = configure_calendar(&mut s, "calendar.month");
    let (width, height) = (cell_number(doc(&s), 1, group, "Width"), cell_number(doc(&s), 1, group, "Height"));
    set_width(&mut s, 1, group, &format!("{}", width * 0.75));
    assert!((cell_number(doc(&s), 1, group, "Width") - width * 0.75).abs() < 1.0e-9);
    run(&mut s, "calendar.configure", json!({"id": group, "month": 3, "year": 2028, "first_weekday": "monday"}));
    assert!((cell_number(doc(&s), 1, group, "Width") - width * 0.75).abs() < 1.0e-9, "the calendar keeps its width");
    assert!((cell_number(doc(&s), 1, group, "Height") - height).abs() < 1.0e-9, "the calendar keeps its height");
    let mut faults = Vec::new();
    check_groups_in(doc(&s), Owner::Page(1), "calendar configured after a resize", &mut faults);
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn a_key_updated_after_a_resize_still_builds_tied_members() {
    let mut s = blank_session();
    let group = drop_shape(&mut s, "garden-planning.planting-key", 5.0, 4.0);
    let before = member_numbers(doc(&s), 1, group);
    let width = cell_number(doc(&s), 1, group, "Width");
    set_width(&mut s, 1, group, &format!("{}", width * 0.6));
    run(&mut s, "shapedata.set", json!({"page": 1, "id": group, "row": "Language", "value": "Français"}));
    assert!((cell_number(doc(&s), 1, group, "Width") - width).abs() < 1.0e-9, "the key takes its width back");
    let after = member_numbers(doc(&s), 1, group);
    assert_eq!(after.len(), before.len(), "the key keeps its members");
    // (Members that were made narrower are other parts than the key's own, so they are made anew and have new numbers.)
    for ((id, old), (_, new)) in before.iter().zip(after.iter()) {
        for (((name, _), a), b) in FOLLOWS.iter().zip(new).zip(old) {
            assert!((a - b).abs() <= 1.0e-9 * b.abs().max(1.0), "key member {id} {name} is {a}, wanted {b}");
        }
    }
    let mut faults = Vec::new();
    check_groups_in(doc(&s), Owner::Page(1), "key updated after a resize", &mut faults);
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn a_schedule_placed_again_after_a_resize_is_the_same_table() {
    let mut s = blank_session();
    drop_shape(&mut s, "walls-shell-structure.door", 3.25, 4.5);
    let first = run(&mut s, "report.run", json!({"report": "door-schedule", "page": 1, "place": true}));
    let id = u32::try_from(first["id"].as_u64().unwrap()).unwrap();
    let width = cell_number(doc(&s), 1, id, "Width");
    set_width(&mut s, 1, id, &format!("{}", width * 0.6));
    let second = run(&mut s, "report.run", json!({"report": "door-schedule", "page": 1, "place": true}));
    for key in ["columns", "rows", "width", "height"] {
        assert_eq!(first[key], second[key], "the second table's {key}");
    }
    let mut faults = Vec::new();
    check_groups_in(doc(&s), Owner::Page(1), "schedule placed after a resize", &mut faults);
    assert!(faults.is_empty(), "{faults:#?}");
}
