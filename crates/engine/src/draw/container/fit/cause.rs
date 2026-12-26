//! Why containers are fitted.

use diacraft_doc::Document;

/// Why containers are fitted.
#[derive(Clone, Copy)]
pub(in crate::draw::container) enum Cause<'a> {
    /// A person asked for it, Fit to Contents: each container named becomes the box that just holds its members, whatever its setting says.
    Asked,
    /// An edit of the drawing, which is as it was before the edit: each container follows its own setting.
    Edit(&'a Document),
}
