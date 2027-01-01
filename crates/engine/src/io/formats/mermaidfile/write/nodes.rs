//! Which shapes of a page are nodes, and of what form.

use std::collections::HashMap;

use diacraft_doc::{CellAddr, Document, RowKey, ShapeType, SheetRef};
use diacraft_mermaid::Form;

use super::super::nodes::KEPT_SHAPE;
use super::forms::{BOX, of_kept, of_master};
use super::walk::Seen;
use crate::draw::Reader;
use crate::stencil::builtin_of_master;

/// What is known of a shape beside what it says.
#[derive(Clone, Copy)]
pub(super) struct Facts {
    /// A connector glued to it joins it to another shape.
    pub(super) is_joined: bool,
    /// It is an item of a list.
    pub(super) is_item: bool,
    /// Nothing of its words is shown.
    pub(super) is_blank: bool,
}

/// What a two-dimensional shape is in a flowchart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Node {
    /// A node in this form. A box is a shape that a flowchart has no form for.
    Shown { form: Form, is_box: bool },
    /// Left out, counted in this class.
    LeftOut(&'static str),
}

/// The built-in master each master of the drawing stands for, worked out once for each.
pub(super) type Masters = HashMap<u32, Option<&'static str>>;

/// The built-in master the shape of `seen` is an instance of.
pub(super) fn builtin(doc: &Document, seen: &Seen<'_>, masters: &mut Masters) -> Option<&'static str> {
    let master = seen.shape.master?;
    *masters.entry(master).or_insert_with(|| doc.master(master).and_then(|held| builtin_of_master(held)).map(|spec| spec.id))
}

/// What the two-dimensional shape of `seen`, an instance of the built-in master `builtin`, is in a flowchart.
pub(super) fn node_of(reader: &Reader<'_>, seen: &Seen<'_>, builtin: Option<&'static str>, facts: Facts) -> Node {
    let sheet = SheetRef::Shape(seen.at.clone());
    let form = kept(reader, &sheet).and_then(|name| of_kept(&name, builtin, seen.shape.master.is_some())).or_else(|| builtin.and_then(of_master));
    match form {
        Some(form) if !facts.is_item || facts.is_joined => Node::Shown { form, is_box: false },
        _ if facts.is_joined => Node::Shown { form: BOX, is_box: true },
        _ if facts.is_item => Node::LeftOut("mermaid_write_shape_left_out"),
        _ if seen.shape.kind == ShapeType::Foreign => Node::LeftOut("mermaid_write_picture_left_out"),
        _ if facts.is_blank => Node::LeftOut("mermaid_write_shape_left_out"),
        // No fill and no line: words that stand alone.
        _ if reader.number(&sheet, "FillPattern") == 0.0 && reader.number(&sheet, "LinePattern") == 0.0 => {
            Node::LeftOut("mermaid_write_text_left_out")
        }
        _ => Node::Shown { form: BOX, is_box: true },
    }
}

/// The short name the reader wrote on the shape, when it holds one.
fn kept(reader: &Reader<'_>, sheet: &SheetRef) -> Option<String> {
    let addr = CellAddr::in_row("User", None, RowKey::name(KEPT_SHAPE), "Value");
    let found = reader.resolver().resolve(sheet, &addr)?;
    reader.worked().text_of(sheet, &addr, &found)
}
