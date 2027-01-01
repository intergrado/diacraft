//! The technical details of the standard in a file that is written: each vector's details by hand, as a drawing holds them.

mod calls;
mod copies;
mod hostile;
mod law;
mod maker;
mod opened;
mod places;
mod ports;
mod references;
mod roles;
mod roots;
mod triggers;
mod types;
mod vectors;

use std::sync::Arc;

use diacraft_bpmn::model::{NamedRoot, Part, Root, RootRef, same};
use diacraft_bpmn::write::Details;
use diacraft_container::xml::{El, Node as Child, parse};

use super::make::{self, event, flow, key, node, nodes, one_process, shape, task, text};
use super::model::{File, Gateway, Key, Node, NodeKind, Of, Position, Repeats, Scope, Settings, Task, Trigger, Work};
use super::{all, by_id, root, try_written};

/// The details `text`, an element called `details`, which stand on `of`.
fn details(of: Of, text: &str) -> Part {
    Part { details: Some(parse(text.as_bytes()).unwrap()), ..Part::new(of) }
}

/// An entry of `parts` that names root elements, each by an id and its place in the file.
fn entry(parts: Vec<Part>, names: &[(&str, usize)]) -> Settings {
    Settings { parts, names: names.iter().map(|(id, place)| NamedRoot { id: text(id), root: RootRef::Place(*place) }).collect() }
}

fn held(parts: Vec<Part>, names: &[(&str, usize)]) -> Arc<Settings> {
    Arc::new(entry(parts, names))
}

/// The root element `el`, which names others as an entry does.
fn rooted(el: &str, names: &[(&str, usize)]) -> Root {
    let part = details(Of::Root, &format!("<details>{el}</details>"));
    let id = parse(el.as_bytes()).unwrap().attr("id").map(text).unwrap_or_default();
    Root { id, settings: entry(vec![part], names), is_of_document: false }
}

/// [`rooted`], one that nothing drawn leads to.
fn of_document(el: &str, names: &[(&str, usize)]) -> Root {
    Root { is_of_document: true, ..rooted(el, names) }
}

/// The text of `file` and what is told of its details. The words of what is told name no value of one, and the reader opens the file.
fn kept(file: &File) -> (String, Details) {
    let written = try_written(file).unwrap();
    assert!(!format!("{:?}", written.details).contains("s3cret"));
    diacraft_bpmn::read(&written.bytes, 1 << 28).unwrap();
    (String::from_utf8(written.bytes).unwrap(), written.details)
}

/// `node` with the details `text` on `of`, which name the root elements at `names`.
fn with(mut node: Node, of: Of, text: &str, names: &[(&str, usize)]) -> Node {
    node.common.settings = held(vec![details(of, text)], names);
    node
}

/// An event that waits for or sends what `trigger` says, with the details `text` on its definition.
fn told(shape: u32, position: Position, trigger: Trigger, text: &str, names: &[(&str, usize)]) -> Node {
    with(node(shape, "", event(position, &[trigger])), Of::Definition { n: 1, kind: trigger }, text, names)
}
