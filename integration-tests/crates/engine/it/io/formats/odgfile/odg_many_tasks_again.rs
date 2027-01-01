//! **Tasks of an opened `.odg` are edited and saved into it** (item 8): the file stays as small as a first save makes it, and says of each Task, and of its master, what the session shows.

use std::collections::{BTreeMap, HashMap};

use diacraft_doc::{Document, Shape};
use diacraft_engine::{Session, check};
use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape_with};
use serde_json::{Value, json};

use crate::draw::group::group_geometry::{assert_same_picture, render, values};
use crate::draw::shapes::edit::doc;
use crate::io::formats::odgfile::odg_from_vsdx::{cells, page, root_style};
use crate::io::formats::odgfile::odg_many_tasks::{
    assert_same_outlines, attributes, bare_instance, content, drop_tasks, formula_cell, members, save_as, shapes,
};
use crate::run;
use crate::support::native_common::{Dir, opened, pinned};

/// An edit of the Task with this `ID`.
type Edit = fn(&mut Session, u32);

/// `count` Tasks saved as `tasks.odg` and opened, with the `ID` of each.
fn opened_tasks(dir: &Dir, count: u32) -> (Session, Vec<u32>) {
    let mut s = pinned();
    let ids = drop_tasks(&mut s, count);
    save_as(&mut s, dir, "tasks.odg");
    (opened(&dir.path("tasks.odg")), ids)
}

/// Saves the drawing into its file: an edit, whose check read the file and found nothing.
#[track_caller]
fn save(s: &mut Session) -> Value {
    let said = run(s, "file.save", json!({}));
    assert_eq!((&said["edited"], &said["checked"]["done"], &said["checked"]["classes"]), (&json!(true), &json!(true), &json!([])), "{said}");
    said
}

/// The file opens as the drawing that was saved, and a second save of it is no edit. `was` is the content of the file as the drawing was opened from it, and `edited` the shape and the number of an outline
/// whose formulas a person wrote, which the file writes out.
#[track_caller]
fn assert_is_in_the_file(s: &mut Session, dir: &Dir, was: &str, edited: Option<(u32, u32)>) {
    let again = assert_opens_as_saved(s, dir, "tasks.odg", was);
    assert_same_outlines(doc(s), doc(&again), edited);
}

/// Nothing differs between the drawing and the file that was saved from it, in what the check of a save compares and in the picture, and a second save is no edit. → the file opened.
#[track_caller]
fn assert_opens_as_saved(s: &mut Session, dir: &Dir, name: &str, was: &str) -> Session {
    let shown = render(s);
    let again = opened(&dir.path(name));
    assert_eq!(differences(doc(s), doc(&again), (was, &content(dir, name))), Vec::<String>::new());
    assert_same_picture(&again, &shown, "the drawing opened");
    assert_eq!(run(s, "file.save", json!({}))["edited"], json!(false), "the same drawing saved again");
    again
}

/// What differs between the drawing `made` and its file, but for the elements of the shapes that the saves into it drew anew: the drawing holds those as the file, whose content was `was`, had them when it was
/// opened, and the check of a save asks for none of them.
fn differences(made: &Document, read: &Document, (was, now): (&str, &str)) -> Vec<String> {
    const WRITTEN_AGAIN: &str = "the shape's kept markup: attributes [], elements [] (or an element of the same name that differs)";
    let (was, now) = (drawn(was), drawn(now));
    let anew: Vec<String> = now.iter().filter(|(id, element)| was.get(id) != Some(element)).map(|(id, _)| format!(", shape {id} ")).collect();
    let is_anew = |line: &String| line.ends_with(WRITTEN_AGAIN) && anew.iter().any(|shape| line.contains(shape));
    check::explain(made, read).into_iter().filter(|line| !is_anew(line)).collect()
}

