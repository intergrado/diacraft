//! What one shape, or a page itself, gains when links are added.

use diacraft_doc::{CellAddr, CellEdit, Document, RowKey, SheetRef, Value};

use super::{Link, LinkSpec, fresh_name};
use crate::draw::link_page_ref::sub_address_edit;
use crate::draw::row_names;

/// What one shape, or the page itself, gains in an add, worked out before anything is written.
pub(super) struct Gain {
    sheet: SheetRef,
    /// The name of each new row, in the order of the links given.
    pub(super) names: Vec<String>,
    /// The rows it has that are its default, whose `Default` a new default link clears.
    defaults: Vec<String>,
}

impl Gain {
    /// What `sheet`, which holds the links `current`, gains from `count` new links.
    pub(super) fn of(doc: &Document, sheet: SheetRef, current: &[Link], count: usize) -> Gain {
        let taken = row_names::taken_on(doc, &sheet, "Hyperlink", current.iter().map(|l| l.name.as_str()));
        let mut names: Vec<String> = Vec::with_capacity(count);
        for _ in 0..count {
            let name = fresh_name(&taken, &names);
            names.push(name);
        }
        Gain { sheet, names, defaults: current.iter().filter(|l| l.default).map(|l| l.name.clone()).collect() }
    }

    /// The cells the gain writes: the `Default` of the old default rows cleared when a new link is the default, and each new row's cells, the three the dialog shows always and
    /// the others when they hold something.
    pub(super) fn writes(&self, doc: &Document, specs: &[LinkSpec], takes_default: bool, writes: &mut Vec<(SheetRef, CellAddr, CellEdit)>) {
        let mut put = |name: &str, cell: &str, edit: CellEdit| {
            writes.push((self.sheet.clone(), CellAddr::in_row("Hyperlink", None, RowKey::name(name), cell), edit));
        };
        let text_edit = |text: &str| CellEdit::Value(Value::from_text(text));
        if takes_default {
            for name in &self.defaults {
                put(name, "Default", text_edit("0"));
            }
        }
        for (spec, name) in specs.iter().zip(&self.names) {
            let text = |t: &Option<String>| t.clone().unwrap_or_default();
            put(name, "Description", text_edit(&text(&spec.description)));
            put(name, "Address", text_edit(&text(&spec.address)));
            put(name, "SubAddress", sub_address_edit(doc, &text(&spec.address), &text(&spec.sub_address)));
            for (cell, value) in [("ExtraInfo", &spec.extra_info), ("Frame", &spec.frame)] {
                if let Some(value) = value.as_deref().filter(|v| !v.is_empty()) {
                    put(name, cell, text_edit(value));
                }
            }
            for (cell, on) in [("NewWindow", spec.new_window), ("Default", spec.default), ("Invisible", spec.invisible)] {
                if on == Some(true) {
                    put(name, cell, text_edit("1"));
                }
            }
        }
    }
}
