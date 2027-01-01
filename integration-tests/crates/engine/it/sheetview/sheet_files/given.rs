//! What the masters index of a file has after a save beside the cells that were edited: the `Prompt` a stencil save gives a master that has none, and the `UniqueID` a change gives a master.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Document, Master, Owner, RawAttrs, SheetRef, alt_text};

/// The masters index of a file of the type `ext`, as `was` before a save and `is` after it: **what it is without what a save and a change give a master**, and how many of these there were. The
/// drawings are the one before the edit, the one after it and the one that was saved.
pub(super) fn given_in(ext: &str, (was, is): (&[u8], &[u8]), [before, after, saved]: [&Document; 3]) -> (Vec<u8>, usize) {
    let (index, prompts) = without_given_prompts(ext, was, is, saved);
    let (index, renewed) = with_the_old_unique_ids(&index, before, after);
    (index, prompts + renewed)
}

/// The masters index `index` with the `UniqueID` each master had `before` an edit that changed it, and how many got one: only a new id of version 8 that the master has `after`
/// the edit, in its own row, on a master that the edit changed in something else too. Any other id stays for the comparison to find.
fn with_the_old_unique_ids(index: &[u8], before: &Document, after: &Document) -> (Vec<u8>, usize) {
    let mut text = String::from_utf8(index.to_vec()).unwrap();
    let mut taken = 0;
    for now in after.masters.iter() {
        let Some(was) = before.master(now.id) else { continue };
        let Some(new) = now.unique_id.as_deref().filter(|new| was.unique_id.as_deref() != Some(*new) && new.get(15..16) == Some("8")) else {
            continue;
        };
        let mut same = (**now).clone();
        same.unique_id.clone_from(&was.unique_id);
        let row = text.find(&format!("Master ID=\"{}\"", now.id)).unwrap();
        let end = row + text[row..].find('>').unwrap();
        let old = was.unique_id.as_deref().map_or_else(String::new, |old| format!(" UniqueID=\"{old}\""));
        let attribute = format!(" UniqueID=\"{new}\"");
        if same != **was
            && let Some(at) = text[row..end].find(&attribute)
        {
            text.replace_range(row + at..row + at + attribute.len(), &old);
            taken += 1;
        }
    }
    (text.into_bytes(), taken)
}

/// The masters index `after` a save of a file of the type `ext`, **without each `Prompt` a stencil save gave**, and how many were taken: a row that had none in
/// `before`, and exactly the master's authored description (the alt text of its shape), else its name, as `saved`, the drawing that was saved, holds them. Everything else, a prompt of
/// another value, one that changed or went, one in a file that is no stencil, stays for the comparison to find.
pub(super) fn without_given_prompts(ext: &str, before: &[u8], after: &[u8], saved: &Document) -> (Vec<u8>, usize) {
    if !matches!(ext, "vssx" | "vssm") {
        return (after.to_vec(), 0);
    }
    let rows = |bytes: &[u8]| -> Vec<(String, Option<String>)> {
        let index = diacraft_opc::xml::parse(bytes).unwrap();
        index.elements().filter(|e| e.is("Master")).map(|m| (m.attr("ID").unwrap().to_owned(), m.attr("Prompt").map(str::to_owned))).collect()
    };
    let had: BTreeMap<String, Option<String>> = rows(before).into_iter().collect();
    let mut text = String::from_utf8(after.to_vec()).unwrap();
    let mut taken = 0;
    for (id, prompt) in rows(after) {
        let Some(prompt) = prompt else { continue };
        if had.get(&id) != Some(&None) || prompt != expected_prompt(saved, id.parse().unwrap()) {
            continue;
        }
        let tag = text.find(&format!("<Master ID=\"{id}\"")).unwrap();
        let end = tag + text[tag..].find('>').unwrap();
        let escaped = prompt.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;");
        let attribute = format!(" Prompt=\"{escaped}\"");
        if let Some(at) = text[tag..end].find(&attribute) {
            text.replace_range(tag + at..tag + at + attribute.len(), "");
            taken += 1;
        }
    }
    (text.into_bytes(), taken)
}

/// The model a stencil file of the type `ext` reads as (`read`), without each `Prompt` its save gave: the model half of [`without_given_prompts`], by the same rule.
pub(super) fn without_given_in(ext: &str, read: &Document, saved: &Document) -> Document {
    let mut out = read.clone();
    if !matches!(ext, "vssx" | "vssm") {
        return out;
    }
    for at in 0..out.masters.len() {
        let Some(master) = out.masters.get_mut(at) else { continue };
        let none_before = saved.master(master.id).is_some_and(|was| was.raw.get("Prompt").is_none());
        if none_before && master.raw.get("Prompt") == Some(expected_prompt(saved, master.id).as_str()) {
            let kept = RawAttrs::from_pairs(master.raw.iter().filter(|(name, _)| *name != "Prompt"));
            Arc::make_mut(master).raw = kept;
        }
    }
    out
}

/// What a stencil save gives the master `id` of `doc` when its row has no `Prompt`: its shape's alt-text description, else its name.
fn expected_prompt(doc: &Document, id: u32) -> String {
    let master = doc.master(id).unwrap();
    let shape = master.shapes.iter().find(|shape| !shape.del).unwrap().id;
    let at = doc.find_shape(Owner::Master(id), shape).unwrap();
    let description = alt_text::read_in(doc, &SheetRef::Shape(at)).description;
    if description.has_text() { description.text.to_owned() } else { master.name.as_deref().unwrap().to_owned() }
}

/// The control of [`with_the_old_unique_ids`]: only the id of a changed master, and one of version 8, is accepted.
#[test]
fn only_the_new_unique_id_of_a_changed_master_is_taken_off() {
    const OLD: &str = "{11111111-1111-4111-8000-000000000001}";
    const CHANGED: &str = "{22222222-2222-8222-8000-000000000002}";
    const OTHER: &str = "{33333333-3333-4333-8000-000000000003}";
    let drawing = |name: &str, unique: Option<&str>| {
        let mut doc = Document::new_blank();
        doc.add_master(Master { id: 1, name: Some(Arc::from(name)), unique_id: unique.map(Arc::from), ..Master::default() }).unwrap();
        doc
    };
    let index = |unique: Option<&str>| {
        let id = unique.map_or_else(String::new, |unique| format!(" UniqueID=\"{unique}\""));
        format!("<Masters><Master ID=\"1\" Name=\"Box\"{id}/></Masters>")
    };
    for (what, old, new, name, taken) in [
        ("a new id", Some(OLD), CHANGED, "Boxed", 1),
        ("a first id", None, CHANGED, "Boxed", 1),
        ("an id with no change", Some(OLD), CHANGED, "Box", 0),
        ("an id of another form", Some(OLD), OTHER, "Boxed", 0),
    ] {
        let was = index(Some(new));
        let (text, count) = with_the_old_unique_ids(was.as_bytes(), &drawing("Box", old), &drawing(name, Some(new)));
        assert_eq!((String::from_utf8(text).unwrap(), count), (if taken == 1 { index(old) } else { was }, taken), "{what}");
    }
}
