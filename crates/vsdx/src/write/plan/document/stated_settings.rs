//! The `DocumentSettings` a save into a file writes where it makes the unknown elements of the document anew.

use diacraft_doc::{DEFAULT_STYLES, Document, RawNode, local_name as local};
use diacraft_opc::xml::{El, Node};
use diacraft_sheetxml::passthrough::to_tree;

use crate::ns::Scope;
use crate::write::beside_pages::settings::place_for;

/// The name of the element.
const SETTINGS: &str = "DocumentSettings";

/// The `DocumentSettings` the file's root holds, when it holds one.
pub(super) fn filed(root: &El, sc: &Scope) -> Option<El> {
    root.children.iter().find_map(|node| match node {
        Node::El(el) if sc.enter(el).is(el, SETTINGS) => Some(el.clone()),
        _ => None,
    })
}

/// Gives `root`, whose unknown elements are now the drawing's, the settings to write. **What the file states and neither the baseline nor the drawing says stays**, and is no edit: the attributes and
/// the empty list of angles that the first save of a new drawing states, which the drawing in the session does not hold. `filed` is the file's element before.
pub(super) fn keep(root: &mut El, sc: &Scope, filed: El, base: &Document, doc: &Document) {
    let at = root.children.iter().position(|node| matches!(node, Node::El(el) if sc.enter(el).is(el, SETTINGS)));
    let made = merged(filed, sc, held(base).as_ref(), held(doc).as_ref()).map(Node::El);
    match (at, made) {
        (Some(at), Some(made)) => {
            if let Some(slot) = root.children.get_mut(at) {
                *slot = made;
            }
        }
        (Some(at), None) => {
            root.children.remove(at);
        }
        (None, Some(made)) => root.children.insert(0, made),
        (None, None) => {}
    }
}

/// Brings the default styles that the file states, and neither the baseline nor the drawing says, to the drawing's ([`Document::default_style`]): the first save of a new drawing stated them, and a theme
/// was chosen or taken back since.
pub(super) fn follow_the_styles(root: &mut El, sc: &Scope, base: &Document, doc: &Document) {
    let (was, now) = (held(base), held(doc));
    let says = |el: &Option<El>, name: &str| el.as_ref().is_some_and(|el| el.attr(name).is_some());
    let style = doc.default_style().to_string();
    let settings = root.children.iter_mut().find_map(|node| match node {
        Node::El(el) if sc.enter(el).is(el, SETTINGS) => Some(el),
        _ => None,
    });
    let Some(settings) = settings else { return };
    for (name, value) in &mut settings.attrs {
        if DEFAULT_STYLES.contains(&name.as_str()) && !says(&was, name) && !says(&now, name) {
            value.clone_from(&style);
        }
    }
}

/// The element the model holds.
fn held(doc: &Document) -> Option<El> {
    doc.passthrough.iter().find_map(|placed| match &placed.node {
        RawNode::Element(el) if local(&el.name) == SETTINGS => Some(to_tree(el)),
        _ => None,
    })
}

/// Whether `el` has a child element called `name`.
fn has_child(el: &El, name: &str) -> bool {
    el.children.iter().any(|node| matches!(node, Node::El(child) if local(&child.name) == name))
}

/// The element for the file, from the file's (`filed`), the baseline's (`was`) and the drawing's (`now`): the file's where the drawing changed nothing, else the drawing's with what only the file states.
fn merged(filed: El, sc: &Scope, was: Option<&El>, now: Option<&El>) -> Option<El> {
    if was == now {
        return Some(filed);
    }
    let mut out = now.cloned().unwrap_or_else(|| El { name: filed.name.clone(), ..El::default() });
    for (name, value) in &filed.attrs {
        if was.is_none_or(|was| was.attr(name).is_none()) && out.attr(name).is_none() {
            out.attrs.push((name.clone(), value.clone()));
        }
    }
    let inner = sc.enter(&filed);
    for node in &filed.children {
        let Node::El(child) = node else { continue };
        let name = local(&child.name);
        if was.is_none_or(|was| !has_child(was, name)) && !has_child(&out, name) {
            let at = place_for(&out.children, &inner, name);
            out.children.insert(at, node.clone());
        }
    }
    (now.is_some() || !out.attrs.is_empty() || out.children.iter().any(|node| matches!(node, Node::El(_)))).then_some(out)
}
