//! What a double click on a shape does, as its `EventDblClick` says.
//!
//! The cell is read where the shape or its master holds it and **never worked out** ([`ClickChoice`]). A **group** whose cell calls `OPENGROUPWIN()` opens in a window of its own, where
//! its members are edited alone ([`DoubleClick::GroupWindow`]). On a shape that is no group the call does nothing and says nothing. Help of a file and a macro are none of DiaCraft's:
//! a cell that asks for help says so ([`NO_HELP_FILES`]), and a value of 0 does nothing.
//!
//! A cell with no formula, `DEFAULTEVENT()`, a macro, an OLE verb and a custom formula are the default: an off-page reference with a link to a page that is there follows it
//! ([`DoubleClick::FollowLink`]), and any other shape has its text edited ([`DoubleClick::EditText`]). With no cell, or `DEFAULTEVENT()`, a group that a person or a
//! file made opens no text ([`DoubleClick::ShutGroup`], `plain_group`).

mod click_choice;
mod plain_group;

pub use click_choice::ClickChoice;
pub use click_choice::MOST_HELP;

use diacraft_doc::{Document, Owner, Resolver, ShapeType, SheetRef};

use self::plain_group::is_plain_group;
use crate::draw::page::off_page;

/// What the status bar says when a double click asks for help of a file.
pub const NO_HELP_FILES: &str =
    crate::said!("Double clicking this shape asks for help in a file, and DiaCraft opens no help file of a drawing, so nothing was opened.");

/// What a double click on a shape comes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DoubleClick {
    /// The default: the shape's text is edited (the shape's own words, or the member that holds them: `IsTextEditTarget`).
    EditText,
    /// The cell calls `OPENGROUPWIN()` on a group: the group opens in a window of its own.
    GroupWindow,
    /// Nothing opens and nothing is said: a value of 0, or `OPENGROUPWIN()` on a shape that is no group.
    Nothing,
    /// The default on a group that a person or a file made: its text stays shut, and a link of the member under the pointer is followed.
    ShutGroup,
    /// An off-page reference with a link to a page or a shape of this drawing that is there: the link is followed ([`followed_link`]) and no text box opens.
    FollowLink,
    /// The shape's ShapeSheet opens.
    OpenSheet,
    /// The cell asks for help of a file: nothing opens, and [`NO_HELP_FILES`] is said.
    Help,
    /// The page `name` is shown, in a new window of the drawing when `new_window`.
    Page { name: String, new_window: bool },
}

/// The name of the hyperlink row a double click on the off-page reference `id` of page `page` follows, `None` for every other shape and for one with no link to a page that is there.
pub fn followed_link(doc: &Document, page: u32, id: u32) -> Option<String> {
    off_page::followed_link(doc, page, id)
}

/// What a double click on shape `id` of page `page` does. A shape the page does not have is the default.
pub fn on_double_click(doc: &Document, page: u32, id: u32) -> DoubleClick {
    if let Some(does) = set_by_cell(doc, page, id) {
        return does;
    }
    if followed_link(doc, page, id).is_some() { DoubleClick::FollowLink } else { DoubleClick::EditText }
}

/// What the cell of shape `id` asks for when it is not the default.
fn set_by_cell(doc: &Document, page: u32, id: u32) -> Option<DoubleClick> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    let group = doc.shape(&at)?.kind == ShapeType::Group;
    match ClickChoice::read(&Resolver::new(doc), &SheetRef::Shape(at.clone())) {
        ClickChoice::GroupWindow => Some(if group { DoubleClick::GroupWindow } else { DoubleClick::Nothing }),
        ClickChoice::Nothing => Some(DoubleClick::Nothing),
        ClickChoice::EditText => Some(DoubleClick::EditText),
        ClickChoice::Sheet => Some(DoubleClick::OpenSheet),
        ClickChoice::Help(_) => Some(DoubleClick::Help),
        ClickChoice::Page { name, new_window } => Some(DoubleClick::Page { name, new_window }),
        ClickChoice::Default => is_plain_group(doc, &at).then_some(DoubleClick::ShutGroup),
        ClickChoice::OleVerb | ClickChoice::Macro | ClickChoice::Custom => None,
    }
}
