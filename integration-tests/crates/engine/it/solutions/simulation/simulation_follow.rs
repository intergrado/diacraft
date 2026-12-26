//! The values of a simulation go where their shapes go: by every command that copies, moves, renames and deletes, through Undo and Redo,
//! and through every kind of file that keeps them.

mod files;
mod rows;

use diacraft_doc::{Document, RawAttrs, RawNode};
use diacraft_engine::{History, Session};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::{Value as Json, json};

use crate::draw::container::lanes::swimlane::role;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::{Dir, opened};
use crate::support::simulation::{RESOURCES, VECTOR, add_resources, cost, data, element, named, scenario, simulate, text, valued, values};
use crate::{blank_session, check_session, run};

/// A page of US Letter, which every kind of file can hold.
const LETTER: &str = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;

fn number(value: &Json) -> u32 {
    u32::try_from(value.as_u64().unwrap_or_else(|| panic!("not a number: {value}"))).unwrap()
}

/// The `ids` of an answer.
fn ids(answer: &Json) -> Vec<u32> {
    answer["ids"].as_array().unwrap_or_else(|| panic!("{answer}")).iter().map(number).collect()
}

/// The drawing as a VSDX file: page 0 with the shapes 1 to 5, a page 6 with none, two resources, and a `simulation` element that holds `inside`.
fn drawing_file(inside: &str) -> Vec<u8> {
    let cells = |id: u32| {
        format!(
            r#"<Cell N="PinX" V="{id}"/><Cell N="PinY" V="5"/><Cell N="Width" V="0.5"/><Cell N="Height" V="0.5"/><Cell N="LocPinX" V="0.25"/><Cell N="LocPinY" V="0.25"/>"#
        )
    };
    let shapes: String = (1..=5).map(|id| shape(id, &cells(id))).collect();
    let rows: String = RESOURCES.iter().map(|(row, value)| format!(r#"<Row N="{row}"><Cell N="Value" V="{value}" U="STR"/></Row>"#)).collect();
    VsdxBuilder::new()
        .document_sheet(&format!(r#"<Section N="User">{rows}</Section>"#))
        .page(PageSpec::new(0, "Process").sheet(LETTER).shapes(&shapes))
        .page(PageSpec::new(6, "Other").sheet(LETTER))
        .solution("DiaCraft", &format!(r#"<SolutionXML Name="DiaCraft">{}</SolutionXML>"#, data(inside)))
        .build()
}

/// A session that has opened [`drawing_file`] with the simulation.
fn vector(dir: &Dir) -> Session {
    opened(&dir.write("a.vsdx", &drawing_file(VECTOR)))
}

/// The entry of `element` in `text`.
fn entry<'a>(text: &'a str, element: &str) -> &'a str {
    let start = text.find(&format!(r#"<bpsim:ElementParameters elementRef="{element}">"#)).unwrap_or_else(|| panic!("no {element}: {text}"));
    let end = start + text[start..].find("</bpsim:ElementParameters>").unwrap() + "</bpsim:ElementParameters>".len();
    &text[start..end]
}

/// `text` with copies of the entries of `copied` after its last one, each for the element that stands beside it.
fn with_copies(text: &str, copied: &[(&str, &str)]) -> String {
    let last = text.rfind("</bpsim:ElementParameters>").unwrap() + "</bpsim:ElementParameters>".len();
    let copies: String = copied.iter().map(|(from, to)| entry(text, from).replacen(&format!("\"{from}\""), &format!("\"{to}\""), 1)).collect();
    format!("{}{copies}{}", &text[..last], &text[last..])
}

/// One Undo gives the drawing the simulation it had `before` the last step, and a Redo the one it has now, each to the byte.
#[track_caller]
fn assert_one_step_took_both(s: &mut Session, before: &str) {
    let after = text(doc(s));
    run(s, "edit.undo", json!({}));
    assert_eq!(text(doc(s)), before, "the simulation after Undo");
    run(s, "edit.redo", json!({}));
    assert_eq!(text(doc(s)), after, "the simulation after Redo");
    check_session(s).unwrap();
}

/// A drawing whose page 1 has a task with [`values`], and its number.
fn with_a_task() -> (Session, u32) {
    let mut s = blank_session();
    add_resources(&mut s);
    let task = drop_shape(&mut s, "bpmn.task", 3.0, 4.0);
    simulate(&mut s, &scenario(&values(1, task)));
    (s, task)
}

/// Runs `id` with `params` on `s`, and expects the simulation to name `expected` after it and one Undo to take both back. → the answer.
#[track_caller]
fn leads_to(s: &mut Session, (id, params): (&str, Json), expected: impl FnOnce(&Json, &Document) -> Vec<String>) -> Json {
    let before = text(doc(s));
    let answer = run(s, id, params);
    let expected = expected(&answer, doc(s));
    assert_eq!(named(doc(s)), expected, "{id}: {answer}");
    assert_one_step_took_both(s, &before);
    answer
}

#[test]
fn bpsim_v10_a_duplicate_gets_the_entries_of_its_shape_after_the_last_and_one_undo_takes_both_away() {
    let dir = Dir::new();
    let mut s = vector(&dir);
    let before = text(doc(&s));
    assert_eq!(named(doc(&s)), ["p0.s1", "p0.s2", "r1", "p0.s2.r2"]);
    let made = run(&mut s, "shape.duplicate", json!({"page": 0, "ids": [2]}));
    assert_eq!(ids(&made), [6], "{made}");
    assert_eq!(text(doc(&s)), with_copies(&before, &[("p0.s2", "p0.s6"), ("p0.s2.r2", "p0.s6.r2")]));
    assert_one_step_took_both(&mut s, &before);
}

#[test]
fn bpsim_v10_a_deleted_shape_takes_its_entries_and_its_roles_with_it() {
    let dir = Dir::new();
    let mut s = vector(&dir);
    let before = text(doc(&s));
    run(&mut s, "shape.delete", json!({"page": 0, "ids": [2]}));
    assert_eq!(text(doc(&s)), before.replace(entry(&before, "p0.s2"), "").replace(entry(&before, "p0.s2.r2"), ""));
    assert_eq!(named(doc(&s)), ["p0.s1", "r1"]);
    assert_one_step_took_both(&mut s, &before);
}

#[test]
fn bpsim_v10_a_copy_of_a_page_gets_the_entries_of_its_shapes_and_they_go_with_it() {
    let dir = Dir::new();
    let mut s = vector(&dir);
    let before = text(doc(&s));
    let made = run(&mut s, "page.duplicate", json!({"id": 0}));
    assert_eq!(number(&made["id"]), 7, "{made}");
    let copied = with_copies(&before, &[("p0.s1", "p7.s1"), ("p0.s2", "p7.s2"), ("p0.s2.r2", "p7.s2.r2")]);
    assert_eq!(text(doc(&s)), copied);
    assert_one_step_took_both(&mut s, &before);
    run(&mut s, "page.delete", json!({"id": 7}));
    assert_eq!(text(doc(&s)), before);
    assert_one_step_took_both(&mut s, &copied);
}

#[test]
fn an_array_gives_every_copy_the_values_of_its_shape_in_the_order_of_the_copies() {
    let (mut s, task) = with_a_task();
    let grid = json!({"page": 1, "ids": [task], "rows": 2, "row_spacing": 1, "columns": 2, "column_spacing": 1.5, "between": "centers", "match_rotation": false});
    leads_to(&mut s, ("shape.array", grid), |answer, _| {
        let copies = ids(answer);
        assert_eq!(copies.len(), 3, "{answer}");
        std::iter::once(task).chain(copies).flat_map(|id| valued(1, id)).collect()
    });
}

#[test]
fn a_copy_of_a_group_gives_the_copy_of_the_task_inside_it_the_values_of_the_task() {
    let (mut s, task) = with_a_task();
    let other = drop_shape(&mut s, "bpmn.task", 6.0, 4.0);
    let group = number(&run(&mut s, "shape.group", json!({"page": 1, "ids": [task, other]}))["id"]);
    assert_eq!(named(doc(&s)), valued(1, task), "a group takes nothing from its members");
    leads_to(&mut s, ("shape.duplicate", json!({"page": 1, "ids": [group]})), |answer, doc| {
        let copy = doc.page(1).unwrap().shapes.iter().find(|shape| shape.id == ids(answer)[0]).unwrap();
        [valued(1, task), valued(1, copy.children.get(0).unwrap().id)].concat()
    });
}

/// The shape among the shapes `made` of page 1 that is an instance of the master of shape `of`, and the same part of a pool: the parts of one share a master.
fn like(doc: &Document, made: &[u32], of: u32) -> u32 {
    let master = |id: u32| doc.page(1).unwrap().shapes.iter().find(|shape| shape.id == id).and_then(|shape| shape.master);
    let is_like = |id: &u32| master(*id) == master(of) && role(doc, *id) == role(doc, of);
    let found: Vec<u32> = made.iter().copied().filter(is_like).collect();
    assert_eq!(found.len(), 1, "one copy of shape {of} among {made:?}");
    found[0]
}

/// A drawing with a pool that holds a task, both with values. → the frame of the pool and the task.
fn with_a_pool() -> (Session, u32, u32) {
    let mut s = blank_session();
    add_resources(&mut s);
    let pool = drop_shape(&mut s, "bpmn.pool", 5.0, 5.0);
    let task = drop_shape(&mut s, "bpmn.task", 5.5, 5.0);
    simulate(&mut s, &scenario(&(cost(&format!("p1.s{pool}")) + &values(1, task))));
    (s, pool, task)
}

#[test]
fn a_copy_of_a_pool_has_the_values_of_the_pool_and_its_task_those_of_the_task() {
    let (mut s, pool, task) = with_a_pool();
    let own = |pool: u32, task: u32| [vec![format!("p1.s{pool}")], valued(1, task).to_vec()].concat();
    leads_to(&mut s, ("shape.duplicate", json!({"page": 1, "ids": [pool], "dx": 0.5, "dy": -3})), |answer, doc| {
        let made = ids(answer);
        [own(pool, task), own(like(doc, &made, pool), like(doc, &made, task))].concat()
    });
    leads_to(&mut s, ("shape.delete", json!({"page": 1, "ids": [pool]})), |_, doc| {
        assert!(doc.page(1).unwrap().shapes.iter().all(|shape| shape.id != task), "the pool takes its task along");
        named(doc).into_iter().filter(|name| !own(pool, task).contains(name)).collect()
    });
}

#[test]
fn a_page_and_the_background_that_is_copied_with_it_have_their_own_values_and_those_of_their_shapes() {
    let (mut s, task) = with_a_task();
    let back = number(&run(&mut s, "page.add", json!({"background": true}))["id"]);
    let stamp = number(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": back, "x": 2, "y": 2}))["id"]);
    run(&mut s, "page.background", json!({"background": back, "page": 1}));
    // The size of the background follows that of its page, so a copy of the page has a background of its own.
    for cell in ["PageWidth", "PageHeight"] {
        run(&mut s, "sheet.set_cell", json!({"page": back, "cell": cell, "formula": format!("Pages[Page-1]!{cell}")}));
    }
    let entries = [cost("p1"), values(1, task), cost(&format!("p{back}")), cost(&format!("p{back}.s{stamp}"))].concat();
    simulate(&mut s, &scenario(&entries));
    let own = |page: u32, back: u32| {
        let [of_task, need] = valued(page, task);
        vec![format!("p{page}"), of_task, need, format!("p{back}"), format!("p{back}.s{stamp}")]
    };
    let copy = leads_to(&mut s, ("page.duplicate", json!({"id": 1})), |answer, doc| {
        let copy = number(&answer["id"]);
        let behind = doc.page(copy).unwrap().back_page.unwrap();
        assert_ne!(behind, back, "the copy has a background of its own");
        [own(1, back), own(copy, behind)].concat()
    });
    let behind = doc(&s).page(number(&copy["id"])).unwrap().back_page.unwrap();
    leads_to(&mut s, ("page.delete", json!({"id": number(&copy["id"])})), |_, _| {
        [own(1, back), vec![format!("p{behind}"), format!("p{behind}.s{stamp}")]].concat()
    });
}

#[test]
fn a_shape_that_goes_to_another_page_takes_its_values_there_and_one_that_is_copied_there_keeps_its_own() {
    let (mut s, task) = with_a_task();
    let to = number(&run(&mut s, "page.add", json!({}))["id"]);
    let copied = |copy: bool| json!({"page": 1, "ids": [task], "to": to, "copy": copy});
    leads_to(&mut s, ("shape.transfer_page", copied(true)), |answer, _| [valued(1, task), valued(to, ids(answer)[0])].concat());
    run(&mut s, "edit.undo", json!({}));
    leads_to(&mut s, ("shape.transfer_page", copied(false)), |answer, _| valued(to, ids(answer)[0]).to_vec());
}

#[test]
fn a_task_that_moves_to_a_sub_process_takes_its_values_along() {
    let (mut s, task) = with_a_task();
    let other = drop_shape(&mut s, "bpmn.task", 6.0, 4.0);
    leads_to(&mut s, ("process.move_to_subprocess", json!({"page": 1, "ids": [task, other]})), |answer, _| {
        let moved = answer["moved"].as_array().unwrap().iter().find(|pair| number(&pair["from"]) == task).unwrap();
        valued(number(&answer["target"]), number(&moved["to"])).to_vec()
    });
}

#[test]
fn change_shape_from_a_task_to_a_sub_process_moves_its_values_to_the_new_number() {
    let (mut s, task) = with_a_task();
    leads_to(&mut s, ("shape.change", json!({"page": 1, "ids": [task], "master": "bpmn.sub-process"})), |answer, doc| {
        let shapes: Vec<u32> = doc.page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
        assert!(shapes.len() == 1 && shapes[0] != task, "a new number: {answer}");
        valued(1, shapes[0]).to_vec()
    });
}

#[test]
fn change_shape_leaves_no_values_of_the_members_that_the_new_master_does_not_have() {
    let mut s = blank_session();
    add_resources(&mut s);
    let class = drop_shape(&mut s, "uml-class.class", 4.0, 4.0);
    let member = doc(&s).page(1).unwrap().shapes.iter().find(|shape| shape.id == class).unwrap().children.get(0).unwrap().id;
    simulate(&mut s, &scenario(&(values(1, member) + &values(1, class))));
    leads_to(&mut s, ("shape.change", json!({"page": 1, "ids": [class], "master": "rectangle"})), |answer, _| {
        valued(1, number(&answer["changed"][0])).to_vec()
    });
}

#[test]
fn every_way_a_shape_goes_takes_its_values_with_it_and_leaves_those_of_the_others() {
    let (mut s, task) = with_a_task();
    let other = drop_shape(&mut s, "bpmn.task", 6.0, 4.0);
    run(&mut s, "layer.add", json!({"name": "Draft"}));
    run(&mut s, "layer.assign", json!({"ids": [task], "layers": ["Draft"]}));
    simulate(&mut s, &scenario(&(values(1, task) + &values(1, other))));
    let ways = [
        ("shape.delete", json!({"page": 1, "ids": [task]})),
        ("edit.cut", json!({"page": 1, "ids": [task]})),
        ("layer.delete", json!({"page": 1, "layer": "Draft", "shapes": "delete"})),
    ];
    for way in ways {
        leads_to(&mut s, way, |_, _| valued(1, other).to_vec());
        run(&mut s, "edit.undo", json!({}));
    }
}

#[test]
fn a_group_that_is_taken_apart_or_deleted_leaves_no_values_and_its_members_keep_theirs_as_long_as_they_stay() {
    let (mut s, task) = with_a_task();
    let other = drop_shape(&mut s, "bpmn.task", 6.0, 4.0);
    let group = number(&run(&mut s, "shape.group", json!({"page": 1, "ids": [task, other]}))["id"]);
    simulate(&mut s, &scenario(&(values(1, group) + &values(1, task))));
    leads_to(&mut s, ("shape.ungroup", json!({"page": 1, "ids": [group]})), |_, _| valued(1, task).to_vec());
    run(&mut s, "edit.undo", json!({}));
    leads_to(&mut s, ("shape.delete", json!({"page": 1, "ids": [group]})), |_, _| Vec::new());
}

#[test]
fn a_drawing_without_a_simulation_gets_no_data_by_any_of_these() {
    let mut s = blank_session();
    let before = doc(&s).diacraft.clone();
    let to = number(&run(&mut s, "page.add", json!({}))["id"]);
    let task = drop_shape(&mut s, "bpmn.task", 3.0, 4.0);
    let copy = ids(&run(&mut s, "shape.duplicate", json!({"page": 1, "ids": [task]})))[0];
    let group = number(&run(&mut s, "shape.group", json!({"page": 1, "ids": [task, copy]}))["id"]);
    run(&mut s, "shape.ungroup", json!({"page": 1, "ids": [group]}));
    let grid = json!({"page": 1, "ids": [copy], "rows": 1, "row_spacing": 1, "columns": 2, "column_spacing": 1.5, "between": "centers", "match_rotation": false});
    run(&mut s, "shape.array", grid);
    run(&mut s, "shape.transfer_page", json!({"page": 1, "ids": [copy], "to": to}));
    run(&mut s, "shape.change", json!({"page": 1, "ids": [task], "master": "bpmn.sub-process"}));
    let page = number(&run(&mut s, "page.duplicate", json!({"id": 1}))["id"]);
    run(&mut s, "page.delete", json!({"id": page}));
    let left: Vec<u32> = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
    run(&mut s, "shape.delete", json!({"page": 1, "ids": left}));
    assert_eq!(doc(&s).diacraft, before);
    assert!(element(doc(&s)).is_none());
}

#[test]
fn sixty_edits_of_a_simulation_of_twenty_thousand_entries_stay_within_the_bytes_of_the_history() {
    const ENTRIES: usize = 20_000;
    // More steps than the history can hold of the entries, so that it lets the oldest go.
    const EDITS: usize = 60;
    let mut s = blank_session();
    let entries: String = (0..ENTRIES).map(|id| cost(&format!("p1.s{id}"))).collect();
    simulate(&mut s, &scenario(&entries));
    let mut content = element(doc(&s)).unwrap().children.clone();
    for n in 0..EDITS {
        let Some(RawNode::Element(all)) = content.first_mut() else { panic!("the scenarios") };
        all.attrs = RawAttrs::from_pairs([("xmlns:bpsim", "http://www.bpsim.org/schemas/2.0".to_owned()), ("edit", n.to_string())]);
        let held = s.history().unwrap().undo_bytes();
        s.edit("test: a value", |doc| {
            assert!(doc.set_diacraft_child_as_given("simulation", Some(content.clone())));
            Ok(())
        })
        .unwrap();
        let history = s.history().unwrap();
        if n == 0 {
            // The step keeps the old element, whose nodes no other version has: each entry is four of them.
            let nodes = (4 * ENTRIES * size_of::<RawNode>()) as u64;
            let charged = history.undo_bytes() - held;
            assert!((nodes..4 * nodes).contains(&charged), "the step was charged {charged} bytes, and its nodes alone hold {nodes}");
            assert!(EDITS as u64 * nodes > History::DEFAULT_BYTES, "{EDITS} steps of {nodes} bytes of nodes are within the bytes of the history");
        }
        assert!(history.undo_bytes() <= History::DEFAULT_BYTES, "edit {n}: {} bytes", history.undo_bytes());
    }
    let history = s.history().unwrap();
    assert!(history.undo_was_cut() && history.undo_len() < EDITS, "{} steps hold {} bytes", history.undo_len(), history.undo_bytes());
}
