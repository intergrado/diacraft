//! The laws of a drawing: every shape that names a master finds it, no two masters are alike by `ID` or name, a deleted master leaves no
//! link and its shapes as they were, and each file format gives the drawing back.

use std::collections::HashSet;

use diacraft_doc::{Document, Owner, ShapeList};
use diacraft_engine::Session;
use diacraft_engine::test_support::side_document;
use serde_json::{Value, json};

use super::reads::{ShapeState, look_of, master_name_by_id, master_names, same_full_look, shape_count, words_and_fills};
use super::{path_text, place};
use crate::{check_session, kept_bytes};

pub(super) fn check_master_links(doc: &Document, seed: u64, step: usize, law: &str) {
    for page in doc.pages.iter() {
        check_shape_links(doc, seed, step, law, page.id, &page.shapes, None);
    }
}

/// No master of `doc` has the `ID`, the name or the universal name of another, names in any case.
pub(super) fn check_unique_masters(doc: &Document, owner: &str, seed: u64, step: usize) {
    let (mut ids, mut names, mut universal) = (HashSet::new(), HashSet::new(), HashSet::new());
    for master in doc.masters.iter() {
        assert!(ids.insert(master.id), "seed {seed} step {step} law 6: {owner} uses the master id {} twice", master.id);
        if let Some(name) = master.name.as_deref() {
            assert!(names.insert(name.to_lowercase()), "seed {seed} step {step} law 6: {owner} uses the master name {name:?} twice");
        }
        if let Some(name_u) = master.name_u.as_deref() {
            assert!(universal.insert(name_u.to_lowercase()), "seed {seed} step {step} law 6: {owner} uses the NameU {name_u:?} twice");
        }
    }
}

pub(super) fn check_deleted_masters(seed: u64, step: usize, removed: &[u32], before: &[ShapeState], after: &Document) {
    for id in removed {
        assert!(after.masters.iter().all(|m| m.id != *id), "seed {seed} step {step} law 4: master {id} is still there");
    }
    for page in after.pages.iter() {
        scan_shapes_for_deleted(after, seed, step, removed, &page.shapes, None);
    }
    for master in after.masters.iter() {
        for shape in master.shapes.iter().filter(|shape| !shape.del) {
            assert!(
                !shape.master.is_some_and(|id| removed.contains(&id)),
                "seed {seed} step {step} law 4: shape {} in master {} names a deleted master: {:?}",
                shape.id,
                master.id,
                shape.master
            );
        }
    }
    for (page, id, _, look) in before.iter().filter(|state| state.2.is_some_and(|scope| removed.contains(&scope))) {
        let at =
            after.find_shape(Owner::Page(*page), *id).unwrap_or_else(|| panic!("seed {seed} step {step} law 4: shape {id} on page {page} vanished"));
        let now = look_of(after, &at);
        assert!(
            same_full_look(look, &now),
            "seed {seed} step {step} law 4: shape {id} on page {page} looked like {look:?} and now looks like {now:?}"
        );
    }
}

