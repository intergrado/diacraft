//! **Many Tasks of the BPMN stencil are saved as an `.odg`, the outline of each member once**: what the masters give is said to be theirs, and a drawing of them opens as
//! it was saved.
//!
//! A Task is twelve shapes, with the outline of every mark that it can show, the hidden ones too.

mod caps;
mod flows;
mod frames;
#[cfg(target_os = "linux")]
pub(crate) mod held;
mod instances;
mod writings;

use std::collections::BTreeSet;

use diacraft_doc::{Cell, CellAddr, Cells, Document, FormulaSlot, Lookup, RowKey, Section, Shape, TextPart, Value};
use diacraft_engine::{Session, check};
use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use serde_json::json;

use crate::draw::group::group_geometry::{assert_same_picture, effective, group, render, values};
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::io::formats::odgfile::odg_from_vsdx::{cells, page, root_style, shape};
use crate::run;
use crate::support::native_common::{Dir, opened, pinned};
use crate::support::odg_build::part_of;

pub(crate) const TASK: &str = "bpmn.task";

/// The Tasks of the largest page that an `.odg` holds, with the flows between them.
const MOST_TASKS: u32 = 5_000;

/// Drops `count` Tasks into the drawing, each with an `ID` and a text of its own. → their shapes' `ID`s.
pub(crate) fn drop_tasks(s: &mut Session, count: u32) -> Vec<u32> {
    let page = doc(s).pages.get(0).unwrap().id;
    let mut ids = Vec::new();
    for at in 0..count {
        let (x, y) = (1.0 + f64::from(at % 40) * 1.5, 1.0 + f64::from(at / 40) * 1.25);
        let id = id_of(&run(s, "shape.drop", json!({ "master": TASK, "page": page, "x": x, "y": y })));
        run(s, "sheet.set_cell", json!({ "page": page, "id": id, "cell": "Prop.BpmnId.Value", "formula": format!("\"t{at}\"") }));
        run(s, "shape.set_text", json!({ "page": page, "id": id, "text": format!("Task {at}") }));
        ids.push(id);
    }
    ids
}

/// Saves the drawing as `name`. → what the save said, whose check read the file and found nothing.
pub(crate) fn save_as(s: &mut Session, dir: &Dir, name: &str) -> serde_json::Value {
    let said = s.execute("file.save_as", &json!({ "path": dir.path(name) })).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert_eq!((&said["checked"]["done"], &said["checked"]["classes"]), (&json!(true), &json!([])), "{said}");
    said
}

/// The content of the file `name`, with DiaCraft's data under the one prefix `diacraft`: the styles that a save adds to an opened file declare a prefix that no element there does (`diacraft1`, and
/// `diacraft2` in the next such save).
pub(crate) fn content(dir: &Dir, name: &str) -> String {
    let content = part_of(&dir.read(name), "content.xml");
    let declared = content.split("=\"urn:app.diacraft:extension\"").filter_map(|before| before.rsplit_once("xmlns:").map(|(_, prefix)| prefix));
    let prefixes: BTreeSet<&str> = declared.filter(|prefix| prefix.bytes().all(|byte| byte.is_ascii_alphanumeric())).collect();
    prefixes.into_iter().fold(content.clone(), |content, prefix| content.replace(&format!(" {prefix}:"), " diacraft:"))
}

/// The values of the attribute `name` of the content, in their order.
pub(crate) fn attributes<'a>(content: &'a str, name: &str) -> Vec<&'a str> {
    let start = format!(" diacraft:{name}=\"");
    content.split(&start).skip(1).filter_map(|rest| rest.split_once('"').map(|(value, _)| value)).collect()
}

/// What a shape holds itself of its outline: each section with its rows and their cells, by their values alone for the section `edited`, whose formulas the file writes out.
fn outline(shape: &Shape, edited: Option<(u32, u32)>) -> Vec<String> {
    let of = |section: &Section| {
        let by_value = edited.is_some_and(|(id, ix)| shape.id == id && section.ix == Some(ix));
        let cells = |cells: &Cells| {
            let text = |cell: &Cell| format!("{:?}={:?}", cell.formula.text().filter(|_| !by_value), cell.value.as_ref().map(Value::text));
            cells.iter().map(|(name, cell)| format!("{} {}", name.as_str(), text(cell))).collect::<Vec<_>>().join(" ")
        };
        let rows: Vec<String> = section.rows.iter().map(|row| format!("{:?} {:?} {}", row.ix, row.row_type, cells(&row.cells))).collect();
        format!("{:?} {}: {}", section.ix, cells(&section.cells), rows.join("; "))
    };
    shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").map(|section| of(section)).collect()
}

