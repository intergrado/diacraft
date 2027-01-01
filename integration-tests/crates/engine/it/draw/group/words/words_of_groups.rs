//! **Words given to a group stand where its typing goes** (of `docs/commands/text.md`): a command that names a group that sends typing to a member writes that member, in every
//! group master of the catalogue, so that no shape holds two places for its words. A drawing of an earlier version can hold them on the group; it keeps them while the member shows none.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, ShapeType, SheetRef, TextPart};
use diacraft_engine::draw::typing_target;
use diacraft_engine::stencil::all_masters;
use diacraft_engine::{Session, schedule::seams::follows_another};
use diacraft_testkit_base::parts::Part;
use serde_json::{Value, json};

use crate::draw::connect::connectors::connect_walkglue::page_xml;
use crate::draw::shapes::edit::{doc, id_of};
use crate::io::disk::vsdx_words::vsdx_string_units::rewritten;
use crate::stencil::model::figure_scale::{drop_on, page_at};
use crate::stencil::store::stencil_open::Dir;
use crate::{blank_session, check_session, run};

// ---- every group master of the catalogue -------------------------------------------------------------------------------------------------------

/// The masters dropped in each drawing: the group masters among them are read in one saved file.
const PER_DRAWING: usize = 60;

/// The characters the shape `id` of the first page holds itself, its fields' results in place.
fn own_words(d: &Document, id: u32) -> String {
    let page = d.pages.get(0).unwrap().id;
    let at = d.find_shape(Owner::Page(page), id).unwrap();
    let parts = d.shape(&at).and_then(|shape| shape.text.as_ref()).map(|text| text.parts.clone()).unwrap_or_default();
    parts
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(chars) => Some(&**chars),
            TextPart::Fld { text, .. } => Some(&**text),
            _ => None,
        })
        .collect()
}

/// Whether the group `id` of the first page sends typing to a member by its cells.
fn sends_typing_away(d: &Document, id: u32) -> bool {
    let page = d.pages.get(0).unwrap().id;
    let at = d.find_shape(Owner::Page(page), id).unwrap();
    if d.shape(&at).is_none_or(|shape| shape.kind != ShapeType::Group) {
        return false;
    }
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct("IsTextEditTarget"));
    found.and_then(|cell| cell.value.cell.and_then(|c| c.value.as_ref().map(|v| v.text().to_owned()))).is_some_and(|v| v == "0")
}

/// Whether nothing of the words of the shape `id` of the first page is drawn: its `HideText`.
fn is_hidden(d: &Document, id: u32) -> bool {
    let page = d.pages.get(0).unwrap().id;
    let at = d.find_shape(Owner::Page(page), id).unwrap();
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct("HideText"));
    found.and_then(|cell| cell.value.cell.and_then(|c| c.value.as_ref().and_then(diacraft_doc::Value::number))).is_some_and(|v| v != 0.0)
}

/// The words the shape `id` holds that are drawn.
fn seen_words(d: &Document, id: u32) -> String {
    if is_hidden(d, id) { String::new() } else { own_words(d, id) }
}

/// Every group of the first page that sends typing to a member holds no words of its own.
fn assert_no_group_holds_words(d: &Document, what: &str) -> usize {
    let mut groups = 0;
    let page = d.pages.get(0).unwrap();
    for shape in page.shapes.iter() {
        if sends_typing_away(d, shape.id) {
            groups += 1;
            assert_eq!(seen_words(d, shape.id), "", "{what}: shape {} sends typing to a member and holds words of its own", shape.id);
        }
    }
    groups
}