/// The elements that draw the custom shapes, by the `ID` in the style of each.
fn drawn(content: &str) -> BTreeMap<u32, &str> {
    fn value<'a>(text: &'a str, name: &str) -> Option<&'a str> {
        text.split_once(&format!("{name}=\""))?.1.split_once('"').map(|(value, _)| value)
    }
    let ids: HashMap<&str, u32> = styles(content).into_iter().filter_map(|(id, style)| Some((value(style, "style:name")?, id))).collect();
    let of = |shape: &str| -> Option<u32> { ids.get(value(shape, "draw:style-name")?).copied() };
    let shapes = content.split("<draw:custom-shape ").skip(1).filter_map(|rest| rest.split_once("</draw:custom-shape>").map(|(shape, _)| shape));
    shapes.filter_map(|shape| Some((of(shape)?, shape.split_once("<draw:enhanced-geometry ")?.1))).collect()
}

/// The styles of the shapes, by the `ID` in each.
fn styles(content: &str) -> BTreeMap<u32, &str> {
    let of = |style: &str| -> Option<u32> { style.split_once(" diacraft:id=\"")?.1.split_once('"')?.0.parse().ok() };
    let styles = content.split("<style:style ").skip(1).map(|rest| rest.split_once("</style:style>").map_or(rest, |(own, _)| own));
    styles.filter_map(|style| Some((of(style)?, style))).collect()
}

/// The drawn paths of the shapes, in their order.
fn paths(content: &str) -> Vec<&str> {
    content.split(" draw:enhanced-path=\"").skip(1).filter_map(|rest| rest.split_once('"').map(|(path, _)| path)).collect()
}

/// How many outlines are written out whole.
fn written_out(content: &str) -> usize {
    content.matches(" diacraft:s-Geometry-").count()
}

/// The shape `id` and every shape in it, by their `ID`s.
fn family(d: &Document, id: u32) -> Vec<u32> {
    let all = shapes(d);
    let at = all.iter().position(|shape| shape.id == id).unwrap();
    all.iter().skip(at).take(1 + members(all[at])).map(|shape| shape.id).collect()
}

fn show_a_mark(s: &mut Session, id: u32) {
    run(s, "sheet.set_cell", json!({ "page": 1, "id": id, "cell": "Prop.BpmnTaskType.Value", "formula": "\"Service\"" }));
}

fn resize(s: &mut Session, id: u32) {
    run(s, "shape.resize", json!({ "page": 1, "id": id, "x": 2.0, "y": 0.5, "width": 1.75, "height": 1.25 }));
}

/// Gives a cell of an outline of the Task a formula of its own.
fn edit_an_outline(s: &mut Session, id: u32) {
    let (member, cell) = outline_cell(doc(s), id);
    run(s, "sheet.set_cell", json!({ "page": 1, "id": member, "cell": cell, "formula": "Width*0.3125" }));
}

/// A cell of an outline of the Task `id`, and the member that has it.
fn outline_cell(d: &Document, id: u32) -> (u32, String) {
    formula_cell(shapes(d).into_iter().skip_while(|shape| shape.id != id))
}

/// The number of the outline that a cell such as `Geometry1.X2` is of.
fn outline_of(cell: &str) -> u32 {
    cell.trim_start_matches("Geometry").split_once('.').unwrap().0.parse::<u32>().unwrap() - 1
}

/// The formula that a cell such as `Geometry1.X2` of the shape has.
fn formula_of(shape: &Shape, cell: &str) -> String {
    let row = cell.split_once(".X").unwrap().1.parse::<u32>().unwrap();
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry" && s.ix == Some(outline_of(cell))).unwrap();
    let held = section.rows.iter().find(|held| held.ix == Some(row)).unwrap();
    held.cells.get("X").unwrap().formula.text().unwrap().to_owned()
}

/// The stamps of the masters' outlines in the items.
fn stamps(content: &str) -> Vec<&str> {
    attributes(content, "as-master").into_iter().map(|item| item.split(' ').nth(1).unwrap()).collect()
}