/// Every shape of the first page, a group before its members.
pub(crate) fn shapes(d: &Document) -> Vec<&Shape> {
    fn put<'a>(shape: &'a Shape, out: &mut Vec<&'a Shape>) {
        out.push(shape);
        shape.children.iter().for_each(|child| put(child, out));
    }
    let mut out = Vec::new();
    d.pages.get(0).unwrap().shapes.iter().for_each(|shape| put(shape, &mut out));
    out
}

/// The drawing read is the one saved: nothing that the check of a save compares differs, and the outlines are the same.
#[track_caller]
fn assert_same_drawing(made: &Document, read: &Document, edited: Option<(u32, u32)>) {
    assert_eq!(check::explain(made, read), Vec::<String>::new());
    assert_same_outlines(made, read, edited);
}

/// Each shape stands for the same shape of the same master and holds the same outline itself.
#[track_caller]
pub(crate) fn assert_same_outlines(made: &Document, read: &Document, edited: Option<(u32, u32)>) {
    let (made, read) = (shapes(made), shapes(read));
    assert_eq!(made.len(), read.len());
    for (a, b) in made.iter().zip(&read) {
        assert_eq!((a.id, &a.kind, a.master, a.master_shape, a.children.len()), (b.id, &b.kind, b.master, b.master_shape, b.children.len()));
        assert_eq!(outline(a, edited), outline(b, edited), "the outline of shape {}", a.id);
    }
}

fn text(shape: &Shape) -> String {
    let parts = shape.text.iter().flat_map(|text| text.parts.iter());
    parts.filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.to_string()) } else { None }).collect()
}

pub(crate) fn members(shape: &Shape) -> usize {
    shape.children.iter().map(|member| 1 + members(member)).sum()
}

/// `count` Tasks are dropped, saved as an `.odg` and opened: twelve shapes for each, with its `ID`, its text and its place.
fn are_saved_and_opened(count: u32) {
    let dir = Dir::new();
    let mut s = pinned();
    drop_tasks(&mut s, count);
    save_as(&mut s, &dir, "tasks.odg");
    let again = opened(&dir.path("tasks.odg"));
    let (drawing, file) = (doc(&s), doc(&again));
    let tasks = |d: &Document| d.pages.get(0).unwrap().shapes.iter().cloned().collect::<Vec<_>>();
    let (before, after) = (tasks(drawing), tasks(file));
    assert_eq!(after.len(), count as usize);
    for (at, (made, read)) in before.iter().zip(&after).enumerate() {
        // The words of a Task stand on a member of it.
        let holder = diacraft_engine::draw::typing_target(file, file.pages.get(0).unwrap().id, read.id);
        let words = shapes(file).into_iter().find(|shape| shape.id == holder).map(text);
        assert_eq!((1 + members(read), words), (12, Some(format!("Task {at}"))));
        let Lookup::Found(id) = read.sheet.lookup(&CellAddr::in_row("Property", None, RowKey::name("BpmnId"), "Value")) else { panic!("no BpmnId") };
        assert_eq!(id.value.as_ref().map(Value::text), Some(format!("t{at}").as_str()));
        for cell in ["PinX", "PinY", "Width", "Height"] {
            assert!((num(drawing, made.id, cell) - num(file, read.id, cell)).abs() < 1e-6, "{cell} of Task {at}");
        }
    }
    assert_same_drawing(drawing, file, None);
}

#[test]
fn six_hundred_tasks_are_saved_as_odg_and_opened() {
    are_saved_and_opened(600);
}

/// The bound is a third of what the file held with the outline of each member written out: 10,203,791 bytes.
#[test]
fn the_content_of_a_hundred_tasks_says_what_is_the_masters_in_a_few_words() {
    let dir = Dir::new();
    let mut s = pinned();
    drop_tasks(&mut s, 100);
    save_as(&mut s, &dir, "tasks.odg");
    let content = content(&dir, "tasks.odg");
    assert!(content.len() < 3_000_000, "{} bytes", content.len());
}