fn a_group_master_takes_the_words_of_set_text_where_its_typing_goes(part: Part) {
    // Every master: many become groups only as they are dropped.
    let masters: Vec<_> = all_masters().filter(|spec| !follows_another(spec.id)).collect();
    let chunks: Vec<_> = masters.chunks(PER_DRAWING).collect();
    let (mut met, mut locked) = (0, 0);
    let mut failed: Vec<String> = Vec::new();
    for chunk in part.of(chunks) {
        let dir = Dir::new();
        let mut s = page_at(1.0);
        let mut written: Vec<(&str, u32, u32, String)> = Vec::new();
        for spec in chunk {
            let page = doc(&s).pages.get(0).unwrap().id;
            let Ok(made) = s.execute("shape.drop", &json!({"master": spec.id, "page": page, "x": 4.0, "y": 4.0})) else { continue };
            let Some(id) = made["id"].as_u64().and_then(|id| u32::try_from(id).ok()) else { continue };
            if !sends_typing_away(doc(&s), id) {
                continue;
            }
            let holder = typing_target(doc(&s), page, id);
            let words = format!("set {} end", written.len() + locked);
            match s.execute("shape.set_text", &json!({"id": id, "page": page, "text": words})) {
                Ok(answer) => {
                    assert_eq!(answer["id"], id, "{}: the answer names the shape asked for", spec.id);
                    written.push((spec.id, id, holder, words));
                }
                Err(e) if e.to_string().contains("LockTextEdit") || e.to_string().contains("locked") => locked += 1,
                Err(e) => failed.push(format!("{}: {e}", spec.id)),
            }
        }
        if written.is_empty() {
            continue;
        }
        met += written.len();
        let path = dir.path("words.vsdx");
        run(&mut s, "file.save_as", json!({ "path": path }));
        let xml = page_xml(&path);
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        for (master, id, holder, words) in &written {
            // A member that is hidden takes no words, and the group keeps them.
            if holder == id {
                let hidden = member_of(doc(&s), *id);
                if !is_hidden(doc(&s), hidden) {
                    failed.push(format!("{master}: typing on the group went to the group"));
                }
                continue;
            }
            for (when, d) in [("in the model", doc(&s)), ("after opening", doc(&back))] {
                if !seen_words(d, *id).is_empty() || own_words(d, *holder) != *words {
                    failed.push(format!("{master} {when}: the group holds {:?}, the member {:?}", own_words(d, *id), own_words(d, *holder)));
                }
            }
            let times = xml.matches(words.as_str()).count();
            if times != 1 {
                failed.push(format!("{master}: {words:?} stands {times} times in the saved page"));
            }
        }
    }
    assert!(met >= 60, "the sweep covers the group masters whose typing goes to a member: {met}, {locked} of them locked");
    assert!(failed.is_empty(), "{} faults:\n{}", failed.len(), failed.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
}

diacraft_testkit_base::in_parts!(a_group_master_takes_the_words_of_set_text_where_its_typing_goes: part_1, part_2, part_3, part_4, part_5, part_6, part_7, part_8);

// ---- the templates ----------------------------------------------------------------------------------------------------------------------------

fn no_template_holds_words_on_a_group_that_sends_typing_away(part: Part) {
    let mut s = Session::isolated();
    let listed = run(&mut s, "template.list", json!({}));
    let mut asked: Vec<Value> = Vec::new();
    for template in listed["templates"].as_array().unwrap() {
        let id = template["id"].as_str().unwrap();
        let variants: Vec<&str> =
            template["variant_choices"].as_array().map(|c| c.iter().filter_map(|v| v["id"].as_str()).collect()).unwrap_or_default();
        if variants.is_empty() {
            asked.push(json!({ "template": id }));
        }
        asked.extend(variants.iter().map(|variant| json!({ "template": id, "variant": variant })));
    }
    assert!(asked.len() >= 101, "all the templates and the variants: {}", asked.len());
    for params in part.of(asked) {
        let mut s = Session::isolated();
        run(&mut s, "file.new", params.clone());
        assert_no_group_holds_words(doc(&s), &params.to_string());
    }
}

diacraft_testkit_base::in_parts!(no_template_holds_words_on_a_group_that_sends_typing_away: templates_1, templates_2, templates_3, templates_4);

#[test]
fn the_five_bpmn_processes_hold_their_words_on_the_members() {
    for template in ["bpmn_leave_request", "bpmn_purchase_request", "bpmn_employee_onboarding", "bpmn_help_desk_ticket", "bpmn_customer_complaint"] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "template": template }));
        let groups = assert_no_group_holds_words(doc(&s), template);
        assert!(groups >= 9, "{template}: the elements are groups: {groups}");
    }
}

// ---- drawings that hold the words on the group already ------------------------------------------------------------------------------------------