/// Saved as `.vsdx`, `.odg` and `.diacraft` and opened again: the same masters by name, the same shapes with their words and fills, no
/// note of a fault and each instance on its master.
pub(super) fn check_round_trips(s: &mut Session, before: &Document, seed: u64, step: usize) {
    let expected_names = master_names(before);
    let expected_shapes = shape_count(before);
    let expected_links = link_names(before);
    let expected_looks = words_and_fills(before);
    for extension in ["vsdx", "odg", "diacraft"] {
        let path = place(&format!("round.{extension}"));
        let saved = s
            .execute("file.save_as", &json!({"path": path_text(&path)}))
            .unwrap_or_else(|e| panic!("seed {seed} step {step} law 5: saving `.{extension}` failed: {e}"));
        assert_eq!(saved.get("warning_count").and_then(Value::as_u64), Some(0), "seed {seed} step {step} law 5: saving `.{extension}`: {saved}");
        let _bytes = kept_bytes(path_text(&path));
        let mut fresh = Session::isolated();
        let opened = fresh
            .execute("file.open", &json!({"path": path_text(&path)}))
            .unwrap_or_else(|e| panic!("seed {seed} step {step} law 5: opening `.{extension}` failed: {e}"));
        let file = opened.get("file").unwrap_or_else(|| panic!("seed {seed} step {step} law 5: opening `.{extension}` answered no file: {opened}"));
        assert_eq!(file.get("warning_count").and_then(Value::as_u64), Some(0), "seed {seed} step {step} law 5: opening `.{extension}`: {opened}");
        let doc = side_document(&fresh, "drawing").unwrap_or_else(|| panic!("seed {seed} step {step} law 5: `.{extension}` opened no drawing"));
        check_master_links(&doc, seed, step, "5");
        assert_eq!(master_names(&doc), expected_names, "seed {seed} step {step} law 5: the masters of `.{extension}` differ by name");
        assert_eq!(shape_count(&doc), expected_shapes, "seed {seed} step {step} law 5: `.{extension}` has another number of shapes");
        assert_eq!(link_names(&doc), expected_links, "seed {seed} step {step} law 5: the instances of `.{extension}` are not on their masters");
        assert_eq!(words_and_fills(&doc), expected_looks, "seed {seed} step {step} law 5: the words or fills of `.{extension}` differ");
        check_session(&fresh).unwrap_or_else(|e| panic!("seed {seed} step {step} law 5: `.{extension}` opened an invalid session: {e}"));
    }
}

fn check_shape_links(doc: &Document, seed: u64, step: usize, law: &str, page: u32, shapes: &ShapeList, scope: Option<u32>) {
    for shape in shapes.iter().filter(|shape| !shape.del) {
        if let Some(mid) = shape.master {
            assert!(
                doc.masters.iter().any(|m| m.id == mid),
                "seed {seed} step {step} law {law}: shape {} on page {page} names master {mid}, which is not there",
                shape.id
            );
        } else if let Some(master_shape) = shape.master_shape {
            let Some(mid) = scope else {
                panic!("seed {seed} step {step} law {law}: shape {} on page {page} names master shape {master_shape} with no master", shape.id);
            };
            assert!(
                doc.find_shape(Owner::Master(mid), master_shape).is_some(),
                "seed {seed} step {step} law {law}: shape {} on page {page} stands for master shape {master_shape} of master {mid}, not there",
                shape.id
            );
        }
        check_shape_links(doc, seed, step, law, page, &shape.children, shape.master.or(scope));
    }
}

fn scan_shapes_for_deleted(doc: &Document, seed: u64, step: usize, removed: &[u32], shapes: &ShapeList, scope: Option<u32>) {
    for shape in shapes.iter().filter(|shape| !shape.del) {
        if let Some(mid) = shape.master {
            assert!(!removed.contains(&mid), "seed {seed} step {step} law 4: shape {} names deleted master {mid}", shape.id);
        } else if let Some(master_shape) = shape.master_shape {
            let Some(mid) = scope else {
                panic!("seed {seed} step {step} law 4: shape {} names master shape {master_shape} with no master", shape.id);
            };
            assert!(!removed.contains(&mid), "seed {seed} step {step} law 4: shape {} still stands for deleted master {mid}", shape.id);
            assert!(
                doc.find_shape(Owner::Master(mid), master_shape).is_some(),
                "seed {seed} step {step} law 4: shape {} stands for master shape {master_shape} of master {mid}, which is not there",
                shape.id
            );
        }
        scan_shapes_for_deleted(doc, seed, step, removed, &shape.children, shape.master.or(scope));
    }
}

/// The master of each shape that is an instance or a member of one, by name.
fn link_names(doc: &Document) -> Vec<String> {
    let mut names = Vec::new();
    for page in doc.pages.iter() {
        collect_link_names(doc, &page.shapes, None, &mut names);
    }
    names.sort();
    names
}

fn collect_link_names(doc: &Document, shapes: &ShapeList, scope: Option<u32>, out: &mut Vec<String>) {
    for shape in shapes.iter().filter(|shape| !shape.del) {
        if let Some(mid) = shape.master {
            out.push(master_name_by_id(doc, mid));
        } else if shape.master_shape.is_some()
            && let Some(mid) = scope
        {
            out.push(master_name_by_id(doc, mid));
        }
        collect_link_names(doc, &shape.children, shape.master.or(scope), out);
    }
}
