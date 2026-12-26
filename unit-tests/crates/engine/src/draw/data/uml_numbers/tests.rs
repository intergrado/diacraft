//! The numbers of the UML Deployment and Component kinds: each page holds the next number of each kind, a drop, a paste and a duplicate
//! take it, and neither a delete nor anything else gives it back. Every test reads real drops through the commands a person or a program uses.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef, TextPart};
use serde_json::{Value, json};

use crate::{ClipboardOffer, Received, Session};

/// The folder of a test's files, removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-umlnumbers-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "metric"})).unwrap();
    s
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn number_of(made: &Value, key: &str) -> u32 {
    u32::try_from(made[key].as_u64().unwrap()).unwrap()
}

fn first_of(made: &Value) -> u32 {
    u32::try_from(made["ids"][0].as_u64().unwrap()).unwrap()
}

fn first_page(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

/// Drops `master` of `stencil` on `page` at (`x`, 5) inches and answers its ID.
fn drop_at(s: &mut Session, page: u32, stencil: &str, master: &str, x: f64) -> u32 {
    number_of(&run(s, "shape.drop", json!({"stencil": stencil, "master": master, "x": x, "y": 5.0, "page": page})), "id")
}

fn node(s: &mut Session, page: u32) -> u32 {
    node_at(s, page, 3.0)
}

/// A Node is a container: two that are dropped apart from each other bring neither along when one is copied.
fn node_at(s: &mut Session, page: u32, x: f64) -> u32 {
    drop_at(s, page, "uml-deployment", "uml-deployment.node", x)
}

/// The characters the shape `id` of `page` shows, as the readers show them: a field of a text it inherits from its master reads from the shape's own row.
fn shown_on(doc: &Document, page: u32, id: u32) -> String {
    let at = doc.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    crate::draw::text_edit::shown_parts(doc, &at)
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(c) => Some(c.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

fn shown(s: &Session, page: u32, id: u32) -> String {
    shown_on(s.document().unwrap(), page, id)
}

/// The number the page's `User.<row>` cell holds, `None` for a page with no such cell.
fn count(s: &Session, page: u32, row: &str) -> Option<f64> {
    let addr = CellAddr::in_row("User", None, RowKey::name(row), "Value");
    Resolver::new(s.document().unwrap()).resolve(&SheetRef::Page(page), &addr).and_then(|r| r.value.cell?.value.as_ref()?.number())
}

fn paste_copy_of(s: &mut Session, page: u32, id: u32) -> u32 {
    run(s, "edit.copy", json!({"ids": [id], "page": page}));
    first_of(&run(s, "edit.paste", json!({"page": page})))
}

fn duplicate_of(s: &mut Session, page: u32, id: u32) -> u32 {
    first_of(&run(s, "shape.duplicate", json!({"ids": [id], "page": page})))
}

fn delete(s: &mut Session, page: u32, id: u32) {
    run(s, "shape.delete", json!({"ids": [id], "page": page}));
}

/// Gives `page`, on which nothing has been counted yet, the `User.NodeCount` row a person or a file would hold there.
fn add_node_count_row(s: &mut Session, page: u32) {
    run(s, "sheet.add_section", json!({"page": page, "section": "User"}));
    run(s, "sheet.add_row", json!({"page": page, "section": "User", "name": "NodeCount"}));
}

#[test]
fn a_page_counts_its_nodes_up_and_never_gives_a_number_again() {
    let mut s = session();
    let page = first_page(&s);
    let drops = [node_at(&mut s, page, 3.0), node_at(&mut s, page, 7.0), node_at(&mut s, page, 11.0)];
    for (id, name) in drops.iter().zip(["Node1", "Node2", "Node3"]) {
        assert_eq!(shown(&s, page, *id), name);
    }
    assert_eq!(count(&s, page, "NodeCount"), Some(4.0));
    delete(&mut s, page, drops[2]);
    let fourth = node_at(&mut s, page, 15.0);
    assert_eq!(shown(&s, page, fourth), "Node4");
    let pasted = paste_copy_of(&mut s, page, drops[0]);
    assert_eq!(shown(&s, page, pasted), "Node5", "a paste takes the next number");
    let duplicated = duplicate_of(&mut s, page, pasted);
    assert_eq!(shown(&s, page, duplicated), "Node6", "a duplicate takes the next number");
    assert_eq!((shown(&s, page, drops[0]).as_str(), shown(&s, page, pasted).as_str()), ("Node1", "Node5"), "the originals keep their names");
    let second = number_of(&run(&mut s, "page.add", json!({})), "id");
    let other = node(&mut s, second);
    assert_eq!(shown(&s, second, other), "Node1", "each page counts its own");
    assert_eq!(count(&s, second, "NodeCount"), Some(2.0));
    assert_eq!(count(&s, page, "NodeCount"), Some(7.0), "the first page's count is unchanged");
    let back = node_at(&mut s, page, 19.0);
    assert_eq!(shown(&s, page, back), "Node7");
}

#[test]
fn an_undo_of_a_drop_puts_the_count_back() {
    let mut s = session();
    let page = first_page(&s);
    node(&mut s, page);
    node(&mut s, page);
    assert_eq!(count(&s, page, "NodeCount"), Some(3.0));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(count(&s, page, "NodeCount"), Some(2.0));
    let again = node(&mut s, page);
    assert_eq!(shown(&s, page, again), "Node2");
}

#[test]
fn an_undo_of_a_paste_puts_the_count_back() {
    let mut s = session();
    let page = first_page(&s);
    let first = node(&mut s, page);
    paste_copy_of(&mut s, page, first);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(count(&s, page, "NodeCount"), Some(2.0));
}

#[test]
fn each_kind_counts_in_its_own_page_cell() {
    let mut s = session();
    let page = first_page(&s);
    let artifacts = [
        drop_at(&mut s, page, "uml-deployment", "uml-deployment.artifact", 1.0),
        drop_at(&mut s, page, "uml-deployment", "uml-deployment.artifact", 2.0),
    ];
    let spec = drop_at(&mut s, page, "uml-deployment", "uml-deployment.deployment-spec", 3.0);
    assert_eq!(shown(&s, page, artifacts[0]), "Artifact1");
    assert_eq!(shown(&s, page, artifacts[1]), "Artifact2");
    assert_eq!(shown(&s, page, spec), "DeploymentSpec1");
    assert_eq!(count(&s, page, "ArtiCount"), Some(3.0));
    assert_eq!(count(&s, page, "DeploymentSpecCount"), Some(2.0));
    assert_eq!(count(&s, page, "NodeCount"), None, "no node has been dropped");
}

#[test]
fn a_component_of_either_stencil_counts_in_one_page_cell() {
    let mut s = session();
    let page = first_page(&s);
    let one = drop_at(&mut s, page, "uml-component", "uml-component.component", 1.0);
    let two = drop_at(&mut s, page, "uml-component", "uml-component.component", 3.0);
    assert_eq!((shown(&s, page, one).as_str(), shown(&s, page, two).as_str()), ("Component1", "Component2"));
    assert_eq!(count(&s, page, "CompCount"), Some(3.0));
    let three = drop_at(&mut s, page, "uml-deployment", "uml-deployment.component", 5.0);
    assert_eq!(shown(&s, page, three), "Component3");
}

#[test]
fn a_page_with_no_count_starts_at_one_again() {
    let mut s = session();
    let page = first_page(&s);
    node(&mut s, page);
    node(&mut s, page);
    assert_eq!(count(&s, page, "NodeCount"), Some(3.0), "two drops have counted");
    run(&mut s, "sheet.delete_row", json!({"page": page, "section": "User", "row": "NodeCount"}));
    let next = node(&mut s, page);
    assert_eq!(shown(&s, page, next), "Node1");
    assert_eq!(count(&s, page, "NodeCount"), Some(2.0));
}

#[test]
fn an_instance_takes_no_number_and_makes_no_count() {
    let mut s = session();
    let page = first_page(&s);
    let id = drop_at(&mut s, page, "uml-deployment", "uml-deployment.node-instance", 3.0);
    let pasted = paste_copy_of(&mut s, page, id);
    assert_eq!((shown(&s, page, id).as_str(), shown(&s, page, pasted).as_str()), ("name : Node", "name : Node"));
    for row in ["NodeCount", "ArtiCount", "DeploymentSpecCount", "CompCount"] {
        assert_eq!(count(&s, page, row), None, "{row}");
    }
}

#[test]
fn an_array_numbers_each_of_its_copies() {
    let mut s = session();
    let page = first_page(&s);
    let first = node(&mut s, page);
    let made = run(
        &mut s,
        "shape.array",
        json!({"ids": [first], "page": page, "rows": 1, "columns": 4, "row_spacing": 0, "column_spacing": 4,
            "between": "centers", "match_rotation": false}),
    );
    let names: Vec<String> = made["ids"].as_array().unwrap().iter().map(|id| shown(&s, page, u32::try_from(id.as_u64().unwrap()).unwrap())).collect();
    assert_eq!(names, ["Node2", "Node3", "Node4"]);
    assert_eq!(count(&s, page, "NodeCount"), Some(5.0));
}

#[test]
fn a_node_inside_a_pasted_group_takes_a_number_too() {
    let mut s = session();
    let page = first_page(&s);
    let a = node(&mut s, page);
    let b = drop_at(&mut s, page, "uml-deployment", "uml-deployment.node", 7.0);
    let group = number_of(&run(&mut s, "shape.group", json!({"ids": [a, b], "page": page})), "id");
    let pasted = paste_copy_of(&mut s, page, group);
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page), pasted).unwrap();
    let mut names: Vec<String> = doc.shape(&at).unwrap().children.iter().map(|m| shown_on(doc, page, m.id)).collect();
    names.sort();
    assert_eq!(names, ["Node3", "Node4"]);
    assert_eq!(count(&s, page, "NodeCount"), Some(5.0));
}

#[test]
fn a_move_to_another_page_keeps_the_name_and_a_copy_there_takes_the_pages_next() {
    let mut s = session();
    let page = first_page(&s);
    node(&mut s, page);
    let second = node(&mut s, page);
    let other = number_of(&run(&mut s, "page.add", json!({})), "id");
    let moved = first_of(&run(&mut s, "shape.transfer_page", json!({"ids": [second], "page": page, "to": other})));
    assert_eq!(shown(&s, other, moved), "Node2", "a moved shape keeps its name");
    assert_eq!(count(&s, other, "NodeCount"), None, "a move takes no number");
    let copied = first_of(&run(&mut s, "shape.transfer_page", json!({"ids": [moved], "page": other, "to": page, "copy": true})));
    assert_eq!(shown(&s, page, copied), "Node3", "a copy on the first page takes its next number");
}

#[test]
fn a_paste_into_another_drawing_takes_that_drawings_next_number() {
    let mut s = session();
    let page = first_page(&s);
    node(&mut s, page);
    let second = node(&mut s, page);
    run(&mut s, "edit.copy", json!({"ids": [second], "page": page}));
    let shapes = s.clipboard_fragment().unwrap().unwrap().fragment;
    let mut other = session();
    assert_eq!(other.receive_clipboard(ClipboardOffer::Shapes(&shapes)).unwrap(), Received::Replaced);
    let there = first_page(&other);
    let pasted = first_of(&run(&mut other, "edit.paste", json!({"page": there})));
    assert_eq!(shown(&other, there, pasted), "Node1");
    assert_eq!(count(&other, there, "NodeCount"), Some(2.0));
}

#[test]
fn a_drop_from_the_document_stencil_takes_a_number() {
    let mut s = session();
    let page = first_page(&s);
    node(&mut s, page);
    let listed = run(&mut s, "stencil.list", json!({"document": true}));
    let key = listed["stencils"][0]["masters"][0]["id"].clone();
    let dropped = number_of(&run(&mut s, "shape.drop", json!({"stencil": "document", "master": key, "x": 6.0, "y": 5.0, "page": page})), "id");
    assert_eq!(shown(&s, page, dropped), "Node2");
    assert_eq!(count(&s, page, "NodeCount"), Some(3.0));
}

#[test]
fn a_master_made_from_a_node_keeps_the_nodes_name() {
    let mut s = session();
    let page = first_page(&s);
    node(&mut s, page);
    node(&mut s, page);
    let third = node(&mut s, page);
    run(&mut s, "master.from_shapes", json!({"page": page, "shapes": [third], "name": "Three"}));
    let doc = s.document().unwrap();
    let master = doc.masters.iter().find(|m| m.name.as_deref() == Some("Three")).unwrap();
    let held: Vec<String> = master
        .shapes
        .iter()
        .filter_map(|shape| shape.text.as_ref())
        .map(|t| {
            t.parts
                .iter()
                .filter_map(|part| match part {
                    TextPart::Chars(c) => Some(c.to_string()),
                    TextPart::Fld { text, .. } => Some(text.to_string()),
                    _ => None,
                })
                .collect()
        })
        .collect();
    assert_eq!(held, ["Node3"]);
}

#[test]
fn the_counts_and_the_names_go_on_after_a_save_and_reopen() {
    for file in ["n.vsdx", "n.odg", "n.diacraft"] {
        let mut s = session();
        let page = first_page(&s);
        node(&mut s, page);
        node(&mut s, page);
        let dir = Dir::new();
        let path = dir.path(file);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = Session::new();
        run(&mut again, "file.open", json!({"path": path}));
        let page = first_page(&again);
        assert_eq!(count(&again, page, "NodeCount"), Some(3.0), "{file}");
        let next = node(&mut again, page);
        assert_eq!(shown(&again, page, next), "Node3", "{file}");
    }
}

// ---- cells a person or a file wrote -----------------------------------------------------------------------------------------------------------

#[test]
fn a_count_that_is_a_formula_is_read_and_left() {
    let mut s = session();
    let page = first_page(&s);
    add_node_count_row(&mut s, page);
    run(&mut s, "sheet.set_cell", json!({"page": page, "cell": "User.NodeCount", "formula": "GUARD(40)"}));
    let next = node(&mut s, page);
    assert_eq!(shown(&s, page, next), "Node40");
    assert_eq!(count(&s, page, "NodeCount"), Some(40.0));
}

#[test]
fn a_hostile_count_starts_at_one_and_never_stops_a_drop() {
    for (formula, name) in [("-5", "Node1"), ("0", "Node1"), ("\"many\"", "Node1"), ("2.9", "Node2"), ("1E30", "Node999999999")] {
        let mut s = session();
        let page = first_page(&s);
        add_node_count_row(&mut s, page);
        run(&mut s, "sheet.set_cell", json!({"page": page, "cell": "User.NodeCount", "formula": formula}));
        let next = node(&mut s, page);
        assert_eq!(shown(&s, page, next), name, "{formula}");
    }
}

#[test]
fn a_copy_whose_label_is_a_formula_keeps_it() {
    let mut s = session();
    let page = first_page(&s);
    let first = node(&mut s, page);
    run(&mut s, "sheet.set_cell", json!({"page": page, "id": first, "cell": "User.Label", "formula": "GUARD(9)"}));
    let pasted = paste_copy_of(&mut s, page, first);
    assert_eq!(shown(&s, page, pasted), "Node9");
    assert_eq!(count(&s, page, "NodeCount"), Some(2.0), "a label of its own takes no number");
}