/// A BPMN Task whose words stand on the group, as a command of an earlier version left them, and the `ID` of the Task.
fn earlier_task(s: &mut Session) -> u32 {
    let id = id_of(&drop_on(s, "bpmn.task"));
    let page = doc(s).pages.get(0).unwrap().id;
    for formula in ["1", ""] {
        run(s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "IsTextEditTarget", "formula": formula}));
        if formula == "1" {
            run(s, "shape.set_text", json!({"id": id, "page": page, "text": "Old words"}));
        }
    }
    assert_eq!(own_words(doc(s), id), "Old words", "the old form: the group holds the words");
    id
}

/// `xml` without the empty elements of the cells named `name`.
fn without_cell(xml: &str, name: &str) -> String {
    let start = format!("<Cell N=\"{name}\" ");
    let mut parts = xml.split(start.as_str());
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        out.push_str(part.split_once("/>").map_or(part, |(_, rest)| rest));
    }
    out
}

/// The file of an earlier version of the drawing of `s`: saved, and without the cell that the save gives a group for its own words.
fn earlier_file(s: &mut Session, dir: &Dir) -> String {
    let path = dir.path("earlier.vsdx");
    run(s, "file.save_as", json!({ "path": path }));
    let bytes = std::fs::read(&path).unwrap();
    let without = rewritten(&bytes, |name, text| if name.ends_with("/pages/page1.xml") { without_cell(&text, "IsTextEditTarget") } else { text });
    std::fs::write(&path, without).unwrap();
    assert!(!page_xml(&path).contains("IsTextEditTarget"), "the earlier file holds no cell of its own");
    path
}

#[test]
fn a_command_that_names_a_group_that_holds_words_of_its_own_changes_the_words_that_are_seen() {
    let mut s = blank_session();
    let id = earlier_task(&mut s);
    let page = doc(&s).pages.get(0).unwrap().id;
    assert_eq!(typing_target(doc(&s), page, id), id, "typing goes to the words that are seen");
    run(&mut s, "shape.set_text", json!({"id": id, "page": page, "text": "New words"}));
    assert_eq!(own_words(doc(&s), id), "New words");
    let member = member_of(doc(&s), id);
    assert_eq!(own_words(doc(&s), member), "", "nothing stands on the member");
    assert_eq!(check_session(&s), Ok(()));
}

/// The `ID` of the last member of the group `id` of the first page.
fn member_of(d: &Document, id: u32) -> u32 {
    let page = d.pages.get(0).unwrap().id;
    let at = d.find_shape(Owner::Page(page), id).unwrap();
    d.shape(&at).and_then(|group| group.children.iter().next_back()).map(|member| member.id).unwrap()
}

#[test]
fn a_group_that_holds_words_of_its_own_and_a_member_with_words_is_left_as_it_is() {
    let mut s = blank_session();
    let id = earlier_task(&mut s);
    let page = doc(&s).pages.get(0).unwrap().id;
    let member = member_of(doc(&s), id);
    run(&mut s, "shape.set_text", json!({"id": member, "page": page, "text": "Typed over"}));
    assert_eq!(typing_target(doc(&s), page, id), member, "typing goes to the member that shows words");
    let dir = Dir::new();
    let path = dir.path("both.vsdx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    assert!(!page_xml(&path).contains("N=\"IsTextEditTarget\" V=\"1\""), "no cell is given where the member shows words");
    assert_eq!((own_words(doc(&s), id).as_str(), own_words(doc(&s), member).as_str()), ("Old words", "Typed over"), "nothing is thrown away");
}