#[test]
fn a_move_of_one_task_leaves_every_other_style_byte_for_byte() {
    let dir = Dir::new();
    let (mut s, ids) = opened_tasks(&dir, 4);
    let before = content(&dir, "tasks.odg");
    let moved = family(doc(&s), ids[1]);
    run(&mut s, "shape.move", json!({ "page": 1, "ids": [ids[1]], "dx": 0.5, "dy": 0.25 }));
    save(&mut s);
    let after = content(&dir, "tasks.odg");
    let (was, now) = (styles(&before), styles(&after));
    assert_eq!(was.keys().collect::<Vec<_>>(), now.keys().collect::<Vec<_>>());
    for (id, style) in was.iter().filter(|(id, _)| !moved.contains(id)) {
        assert_eq!(&now[id], style, "the style of shape {id}");
    }
    assert!(attributes(&before, "as-master").len() >= 40, "the members' outlines are the master's");
    assert_eq!(attributes(&after, "as-master"), attributes(&before, "as-master"));
    assert_eq!((written_out(&after), paths(&after)), (written_out(&before), paths(&before)));
    assert_is_in_the_file(&mut s, &dir, &before, None);
}

/// The type of a Task shows a mark, which draws another path: the file has the paths and the words that a first save of the same drawing has.
#[test]
fn a_mark_shown_after_opening_is_in_the_file() {
    let dir = Dir::new();
    let (mut s, ids) = opened_tasks(&dir, 3);
    let before = content(&dir, "tasks.odg");
    show_a_mark(&mut s, ids[1]);
    save(&mut s);
    let after = content(&dir, "tasks.odg");
    let mut new = pinned();
    assert_eq!(drop_tasks(&mut new, 3), ids);
    show_a_mark(&mut new, ids[1]);
    save_as(&mut new, &dir, "new.odg");
    let first = content(&dir, "new.odg");
    assert_ne!(paths(&after), paths(&before), "a mark is shown");
    assert_eq!(paths(&after), paths(&first));
    assert_eq!(attributes(&after, "as-master"), attributes(&first, "as-master"));
    assert_eq!(written_out(&after), written_out(&first));
    assert_is_in_the_file(&mut s, &dir, &before, None);
}

#[test]
fn a_resized_task_is_in_the_file() {
    let dir = Dir::new();
    let (mut s, ids) = opened_tasks(&dir, 3);
    let before = content(&dir, "tasks.odg");
    resize(&mut s, ids[1]);
    save(&mut s);
    let after = content(&dir, "tasks.odg");
    let (was, now) = (attributes(&before, "as-master"), attributes(&after, "as-master"));
    assert_eq!((now.len(), written_out(&after)), (was.len(), written_out(&before)));
    let anew = was.iter().zip(&now).filter(|(was, now)| was != now).count();
    assert!(anew > 0 && anew * 3 <= was.len(), "{anew} of {} are said anew", was.len());
    assert_eq!(stamps(&after), stamps(&before));
    assert_is_in_the_file(&mut s, &dir, &before, None);
}

/// A formula of the master that comes to the same points moves nothing that is drawn, and is in the file for every Task all the same: a Task whose words held the stamp of the master as it was would open
/// with plain numbers, and follow its master no more. One that moves a point draws each Task anew.
#[test]
fn an_edit_of_the_master_writes_the_item_of_every_task_again() {
    let dir = Dir::new();
    let (mut s, _) = opened_tasks(&dir, 3);
    let before = content(&dir, "tasks.odg");
    let master = doc(&s).masters.iter().next().unwrap().clone();
    let (of, cell) = formula_cell(master.shapes.get(0).unwrap().children.iter().map(|member| &**member));
    let held = master.shapes.get(0).unwrap().children.iter().find(|member| member.id == of).unwrap();
    let same = format!("({})*1", formula_of(held, &cell));
    for (formula, moves) in [(same.as_str(), false), ("Width*0.3125", true)] {
        let was = content(&dir, "tasks.odg");
        run(&mut s, "sheet.set_cell", json!({ "master": master.id, "id": of, "cell": cell, "formula": formula }));
        save(&mut s);
        let after = content(&dir, "tasks.odg");
        assert_eq!((attributes(&after, "as-master").len(), written_out(&after)), (attributes(&before, "as-master").len(), written_out(&before)));
        let stamped = stamps(&was).iter().zip(stamps(&after)).filter(|(was, now)| **was != *now).count();
        assert_eq!(stamped, 3, "{formula}: the member of each Task that stands for the shape edited");
        assert_eq!(paths(&after) != paths(&was), moves, "{formula}");
        assert_is_in_the_file(&mut s, &dir, &before, None);
        let again = opened(&dir.path("tasks.odg"));
        let held = doc(&again).masters.iter().next().unwrap().shapes.get(0).unwrap().children.iter().find(|member| member.id == of).unwrap().clone();
        assert_eq!(formula_of(&held, &cell), formula);
        for member in shapes(doc(&again)).iter().filter(|shape| shape.master_shape == Some(of)) {
            assert_eq!(formula_of(member, &cell), "Inh", "shape {} follows its master", member.id);
        }
    }
}

