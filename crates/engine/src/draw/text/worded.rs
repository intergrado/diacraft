//! `docs/commands/shapes.md` "Delete": a connector with words of its own goes with no shape it is glued to. Words of its own are a character or a field that a person or a file put on
//! this very shape, hidden by `HideText` or not. A shape that holds no more than its master's characters and fields (as a drop copies them into a dimension line) has none, and a label that is a
//! shape of its own is no word of the connector.

use diacraft_doc::{Resolver, ShapeRef};

use super::text_edit::{TextView, master_parts, view_of};

/// Where the fields of a text stand and which rows they are, without what they show.
fn fields_of(view: &TextView) -> Vec<(usize, u32)> {
    view.fields.iter().map(|field| (field.at, field.ix)).collect()
}

/// Whether the shape at `at` holds words of its own.
pub(in crate::draw) fn has_words(res: &Resolver<'_>, at: &ShapeRef) -> bool {
    let Some(own) = res.shape(at).and_then(|shape| shape.text.as_deref()) else { return false };
    let own = view_of(&own.parts);
    if own.chars.is_empty() && own.fields.is_empty() {
        return false;
    }
    let Some(master) = master_parts(res, at) else { return true };
    let master = view_of(master);
    own.chars != master.chars || fields_of(&own) != fields_of(&master)
}