#[test]
fn a_save_gives_a_group_that_holds_words_of_its_own_the_cell_and_the_picture_stays() {
    let mut s = blank_session();
    let id = earlier_task(&mut s);
    let dir = Dir::new();
    let path = earlier_file(&mut s, &dir);
    let picture = |session: &mut Session, name: &str| {
        let out = dir.path(name);
        run(session, "file.export", json!({ "path": out }));
        std::fs::read_to_string(out).unwrap()
    };
    let mut opened = Session::isolated();
    run(&mut opened, "file.open", json!({ "path": path }));
    let before = picture(&mut opened, "before.svg");
    // Opening is no edit, and a save without an edit writes the file's own bytes.
    let bytes = std::fs::read(&path).unwrap();
    run(&mut opened, "file.save", json!({}));
    assert_eq!(std::fs::read(&path).unwrap(), bytes, "a save without an edit writes the file's own bytes");
    // An edit elsewhere on the page writes the page anew.
    let page = doc(&opened).pages.get(0).unwrap().id;
    run(&mut opened, "shape.drop", json!({"master": "rectangle", "page": page, "x": 9.0, "y": 2.0}));
    let out = dir.path("anew.vsdx");
    run(&mut opened, "file.save_as", json!({ "path": out }));
    let xml = page_xml(&out);
    assert!(xml.contains("<Cell N=\"IsTextEditTarget\" V=\"1\"/>"), "the group takes its typing itself: {xml}");
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": out }));
    let page = doc(&back).pages.get(0).unwrap().id;
    assert_eq!(own_words(doc(&back), id), "Old words");
    assert_eq!(typing_target(doc(&back), page, id), id);
    let added = doc(&back).pages.get(0).unwrap().shapes.iter().next_back().unwrap().id;
    run(&mut back, "shape.delete", json!({"ids": [added], "page": page}));
    assert_eq!(picture(&mut back, "after.svg"), before, "the words stand where they did and look as they did");
}

#[test]
fn a_group_of_a_master_that_is_not_ours_is_left_as_it_is() {
    let mut s = blank_session();
    let id = earlier_task(&mut s);
    let dir = Dir::new();
    let path = earlier_file(&mut s, &dir);
    let bytes = std::fs::read(&path).unwrap();
    let foreign =
        rewritten(&bytes, |name, text| if name.ends_with("/masters/masters.xml") { text.replace("{D1AC000F-", "{0BADC0DE-") } else { text });
    std::fs::write(&path, foreign).unwrap();
    let mut opened = Session::isolated();
    run(&mut opened, "file.open", json!({ "path": path }));
    let page = doc(&opened).pages.get(0).unwrap().id;
    run(&mut opened, "shape.drop", json!({"master": "rectangle", "page": page, "x": 9.0, "y": 2.0}));
    let out = dir.path("anew.vsdx");
    run(&mut opened, "file.save_as", json!({ "path": out }));
    assert!(!page_xml(&out).contains("N=\"IsTextEditTarget\" V=\"1\""), "nothing of another program's drawing is changed");
    assert_eq!(own_words(doc(&opened), id), "Old words");
}