/// An outline that a person edits is written out in the save that follows, stays so in the next, and is all that is.
#[test]
fn a_task_edited_twice_with_a_save_between() {
    let dir = Dir::new();
    let mut s = pinned();
    let ids = drop_tasks(&mut s, 2);
    save_as(&mut s, &dir, "tasks.odg");
    let before = written_out(&content(&dir, "tasks.odg"));
    let (member, cell) = outline_cell(doc(&s), ids[0]);
    edit_an_outline(&mut s, ids[0]);
    save(&mut s);
    assert_eq!(written_out(&content(&dir, "tasks.odg")), before + 1);
    resize(&mut s, ids[0]);
    show_a_mark(&mut s, ids[1]);
    save(&mut s);
    let after = content(&dir, "tasks.odg");
    assert_eq!(written_out(&after), before + 1);
    let edited: Vec<&str> =
        attributes(&after, &format!("s-Geometry-{}", outline_of(&cell))).into_iter().filter(|own| own.contains("Width*0.3125")).collect();
    assert_eq!(edited.len(), 1);
    assert_is_in_the_file(&mut s, &dir, &after, Some((member, outline_of(&cell))));
}

/// The words of the file follow the drawing and not the file: an edit that is saved and undone leaves them as they were.
#[test]
fn undo_after_a_save_and_save() {
    let edits: [(&str, Edit); 3] = [("an outline", edit_an_outline), ("the size", resize), ("a mark", show_a_mark)];
    for (what, edit) in edits {
        let dir = Dir::new();
        let (mut s, ids) = opened_tasks(&dir, 2);
        let before = content(&dir, "tasks.odg");
        edit(&mut s, ids[0]);
        save(&mut s);
        assert_ne!(attributes(&content(&dir, "tasks.odg"), "as-master"), attributes(&before, "as-master"), "{what}");
        run(&mut s, "edit.undo", json!({}));
        save(&mut s);
        let after = content(&dir, "tasks.odg");
        assert_eq!(attributes(&after, "as-master"), attributes(&before, "as-master"), "{what}");
        assert_eq!((written_out(&after), paths(&after)), (written_out(&before), paths(&before)), "{what}");
        assert_is_in_the_file(&mut s, &dir, &before, None);
    }
}

/// A copy in the opened drawing is a new shape, with words of its own. A Task that is deleted takes its words along, and an undo after the save brings them back.
#[test]
fn a_copy_has_items_of_its_own_and_a_deleted_task_none_until_it_is_back() {
    let dir = Dir::new();
    let (mut s, ids) = opened_tasks(&dir, 2);
    let before = content(&dir, "tasks.odg");
    let (all, whole) = (attributes(&before, "as-master").len(), written_out(&before));
    run(&mut s, "shape.duplicate", json!({ "ids": [ids[0]] }));
    save(&mut s);
    let copied = content(&dir, "tasks.odg");
    assert_eq!((attributes(&copied, "as-master").len(), written_out(&copied)), (all / 2 * 3, whole / 2 * 3));
    assert_is_in_the_file(&mut s, &dir, &before, None);
    run(&mut s, "shape.delete", json!({ "ids": [ids[1]] }));
    save(&mut s);
    let without = content(&dir, "tasks.odg");
    assert_eq!((attributes(&without, "as-master").len(), written_out(&without)), (all, whole));
    assert_is_in_the_file(&mut s, &dir, &before, None);
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    let back = content(&dir, "tasks.odg");
    assert_eq!((attributes(&back, "as-master").len(), written_out(&back)), (all / 2 * 3, whole / 2 * 3));
    assert_is_in_the_file(&mut s, &dir, &before, None);
}