/// The number of a section's row that has an `X` with a formula, and the number of the section, of the first shape in `shapes` that has one.
pub(crate) fn formula_cell<'a>(shapes: impl Iterator<Item = &'a Shape>) -> (u32, String) {
    for shape in shapes {
        for section in shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry") {
            let row =
                section.rows.iter().find(|row| row.cells.get("X").is_some_and(|x| matches!(x.formula, FormulaSlot::Local(_) | FormulaSlot::Inherit)));
            if let Some(row) = row {
                return (shape.id, format!("Geometry{}.X{}", section.ix.unwrap() + 1, row.ix.unwrap()));
            }
        }
    }
    panic!("no formula in an outline")
}

/// A Task opened from the file follows its master as one that was never saved does.
#[test]
fn an_edit_of_the_master_reaches_the_tasks_of_an_opened_odg() {
    let dir = Dir::new();
    let mut s = pinned();
    drop_tasks(&mut s, 3);
    save_as(&mut s, &dir, "tasks.odg");
    let mut again = opened(&dir.path("tasks.odg"));
    let master = doc(&s).masters.iter().next().unwrap().clone();
    let (of, cell) = formula_cell(master.shapes.get(0).unwrap().children.iter().map(|member| &**member));
    let member = shapes(doc(&s)).iter().find(|shape| shape.master_shape == Some(of)).unwrap().id;
    let before = effective(doc(&again), member);
    for session in [&mut s, &mut again] {
        run(session, "sheet.set_cell", json!({ "master": master.id, "id": of, "cell": cell, "formula": "Width*0.3125" }));
    }
    let after = effective(doc(&again), member);
    assert_ne!(after, before, "the master's {cell} reaches the member");
    assert_eq!(after, effective(doc(&s), member));
    assert_same_picture(&again, &render(&s), "after the edit");
}

