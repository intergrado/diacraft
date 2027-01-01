//! The other way to make a page or master part, for the tests that hold the text of a part that is written shape by shape to it: one tree of the whole part, and then its text.

use diacraft_opc::xml::{El, Node};

use super::ContentPart;
use crate::write::R;
use crate::write::from_model::model::root_el;
use crate::write::trees::build::{ForeignR, PartRoom, connect_row, element_with_kept, shapes_el_with};
use crate::write::trees::parts::Tree;

/// The text of the part made from its tree, when a test asks for the parts to be made so (`work::from_trees`).
pub(super) fn from_a_tree(content: &ContentPart<'_>, part: &str) -> Option<R<Vec<u8>>> {
    crate::work::makes_trees().then(|| tree(content).and_then(|tree| tree.bytes(part)))
}

fn tree(content: &ContentPart<'_>) -> R<Tree> {
    crate::work::part_text(0);
    let _room = PartRoom::enter_by_shape(0, 0);
    let _r = ForeignR::enter(content.root_kept);
    let mut typed: Vec<Node> = Vec::new();
    if !content.shapes.is_empty() || content.shapes_kept.is_some() {
        typed.push(Node::El(shapes_el_with(content.shapes, 0, content.shapes_kept)?));
    }
    if !content.connects.is_empty() || content.connects_kept.is_some() {
        typed.push(Node::El(connects(content)?));
    }
    let root = root_el(content.root, content.preserve, typed, content.root_kept)?;
    crate::work::part_text(0);
    Ok(Tree::new(root))
}

fn connects(content: &ContentPart<'_>) -> R<El> {
    let rows = content.connects.iter().map(|connect| connect_row(connect).map(Node::El)).collect::<R<Vec<Node>>>()?;
    element_with_kept("Connects", Vec::new(), rows, content.connects_kept)
}
