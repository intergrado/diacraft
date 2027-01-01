//! The style sheets of a drawing as Define Styles has them: what each includes, what it is based on and whether it is hidden.

mod apply;
mod change;
mod delete;
mod format;
mod held_root;
mod list;

pub use format::sample_of;

pub(crate) use apply::apply_style;
pub(crate) use change::{StyleChange, add_style, change_style};
pub(crate) use delete::delete_style;
pub(crate) use format::format_style;
pub(crate) use list::list_styles;

use diacraft_calc::CellAddress;
use diacraft_doc::{CellAddr, Document, Family, Links, SheetRef, Style};

use crate::draw::Problem;

/// The most shapes of a drawing's pages and masters walked for the users of a style; a drawing with more is refused, with nothing changed.
pub(crate) const MAX_SHAPES_WALKED: usize = 4_000_000;

/// The flag cell of each family a style may include.
const INCLUDES: [(Family, &str); 3] = [(Family::Text, "EnableTextProps"), (Family::Line, "EnableLineProps"), (Family::Fill, "EnableFillProps")];

/// The cell that keeps a style out of the Style dialog.
const HIDDEN: &str = "HideForApply";

/// The style sheet of `id`, or why there is none.
pub(crate) fn require_style(doc: &Document, id: u32) -> Result<&Style, Problem> {
    doc.styles.iter().find(|style| style.id == id).map(|style| &**style).ok_or_else(|| Problem::bad(format!("there is no style {id}")))
}

/// The style a style is based on: the line's, else the fill's, else the text's (a file may give each its own).
pub(crate) fn based_on(links: Links) -> Option<u32> {
    links.line.or(links.fill).or(links.text)
}

/// Works out what reads the cells `written` on the sheets no page holds, and the pages, after a change of the styles.
fn work_out(doc: &mut Document, before: &Document, written: Vec<CellAddress>) -> Result<(), Problem> {
    crate::draw::sheet::work_out_cells(doc, before, written)
}

/// The address of a cell of style `id`, for [`work_out`].
fn style_cell(id: u32, name: &str) -> CellAddress {
    CellAddress::new(SheetRef::Style(id), CellAddr::direct(name))
}
