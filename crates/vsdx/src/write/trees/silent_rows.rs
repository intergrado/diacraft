//! The rows of a part's list of connections that glue nothing, put back among the rows that the model has (`read/finish/set_apart.rs`): the list in the part's bytes holds them all, so the
//! patch of the part counts them all.

use diacraft_doc::formula_glue::CONNECTS_KEY;
use diacraft_doc::{Connect, Connects, Ext, Kept, RawNode};
use diacraft_opc::xml::El;

use crate::read::shape::connect;

/// `rows` with the rows that `kept`, what the list keeps, holds as elements, each at its place.
pub(super) fn with_silent(rows: Connects, kept: Option<&Kept>) -> Connects {
    let Some(kept) = kept else { return rows };
    let mut silent = kept.kept.iter().filter_map(|placed| Some((placed.after as usize, row_of(&placed.node)?))).peekable();
    if silent.peek().is_none() {
        return rows;
    }
    let mut all = Vec::new();
    for (place, row) in rows.iter().enumerate() {
        while let Some((_, kept)) = silent.next_if(|(after, _)| *after <= place) {
            all.push(kept);
        }
        all.push(row.clone());
    }
    all.extend(silent.map(|(_, row)| row));
    Connects::from_vec(all)
}

/// `rows` and what `ext` keeps as a read holds them before it sets apart the rows that glue nothing: those rows among the others, and no longer kept. `None` where none is kept.
///
/// DiaCraft's carried data is matched with a page or master in that form, by a stamp and by the places of the rows, so the writer makes both of that form too.
pub(crate) fn as_the_file_holds<T: Default + Clone + PartialEq>(rows: &Connects, ext: &Ext<T>) -> Option<(Connects, Ext<T>)> {
    let list = &ext.get()?.vsdx.0;
    let at = list.iter().position(|(key, _)| &**key == CONNECTS_KEY)?;
    let (_, held) = list.get(at)?;
    let mut others = Kept { raw: held.raw.clone(), ..Kept::default() };
    let mut silent = 0u32;
    for placed in held.kept.iter() {
        if row_of(&placed.node).is_some() {
            silent = silent.saturating_add(1);
        } else {
            // A node's place counts the rows before it, and each row that went before it was one of them.
            others.kept.push(placed.after.saturating_add(silent), placed.node.clone());
        }
    }
    if silent == 0 {
        return None;
    }
    let all = with_silent(rows.written(), Some(held));
    let mut ext = ext.clone();
    let list = &mut ext.make_mut().vsdx.0;
    if others.raw.is_empty() && others.kept.is_empty() {
        // The reader keeps no empty entry: this one was made for the rows that were set apart.
        list.remove(at);
    } else if let Some((_, held)) = list.get_mut(at) {
        *held = others;
    }
    Some((all, ext))
}

/// The row that a kept element is, as the reader reads one; `None` for anything that is no row.
fn row_of(node: &RawNode) -> Option<Connect> {
    let RawNode::Element(el) = node else { return None };
    if &*el.name != "Connect" {
        return None;
    }
    let attrs = el.attrs.iter().map(|(name, value)| (name.to_owned(), value.to_owned())).collect();
    connect(&El { name: "Connect".to_owned(), attrs, children: Vec::new() })
}