#[test]
fn one_undo_step_takes_the_whole_command_back() {
    let mut s = blank_session();
    let id = id_of(&drop_on(&mut s, "bpmn.task"));
    let page = doc(&s).pages.get(0).unwrap().id;
    let steps = s.history().unwrap().undo_len();
    run(&mut s, "shape.set_text", json!({"id": id, "page": page, "text": "Draft leave form"}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one step");
    let member = member_of(doc(&s), id);
    assert_eq!((own_words(doc(&s), id).as_str(), own_words(doc(&s), member).as_str()), ("", "Draft leave form"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((own_words(doc(&s), id).as_str(), own_words(doc(&s), member).as_str()), ("", ""));
}

#[test]
fn a_locked_member_refuses_the_words_of_a_command_as_it_refuses_typing() {
    let mut s = blank_session();
    let id = id_of(&drop_on(&mut s, "bpmn.task"));
    let page = doc(&s).pages.get(0).unwrap().id;
    let member = member_of(doc(&s), id);
    run(&mut s, "sheet.set_cell", json!({"id": member, "page": page, "cell": "LockTextEdit", "formula": "1"}));
    let refused = s.execute("shape.set_text", &json!({"id": id, "page": page, "text": "x"})).unwrap_err().to_string();
    assert!(refused.contains("LockTextEdit"), "{refused}");
    assert_eq!(own_words(doc(&s), id), "", "nothing is written on the group either");
}

// ---- what reads the words -----------------------------------------------------------------------------------------------------------------------

#[test]
fn a_tasks_words_are_found_read_copied_and_named_from_the_shape() {
    let mut s = blank_session();
    let id = id_of(&drop_on(&mut s, "bpmn.task"));
    let page = doc(&s).pages.get(0).unwrap().id;
    // As typing on the task, or a .bpmn file that is opened, leaves them.
    let member = member_of(doc(&s), id);
    run(&mut s, "shape.set_text", json!({"id": member, "page": page, "text": "Approve invoice"}));
    let copied = run(&mut s, "text.copy", json!({"id": id, "page": page}));
    assert_eq!(copied["text"], "Approve invoice", "a copy of the text");
    let found = run(&mut s, "edit.find", json!({"what": "Approve", "page": page}));
    assert_eq!(found["matches"][0]["shape_name"], "Task", "Find names the shape, not its member: {found}");
    let dir = Dir::new();
    let chart = dir.path("chart.mmd");
    run(&mut s, "file.export", json!({ "path": chart }));
    let chart = std::fs::read_to_string(chart).unwrap();
    assert!(chart.contains("Approve invoice"), "Mermaid: {chart}");
}

#[test]
fn a_sub_process_page_is_named_for_the_words_of_the_task_and_writes_none_over_them() {
    let mut s = blank_session();
    let id = id_of(&drop_on(&mut s, "bpmn.task"));
    let page = doc(&s).pages.get(0).unwrap().id;
    run(&mut s, "shape.set_text", json!({"id": id, "page": page, "text": "Approve invoice"}));
    let made = run(&mut s, "process.create_subprocess", json!({"id": id, "page": page}));
    assert_eq!(made["name"], "Approve invoice", "{made}");
    assert_eq!(made["text_added"], false, "the shape has words");
    assert_eq!(own_words(doc(&s), id), "", "nothing is written on the group");
}

// ---- Change Shape --------------------------------------------------------------------------------------------------------------------------------

/// The `ID` of the shape that `shape.change` answered with for `master`.
fn changed_to(s: &mut Session, id: u32, master: &str) -> u32 {
    let page = doc(s).pages.get(0).unwrap().id;
    let answer = run(s, "shape.change", json!({"ids": [id], "page": page, "master": master}));
    u32::try_from(answer["changed"][0].as_u64().unwrap_or_else(|| panic!("nothing changed: {answer}"))).unwrap()
}

/// What stands on the shape `id` and on the member that typing on it goes to, and the style of the letters of each run of the member.
fn said(s: &Session, id: u32) -> (String, String) {
    let page = doc(s).pages.get(0).unwrap().id;
    let holder = typing_target(doc(s), page, id);
    let member = if holder == id { String::new() } else { own_words(doc(s), holder) };
    (own_words(doc(s), id), member)
}

/// The words that typing on the shape `id` goes to, copied as HTML: their characters and the format of each.
fn formatted(s: &mut Session, id: u32) -> String {
    let page = doc(s).pages.get(0).unwrap().id;
    let holder = typing_target(doc(s), page, id);
    run(s, "text.copy", json!({"id": holder, "page": page}))["html"].as_str().unwrap_or_default().to_owned()
}

#[test]
fn the_words_of_a_task_go_with_the_shape_to_a_gateway_and_the_words_of_a_rectangle_to_a_task_and_back() {
    let mut s = blank_session();
    let task = id_of(&drop_on(&mut s, "bpmn.task"));
    let page = doc(&s).pages.get(0).unwrap().id;
    run(&mut s, "shape.set_text", json!({"id": task, "page": page, "text": "Draft leave form"}));
    let plain = formatted(&mut s, task);
    run(&mut s, "text.format", json!({"ids": [task], "page": page, "bold": true, "start": 6, "end": 11}));
    let bold = formatted(&mut s, task);
    assert_ne!(bold, plain, "\"leave\" is bold");
    let gateway = changed_to(&mut s, task, "bpmn.gateway");
    assert_eq!(said(&s, gateway), (String::new(), "Draft leave form".to_owned()), "the words go along to the member");
    assert_eq!(formatted(&mut s, gateway), bold, "with the format of their letters");
    let dir = Dir::new();
    for name in ["gateway.vsdx", "gateway.diacraft", "gateway.odg"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let again = back.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
        assert_eq!(said(&back, again), (String::new(), "Draft leave form".to_owned()), "{name}");
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(said(&s, task), (String::new(), "Draft leave form".to_owned()), "one undo step gives the task back with its words");

    let rectangle = id_of(&drop_on(&mut s, "rectangle"));
    run(&mut s, "shape.set_text", json!({"id": rectangle, "page": page, "text": "alpha"}));
    let made = changed_to(&mut s, rectangle, "bpmn.task");
    assert_eq!(said(&s, made), (String::new(), "alpha".to_owned()), "on the member of the task, none on the group");
    let back = changed_to(&mut s, made, "rectangle");
    assert_eq!(said(&s, back), ("alpha".to_owned(), String::new()), "the shape's own text again");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(said(&s, made), (String::new(), "alpha".to_owned()), "one undo step gives the task back");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn words_that_a_group_holds_already_go_to_the_member_of_the_new_shape() {
    let mut s = blank_session();
    let task = earlier_task(&mut s);
    let gateway = changed_to(&mut s, task, "bpmn.gateway");
    assert_eq!(said(&s, gateway), (String::new(), "Old words".to_owned()));
}

// ---- the fields of the words go on naming what they named --------------------------------------------------------------------------------------

/// A new drawing in the units asked, whatever the host measures in.
fn drawing(units: &str) -> Session {
    let mut s = blank_session();
    run(&mut s, "file.new", json!({"units": units}));
    s
}

/// A shape of `master` dropped new, `x` inches from the left of the paper.
fn dropped(s: &mut Session, master: &str, x: f64) -> u32 {
    let page = doc(s).pages.get(0).unwrap().id;
    id_of(&run(s, "shape.drop", json!({"master": master, "page": page, "x": x, "y": 4.0})))
}

/// The number the cell `cell` of the shape `id` holds.
fn cell_value(s: &mut Session, id: u32, cell: &str) -> f64 {
    let page = doc(s).pages.get(0).unwrap().id;
    run(s, "sheet.cell", json!({"id": id, "page": page, "cell": cell}))["value"].as_f64().unwrap_or_else(|| panic!("no {cell} on {id}"))
}

/// The words that typing on the shape `id` goes to, as they read.
fn reads_as(s: &mut Session, id: u32) -> String {
    let page = doc(s).pages.get(0).unwrap().id;
    let holder = typing_target(doc(s), page, id);
    run(s, "text.copy", json!({"id": holder, "page": page}))["text"].as_str().unwrap().to_owned()
}

/// A field of the shape's width with its unit, one of a row of its Shape Data and, when `lost` is asked, one of a cell of its outline, put in its text.
fn with_fields(s: &mut Session, id: u32, lost: bool) {
    let page = doc(s).pages.get(0).unwrap().id;
    run(s, "shapedata.define", json!({"id": id, "page": page, "fields": [{"label": "Cost", "name": "Cost", "type": "number", "value": "40"}]}));
    run(s, "text.insert_field", json!({"id": id, "page": page, "category": "custom", "formula": "Width", "format": "0.00 u"}));
    run(s, "text.insert_field", json!({"id": id, "page": page, "category": "shape_data", "field": "Cost"}));
    if lost {
        run(s, "text.insert_field", json!({"id": id, "page": page, "category": "custom", "formula": "Geometry1.X2", "format": "0.00 u"}));
    }
}

/// What a shape of `master` reads when it is dropped new and given the two fields: what a shape changed to that master reads too.
fn fresh_reads_as(s: &mut Session, master: &str) -> String {
    let id = dropped(s, master, 7.0);
    with_fields(s, id, false);
    let text = reads_as(s, id);
    run(s, "shape.delete", json!({"ids": [id]}));
    text
}

#[test]
fn a_field_that_names_a_cell_goes_on_naming_it_as_a_rectangle_becomes_a_task_a_gateway_and_a_rectangle() {
    // A rectangle has a size for each unit. A BPMN master holds its size in inches in a drawing of either, and a field says the unit its cell holds.
    for (units, of_a_rectangle) in [("metric", " mm"), ("us", " in")] {
        let mut s = drawing(units);
        let mut id = dropped(&mut s, "rectangle", 2.0);
        with_fields(&mut s, id, false);
        let typed = reads_as(&mut s, id);
        assert!(typed.contains(of_a_rectangle) && typed.ends_with("40"), "{units}: {typed:?}");
        for (master, unit) in [("bpmn.task", " in"), ("bpmn.gateway", " in"), ("rectangle", of_a_rectangle)] {
            id = changed_to(&mut s, id, master);
            let (changed, fresh) = (reads_as(&mut s, id), fresh_reads_as(&mut s, master));
            assert_eq!(changed, fresh, "{units}: a {master} changed to shows what a new one does");
            assert!(changed.contains(unit) && changed.ends_with("40"), "{units}, {master}: {changed:?}");
        }
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_field_of_a_cell_that_the_new_shape_has_not_keeps_the_words_it_showed() {
    for units in ["metric", "us"] {
        let mut s = drawing(units);
        let plain = fresh_reads_as(&mut s, "rectangle");
        let id = dropped(&mut s, "rectangle", 2.0);
        with_fields(&mut s, id, true);
        let before = reads_as(&mut s, id);
        let kept = before.strip_prefix(&plain).unwrap_or_else(|| panic!("{units}: {before:?} does not begin with {plain:?}")).to_owned();
        assert!(!kept.is_empty(), "{units}: the field of the outline reads something: {before:?}");
        let task = changed_to(&mut s, id, "bpmn.task");
        // The width goes on naming the cell, which is the task's now; the field of a cell that a task has not keeps its words.
        let want = format!("{}{kept}", fresh_reads_as(&mut s, "bpmn.task"));
        assert_eq!(reads_as(&mut s, task), want, "{units}");
    }
}

#[test]
fn a_field_that_names_the_shape_data_of_another_shape_of_the_same_change_goes_on_naming_it() {
    for first in [0, 1] {
        let mut s = blank_session();
        let page = doc(&s).pages.get(0).unwrap().id;
        let (reader, holder) = (id_of(&drop_on(&mut s, "rectangle")), id_of(&drop_on(&mut s, "rectangle")));
        run(
            &mut s,
            "shapedata.define",
            json!({"id": holder, "page": page, "fields": [{"label": "Cost", "name": "Cost", "type": "number", "value": "40"}]}),
        );
        let formula = format!("Sheet.{holder}!Prop.Cost");
        run(&mut s, "text.insert_field", json!({"id": reader, "page": page, "category": "custom", "formula": formula}));
        // In either order of the selection.
        let mut ids = [reader, holder];
        ids.rotate_left(first);
        let answer = run(&mut s, "shape.change", json!({"ids": ids, "page": page, "master": "bpmn.task"}));
        let now = |at: usize| u32::try_from(answer["changed"][at].as_u64().unwrap()).unwrap();
        let (reader, holder) = (now(first), now(1 - first));
        assert_eq!(reads_as(&mut s, reader), "40", "{ids:?}");
        run(&mut s, "shapedata.set", json!({"id": holder, "page": page, "row": "Cost", "value": "55"}));
        assert_eq!(reads_as(&mut s, reader), "55", "{ids:?}: the field still follows the other shape");
    }
}

// ---- the routing flag of the activities -----------------------------------------------------------------------------------------------------------

#[test]
fn the_activities_ignore_the_connection_points_and_keep_the_other_flags_of_the_cell() {
    for master in ["bpmn.task", "bpmn.sub-process", "bpmn.call-activity", "bpmn.expanded-sub-process"] {
        let mut s = blank_session();
        let id = id_of(&drop_on(&mut s, master));
        let page = doc(&s).pages.get(0).unwrap().id;
        assert_eq!(cell_value(&mut s, id, "ShapeFixedCode"), 32.0, "{master}");
        run(&mut s, "shape.set_behavior", json!({"ids": [id], "page": page, "do_not_move": true, "no_move_on_drop": true}));
        assert_eq!(cell_value(&mut s, id, "ShapeFixedCode"), 35.0, "{master}: the flags 1 and 2 beside the 32");
        run(&mut s, "shape.set_behavior", json!({"ids": [id], "page": page, "do_not_move": false, "no_move_on_drop": false}));
        assert_eq!(cell_value(&mut s, id, "ShapeFixedCode"), 32.0, "{master}: the 32 stays");
    }
}

// ---- words that stay level ------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_words_of_the_bpmn_masters_stay_level_on_a_turned_shape_but_those_of_a_gateway_and_a_note() {
    let level = [
        "task",
        "sub-process",
        "call-activity",
        "start-event",
        "intermediate-event",
        "end-event",
        "data-object",
        "expanded-sub-process",
        "data-store",
        "message",
        "group",
    ];
    let turned: f64 = 15.0;
    for (master, stays) in level.into_iter().map(|m| (m, true)).chain([("gateway", false), ("text-annotation", false)]) {
        let mut s = blank_session();
        let id = id_of(&drop_on(&mut s, &format!("bpmn.{master}")));
        let page = doc(&s).pages.get(0).unwrap().id;
        run(&mut s, "shape.rotate", json!({"ids": [id], "page": page, "angle": turned}));
        // A cell of an angle reads in degrees.
        let want = if stays { -turned } else { 0.0 };
        assert!((cell_value(&mut s, id, "TxtAngle") - want).abs() < 1.0e-9, "bpmn.{master}");
        let holder = typing_target(doc(&s), page, id);
        if holder != id {
            assert!((cell_value(&mut s, holder, "TxtAngle") - want).abs() < 1.0e-9, "bpmn.{master}: the member that holds the words");
        }
    }
}

#[test]
fn the_name_of_an_activity_stands_in_the_block_of_the_group() {
    for master in ["bpmn.task", "bpmn.sub-process", "bpmn.call-activity"] {
        let mut s = blank_session();
        let id = id_of(&drop_on(&mut s, master));
        let page = doc(&s).pages.get(0).unwrap().id;
        let member = typing_target(doc(&s), page, id);
        assert_ne!(member, id, "{master}");
        for cell in ["Width", "Height", "TxtWidth", "TxtHeight", "LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
            let (group, name) = (cell_value(&mut s, id, cell), cell_value(&mut s, member, cell));
            assert!((group - name).abs() < 1.0e-9, "{master}: {cell}: the group's {group}, the member's {name}");
        }
    }
}

// ---- a Save As mends every page --------------------------------------------------------------------------------------------------------------------

/// A drawing of an earlier version of two pages, each with a Task whose words stand on the group, saved to `dir`.
fn earlier_pages(dir: &Dir) -> String {
    let mut s = blank_session();
    let first = earlier_task(&mut s);
    let page = u32::try_from(run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap()).unwrap();
    let second =
        u32::try_from(run(&mut s, "shape.drop", json!({"master": "bpmn.task", "page": page, "x": 4.0, "y": 4.0}))["id"].as_u64().unwrap()).unwrap();
    for formula in ["1", ""] {
        run(&mut s, "sheet.set_cell", json!({"id": second, "page": page, "cell": "IsTextEditTarget", "formula": formula}));
        if formula == "1" {
            run(&mut s, "shape.set_text", json!({"id": second, "page": page, "text": "Old words"}));
        }
    }
    assert_ne!(first, 0);
    let path = dir.path("earlier.vsdx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let bytes = std::fs::read(&path).unwrap();
    let without = rewritten(&bytes, |name, text| if name.contains("/pages/page") { without_cell(&text, "IsTextEditTarget") } else { text });
    std::fs::write(&path, without).unwrap();
    path
}

/// How many cells that say a group takes its typing itself each of the two pages of the file at `path` holds.
fn cells_given(path: &str) -> [usize; 2] {
    let bytes = std::fs::read(path).unwrap();
    let package = diacraft_opc::Package::read(&bytes, &diacraft_opc::Limits::default()).unwrap();
    ["/visio/pages/page1.xml", "/visio/pages/page2.xml"] // brand-ok: the names of the parts the format defines
        .map(|name| {
            String::from_utf8(package.part(name).expect("the page").to_vec()).unwrap().matches("<Cell N=\"IsTextEditTarget\" V=\"1\"/>").count()
        })
}

#[test]
fn a_save_as_gives_every_page_the_cell() {
    let dir = Dir::new();
    let path = earlier_pages(&dir);
    assert_eq!(cells_given(&path), [0, 0], "the earlier file holds none");
    let mut opened = Session::isolated();
    run(&mut opened, "file.open", json!({ "path": path }));
    let out = dir.path("anew.vsdx");
    run(&mut opened, "file.save_as", json!({ "path": out }));
    assert_eq!(cells_given(&out), [1, 1], "a Save As writes every page anew");
}

#[test]
fn a_save_into_the_drawings_own_file_leaves_a_page_that_no_edit_touched() {
    let dir = Dir::new();
    let path = earlier_pages(&dir);
    let mut opened = Session::isolated();
    run(&mut opened, "file.open", json!({ "path": path }));
    let page = doc(&opened).pages.get(0).unwrap().id;
    run(&mut opened, "shape.drop", json!({"master": "rectangle", "page": page, "x": 9.0, "y": 2.0}));
    run(&mut opened, "file.save", json!({}));
    assert_eq!(cells_given(&path), [1, 0], "the page that was edited, and not the other");
}