/// A drawing of an instance of a group whose member shows its second outline when the data of the group says so. The instance holds no outline, and no value of one.
fn instance_with_a_hidden_mark() -> Vec<u8> {
    let frame = |x: f64| {
        cells(&[
            ("PinX", x, ""),
            ("PinY", 0.5, ""),
            ("Width", 1.0, ""),
            ("Height", 1.0, ""),
            ("LocPinX", 0.5, "Width*0.5"),
            ("LocPinY", 0.5, "Height*0.5"),
        ])
    };
    let outline = |ix: u32, flags: &str, size: f64| {
        let rows: String = [("MoveTo", 0.0, 0.0), ("LineTo", 1.0, 0.0), ("LineTo", 0.75, 1.0), ("LineTo", 0.0, 0.0)]
            .iter()
            .enumerate()
            .map(|(at, (kind, x, y))| {
                let (x, y) = (x * size, y * size);
                format!(r#"<Row T="{kind}" IX="{}">{}</Row>"#, at + 1, cells(&[("X", x, &format!("Width*{x}")), ("Y", y, &format!("Height*{y}"))]))
            })
            .collect();
        format!(r#"<Section N="Geometry" IX="{ix}">{flags}{rows}</Section>"#)
    };
    let hidden = r#"<Cell N="NoShow" V="1" F="NOT(Sheet.5!Prop.Kind=1)"/>"#;
    let member = shape_with(6, r#" Type="Shape""#, &format!("{}{}{}", frame(0.5), outline(0, "", 1.0), outline(1, hidden, 0.5)));
    let data = r#"<Section N="Property"><Row N="Kind"><Cell N="Value" V="0"/><Cell N="Label" V="Kind"/><Cell N="Type" V="2"/></Row></Section>"#;
    let master = shape_with(5, r#" Type="Group""#, &format!("{}{data}<Shapes>{member}</Shapes>", frame(0.5)));
    let instance = shape_with(
        1,
        r#" Type="Group" Master="1""#,
        &format!(r#"{}<Shapes>{}</Shapes>"#, cells(&[("PinX", 4.0, ""), ("PinY", 6.0, "")]), shape_with(2, r#" Type="Shape" MasterShape="6""#, "")),
    );
    VsdxBuilder::new().styles(&root_style("")).master(MasterSpec::new(1, "Made").shapes(&master)).page(page("", &instance)).build()
}

/// A mark is shown on an instance that holds nothing of its outlines: the program gives it the value that shows the mark, in an outline that has no row of the master's. That one is the shape's own (item 1)
/// and is written out, and of the other the file still says that the shape holds none. The file has what a first save of the same drawing writes.
#[test]
fn a_mark_of_an_instance_that_holds_no_outline_is_drawn_in_the_file() {
    let dir = Dir::new();
    let show = |s: &mut Session| run(s, "sheet.set_cell", json!({ "page": 1, "id": 1, "cell": "Prop.Kind.Value", "formula": "1" }));
    let mut new = opened(&dir.write("a.vsdx", &instance_with_a_hidden_mark()));
    save_as(&mut new, &dir, "b.odg");
    let before = content(&dir, "b.odg");
    show(&mut new);
    let mut first = opened(&dir.path("a.vsdx"));
    show(&mut first);
    save_as(&mut first, &dir, "c.odg");
    let of_a_first_save = content(&dir, "c.odg");
    let mut s = opened(&dir.path("b.odg"));
    show(&mut s);
    save(&mut s);
    let after = content(&dir, "b.odg");
    assert_ne!(paths(&of_a_first_save), paths(&before), "the mark is shown");
    assert_eq!(paths(&after), paths(&of_a_first_save));
    assert_eq!(attributes(&after, "as-master"), attributes(&of_a_first_save, "as-master"));
    assert_eq!((written_out(&after), written_out(&of_a_first_save)), (1, 1));
    let left = |content: &str| attributes(content, "as-master").iter().map(|item| item.split_once(" i.").unwrap().1.to_owned()).collect::<Vec<_>>();
    assert_eq!((left(&before), left(&after)), (vec!["0 i.1".to_owned()], vec!["0".to_owned()]));
    assert_opens_as_saved(&mut s, &dir, "b.odg", &before);
}

/// A person types a formula over one cell of an outline that the instance leaves to its master. The file has the whole outline, and once the edit is undone the words again.
#[test]
fn an_edit_of_one_cell_of_an_outline_that_the_shape_does_not_hold() {
    let dir = Dir::new();
    let mut s = opened(&dir.write("a.vsdx", &bare_instance()));
    save_as(&mut s, &dir, "b.odg");
    let before = content(&dir, "b.odg");
    let mut s = opened(&dir.path("b.odg"));
    run(&mut s, "sheet.set_cell", json!({ "page": 1, "id": 1, "cell": "Geometry1.X2", "formula": "Width*0.5" }));
    let shown = render(&s);
    save(&mut s);
    let after = content(&dir, "b.odg");
    assert_eq!((attributes(&after, "as-master").len(), written_out(&after)), (0, 1));
    let again = opened(&dir.path("b.odg"));
    assert_eq!(values(doc(&again), 1), values(doc(&s), 1));
    assert_same_picture(&again, &shown, "the drawing opened");
    assert_eq!(run(&mut s, "file.save", json!({}))["edited"], json!(false));
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    let back = content(&dir, "b.odg");
    assert_eq!((attributes(&back, "as-master"), written_out(&back)), (attributes(&before, "as-master"), 0));
    assert_opens_as_saved(&mut s, &dir, "b.odg", &before);
}

#[cfg(target_os = "linux")]
mod in_a_child {
    //! The same for a page of many Tasks, in a process of its own under an address-space limit.

    use std::time::Instant;

    use diacraft_testkit::fixtures::BpmnPage;
    use serde_json::json;

    use super::{Dir, attributes, content, doc, members, opened, run, save, save_as, written_out};
    use crate::io::formats::odgfile::odg_many_tasks::in_a_child::{COUNT, peak_kib, run_child};

    /// The child: a page of Tasks is saved and opened, one Task is moved, and the drawing is saved into its file and opened again. What that takes is printed.
    #[test]
    #[ignore = "a child process of the test below"]
    fn child() {
        let Some(count) = std::env::var(COUNT).ok().and_then(|text| text.parse::<usize>().ok()) else { return };
        let dir = Dir::new();
        let mut s = BpmnPage::of(count).session;
        save_as(&mut s, &dir, "tasks.odg");
        drop(s);
        let before = content(&dir, "tasks.odg");
        let (mut s, from) = (opened(&dir.path("tasks.odg")), Instant::now());
        let task = doc(&s).pages.get(0).unwrap().shapes.iter().find(|shape| members(shape) == 11).unwrap().id;
        run(&mut s, "shape.move", json!({ "page": 1, "ids": [task], "dx": 0.25, "dy": 0.25 }));
        let done = save(&mut s)["checked"]["done"].clone();
        let took = from.elapsed().as_secs_f64();
        drop(s);
        let after = content(&dir, "tasks.odg");
        assert_eq!(attributes(&after, "as-master"), attributes(&before, "as-master"));
        assert_eq!(written_out(&after), written_out(&before));
        let tasks = doc(&opened(&dir.path("tasks.odg"))).pages.get(0).unwrap().shapes.iter().filter(|shape| members(shape) == 11).count();
        println!(
            "\nRESULT {count} Tasks: one moved and saved in {took:.1} s, checked {done}, {} bytes, {tasks} opened, {} KiB",
            after.len(),
            peak_kib()
        );
    }

    /// The check that reads the file after the save is made too, in the same memory.
    #[test]
    #[ignore = "1,700 Tasks are saved twice and opened twice: longer than the suite allows"]
    fn one_of_seventeen_hundred_tasks_is_moved_and_saved_in_the_memory_of_a_small_machine() {
        let said = run_child("io::formats::odgfile::odg_many_tasks_again::in_a_child::child", 1_700, 3_000_000);
        assert!(said.contains("checked true") && said.contains(" 1700 opened"), "{said}");
        eprintln!("{said}");
    }
}