/// The drawing of an instance that holds nothing of its master's outline.
pub(crate) fn bare_instance() -> Vec<u8> {
    let frame = |x: f64| {
        cells(&[
            ("PinX", x, ""),
            ("PinY", 8.0, ""),
            ("Width", 1.0, ""),
            ("Height", 1.0, ""),
            ("LocPinX", 0.5, "Width*0.5"),
            ("LocPinY", 0.5, "Height*0.5"),
        ])
    };
    let points = [("MoveTo", 0.0, 0.0), ("LineTo", 1.0, 0.0), ("LineTo", 0.75, 1.0), ("LineTo", 0.0, 0.0)];
    let rows: String = points
        .iter()
        .enumerate()
        .map(|(at, (kind, x, y))| {
            let cells = cells(&[("X", *x, &format!("Width*{x}")), ("Y", *y, &format!("Height*{y}"))]);
            format!(r#"<Row T="{kind}" IX="{}">{cells}</Row>"#, at + 1)
        })
        .collect();
    let master = shape(5, r#"Type="Shape""#, &format!(r#"{}<Section N="Geometry" IX="0">{rows}</Section>"#, frame(1.0)));
    let instance = format!(r#"<Shape ID="1" Type="Shape" Master="1">{}</Shape>"#, cells(&[("PinX", 7.0, ""), ("PinY", 8.0, "")]));
    VsdxBuilder::new().styles(&root_style("")).master(MasterSpec::new(1, "Made").shapes(&master)).page(page("", &instance)).build()
}

/// What a person does to a Task leaves the rest of it its master's: one resized, one turned, one with a mark shown, one with a cell of an outline edited by hand, one in a group, and beside them an
/// instance that holds nothing of its outline.
#[test]
fn there_and_back() {
    let dir = Dir::new();
    let mut s = opened(&dir.write("a.vsdx", &bare_instance()));
    let ids: Vec<u32> = (0..6u32).map(|at| drop_shape(&mut s, TASK, 1.5 + f64::from(at % 3) * 2.0, 2.0 + f64::from(at / 3) * 2.0)).collect();
    run(&mut s, "shape.resize", json!({ "page": 1, "id": ids[0], "x": 0.5, "y": 1.0, "width": 1.75, "height": 1.25 }));
    run(&mut s, "shape.rotate", json!({ "page": 1, "ids": [ids[1]], "by": 30 }));
    run(&mut s, "sheet.set_cell", json!({ "page": 1, "id": ids[2], "cell": "Prop.BpmnTaskType.Value", "formula": "\"Service\"" }));
    let (member, cell) = formula_cell(shapes(doc(&s)).iter().copied().skip_while(|shape| shape.id != ids[3]));
    run(&mut s, "sheet.set_cell", json!({ "page": 1, "id": member, "cell": cell, "formula": "Width*0.3125" }));
    group(&mut s, &[ids[4], ids[5]]);
    let before = render(&s);
    save_as(&mut s, &dir, "b.odg");
    let again = opened(&dir.path("b.odg"));
    let section = cell.trim_start_matches("Geometry").split_once('.').unwrap().0.parse::<u32>().unwrap() - 1;
    assert_same_drawing(doc(&s), doc(&again), Some((member, section)));
    assert_same_picture(&again, &before, "the drawing opened");
    let content = content(&dir, "b.odg");
    let items = attributes(&content, "as-master");
    assert_eq!(items.iter().filter(|item| item.ends_with(" i.0")).count(), 1, "the instance that holds nothing: {items:?}");
    let edited = attributes(&content, &format!("s-Geometry-{section}"));
    assert_eq!(edited.iter().filter(|text| text.contains("Width*0.3125")).count(), 1, "the edited section is written out: {edited:?}");
}

/// A save into the opened file says the outlines of the Task that was resized as they are now, in as many words as before, and leaves the words of the others as they were.
#[test]
fn a_resized_task_of_an_opened_odg_is_saved_into_it() {
    let dir = Dir::new();
    let mut s = pinned();
    let ids = drop_tasks(&mut s, 3);
    save_as(&mut s, &dir, "tasks.odg");
    let before = content(&dir, "tasks.odg");
    let items = attributes(&before, "as-master");
    // The drawing that was saved and goes on, and the file opened.
    let copy = dir.write("copy.odg", &dir.read("tasks.odg"));
    for (mut s, name) in [(s, "tasks.odg"), (opened(&copy), "copy.odg")] {
        run(&mut s, "shape.resize", json!({ "page": 1, "id": ids[1], "x": 2.0, "y": 0.5, "width": 1.75, "height": 1.25 }));
        let shown = render(&s);
        let said = run(&mut s, "file.save", json!({}));
        assert_eq!((&said["edited"], &said["checked"]["classes"]), (&json!(true), &json!([])), "{said}");
        let after = content(&dir, name);
        let now = attributes(&after, "as-master");
        assert_eq!(now.len(), items.len(), "every outline that was a master's is one still");
        let same = now.iter().zip(&items).filter(|(now, was)| now == was).count();
        assert!(same * 3 >= items.len() * 2 && same < items.len(), "{same} items of {} are as they were", items.len());
        let again = opened(&dir.path(name));
        for (shape, read) in shapes(doc(&s)).iter().zip(shapes(doc(&again))) {
            assert_eq!(values(doc(&s), shape.id), values(doc(&again), read.id), "the outline of shape {}", shape.id);
        }
        assert_same_picture(&again, &shown, "the drawing opened");
    }
}

/// An edit of the master in an opened file is saved with the outlines it gave the Tasks.
#[test]
fn an_edited_master_of_an_opened_odg_is_saved_with_what_its_tasks_show() {
    let dir = Dir::new();
    let mut s = pinned();
    drop_tasks(&mut s, 2);
    save_as(&mut s, &dir, "tasks.odg");
    let mut s = opened(&dir.path("tasks.odg"));
    let master = doc(&s).masters.iter().next().unwrap().clone();
    let (of, cell) = formula_cell(master.shapes.get(0).unwrap().children.iter().map(|member| &**member));
    run(&mut s, "sheet.set_cell", json!({ "master": master.id, "id": of, "cell": cell, "formula": "Width*0.3125" }));
    let shown = render(&s);
    run(&mut s, "file.save", json!({}));
    let again = opened(&dir.path("tasks.odg"));
    for (shape, read) in shapes(doc(&s)).iter().zip(shapes(doc(&again))) {
        assert_eq!(values(doc(&s), shape.id), values(doc(&again), read.id), "the outline of shape {}", shape.id);
    }
    assert_same_picture(&again, &shown, "the drawing opened");
}

/// An icon whose one outline draws many parts, each of which a read of the path alone makes an outline of: an edit of its colour, and one of its size, are saved into the file with the one outline.
#[test]
fn an_outline_of_many_parts_is_one_outline_after_a_save_into_the_file() {
    for (command, params) in
        [("shape.format", json!({ "fill": "#123456" })), ("shape.resize", json!({ "x": 2.0, "y": 2.0, "width": 3.0, "height": 1.0 }))]
    {
        let dir = Dir::new();
        let mut s = pinned();
        let id = id_of(&run(
            &mut s,
            "shape.drop",
            json!({ "master": "icons-holidays.acorn", "stencil": "icons-holidays", "page": 1, "x": 3.0, "y": 3.0 }),
        ));
        save_as(&mut s, &dir, "a.odg");
        assert!(!attributes(&content(&dir, "a.odg"), "as-master").is_empty(), "the outline is the master's");
        for mut s in [s, opened(&dir.write("b.odg", &dir.read("a.odg")))] {
            let mut params = params.clone();
            params["page"] = json!(1);
            params[if command == "shape.format" { "ids" } else { "id" }] = if command == "shape.format" { json!([id]) } else { json!(id) };
            run(&mut s, command, params);
            let shown = render(&s);
            let said = run(&mut s, "file.save", json!({}));
            assert_eq!((&said["checked"]["done"], &said["checked"]["classes"]), (&json!(true), &json!([])), "{command}: {said}");
            let path = s.path().unwrap().to_str().unwrap().to_owned();
            let again = opened(&path);
            for (shape, read) in shapes(doc(&s)).iter().zip(shapes(doc(&again))) {
                assert_eq!(effective(doc(&s), shape.id).len(), effective(doc(&again), read.id).len(), "{command}: the rows of shape {}", shape.id);
            }
            assert_same_picture(&again, &shown, command);
        }
    }
}

/// The drawing of an opened `.odg` that is kept as a `.diacraft` file is saved as an `.odg` again with the same words for its outlines.
#[test]
fn tasks_of_an_odg_kept_as_a_diacraft_file_are_saved_as_odg_again() {
    let dir = Dir::new();
    let mut s = opened(&dir.write("a.vsdx", &bare_instance()));
    drop_tasks(&mut s, 2);
    save_as(&mut s, &dir, "a.odg");
    let mut s = opened(&dir.path("a.odg"));
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.diacraft") }));
    let mut s = opened(&dir.path("b.diacraft"));
    save_as(&mut s, &dir, "c.odg");
    let (first, second) = (content(&dir, "a.odg"), content(&dir, "c.odg"));
    assert_eq!(attributes(&first, "as-master"), attributes(&second, "as-master"));
    assert_same_drawing(doc(&s), doc(&opened(&dir.path("c.odg"))), None);
}

#[cfg(target_os = "linux")]
pub(crate) mod in_a_child {
    //! Drawings of more Tasks, each in a process of its own under an address-space limit: a process out of memory aborts, and the parent fails.

    use std::process::Command;
    use std::time::Instant;

    use diacraft_engine::test_support::odg_saves::take_last;
    use diacraft_testkit::fixtures::BpmnPage;
    use serde_json::json;

    use super::{
        Dir, MOST_TASKS, are_saved_and_opened, assert_same_drawing, assert_same_outlines, check, content, doc, drop_tasks, members, opened, pinned,
        run, save_as,
    };

    /// How many Tasks the child draws.
    pub(crate) const COUNT: &str = "ODG_MANY_TASKS";

    /// Set where the child drops each Task by itself, as a person does, which takes minutes for many: else it draws blocks of Tasks, with the flows between them.
    const DROPPED: &str = "ODG_MANY_TASKS_DROPPED";

    pub(crate) fn peak_kib() -> u64 {
        let text = std::fs::read_to_string("/proc/self/status").unwrap();
        text.lines().find_map(|line| line.strip_prefix("VmHWM:")?.split_whitespace().next()?.parse().ok()).unwrap()
    }

    /// The child: what a save and an open of the drawing take is printed. It runs alone, by the parent's hand.
    #[test]
    #[ignore = "a child process of the tests of this module"]
    fn child() {
        let Some(count) = std::env::var(COUNT).ok().and_then(|text| text.parse().ok()) else { return };
        let dir = Dir::new();
        let from = Instant::now();
        let mut s = if std::env::var_os(DROPPED).is_some() {
            let mut s = pinned();
            drop_tasks(&mut s, count);
            s
        } else {
            BpmnPage::of(count as usize).session
        };
        let (drawn, made, from) = (from.elapsed().as_secs_f64(), peak_kib(), Instant::now());
        save_as(&mut s, &dir, "tasks.odg");
        let (saved, after_save) = (from.elapsed(), peak_kib());
        let size = content(&dir, "tasks.odg").len();
        drop(s);
        let from = Instant::now();
        let tasks = doc(&opened(&dir.path("tasks.odg"))).pages.get(0).unwrap().shapes.iter().filter(|shape| members(shape) == 11).count();
        println!(
            "\nRESULT {count} Tasks: drawn in {drawn:.1} s, {made} KiB, saved in {:.1} s, {after_save} KiB, content.xml {size} bytes, {tasks} opened in {:.1} s, {} KiB",
            saved.as_secs_f64(),
            from.elapsed().as_secs_f64(),
            peak_kib()
        );
    }

    /// The child: a page of Tasks with their flows is saved and opened, a Task in the middle of it is moved, and the drawing is saved into its file, which opens as that drawing.
    #[test]
    #[ignore = "a child process of the test of the largest page"]
    fn there_and_back() {
        let Some(count) = std::env::var(COUNT).ok().and_then(|text| text.parse().ok()) else { return };
        let dir = Dir::new();
        let mut made = BpmnPage::of(count);
        let task = made.tasks[made.middle()];
        save_as(&mut made.session, &dir, "tasks.odg");
        let mut s = opened(&dir.path("tasks.odg"));
        assert_same_drawing(doc(&made.session), doc(&s), None);
        drop(made);
        run(&mut s, "shape.move", json!({ "page": 1, "ids": [task], "dx": 0.25, "dy": 0.25 }));
        let said = run(&mut s, "file.save", json!({}));
        assert_eq!((&said["edited"], &said["checked"]["done"], &said["checked"]["classes"]), (&json!(true), &json!(true), &json!([])), "{said}");
        let measured = take_last().iter().find(|taken| taken.what == "writes made to measure the outlines").map(|taken| taken.used);
        assert_eq!(measured, Some(0), "the file is written once");
        let again = opened(&dir.path("tasks.odg"));
        // The flows of the moved Task took another route, and the session holds the markup that the file had of them before: that alone is another.
        let of_the_task = |connect: &&diacraft_doc::Connect| connect.to_sheet == task;
        let flows =
            doc(&s).pages.get(0).unwrap().connects.iter().filter(of_the_task).map(|connect| format!("Page(1), shape {} ", connect.from_sheet));
        let (flows, held) = (flows.collect::<Vec<_>>(), "a held value of the shape did not come back");
        let mut differs = check::explain(doc(&s), doc(&again));
        differs.retain(|said| !(said.ends_with(held) && flows.iter().any(|flow| said.starts_with(flow))));
        assert_eq!((differs, flows.len()), (Vec::new(), 2));
        assert_same_outlines(doc(&s), doc(&again), None);
        let tasks = doc(&again).pages.get(0).unwrap().shapes.iter().filter(|shape| members(shape) == 11).count();
        println!("\nRESULT {count} Tasks: {tasks} opened, {} KiB", peak_kib());
    }

    /// Runs the test `child` for `count` Tasks in a process of its own that may take `limit_kib`. → what it printed.
    pub(crate) fn run_child(child: &str, count: u32, limit_kib: u64) -> String {
        let script = format!("ulimit -v {limit_kib} && exec \"$0\" --exact {child} --ignored --nocapture --test-threads=1");
        let exe = std::env::current_exe().unwrap();
        let out = Command::new("/bin/sh").arg("-c").arg(script).arg(exe).env(COUNT, count.to_string()).output().unwrap();
        let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned());
        assert!(out.status.success(), "{count} Tasks in {limit_kib} KiB ended with {:?}: {stdout} {stderr}", out.status);
        stdout.lines().find(|line| line.starts_with("RESULT")).unwrap_or_else(|| panic!("no result: {stdout}")).to_owned()
    }

    #[test]
    fn seventeen_hundred_tasks_are_saved_as_odg_in_the_memory_of_a_small_machine() {
        let said = run_child("io::formats::odgfile::odg_many_tasks::in_a_child::child", 1_700, 3_000_000);
        assert!(said.contains(" 1700 opened "), "{said}");
        eprintln!("{said}");
    }

    /// Each Task of 1,700 as it was.
    #[test]
    #[ignore = "every shape of 1,700 Tasks is compared: longer than the suite allows"]
    fn seventeen_hundred_tasks_are_the_same_when_opened() {
        are_saved_and_opened(1_700);
    }

    #[test]
    #[ignore = "5,000 Tasks are saved twice, opened twice and compared twice: longer than the suite allows"]
    fn as_many_tasks_as_a_file_holds_there_and_back() {
        let said = run_child("io::formats::odgfile::odg_many_tasks::in_a_child::there_and_back", MOST_TASKS, 3_000_000);
        assert!(said.contains(&format!(" {MOST_TASKS} opened")), "{said}");
        eprintln!("{said}");
    }
}
