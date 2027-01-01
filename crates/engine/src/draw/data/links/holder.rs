//! What holds a list of links: a shape, or a page itself, whose sheet has a `Hyperlink` section as a shape's has. The two are read and set alike, and each is named in the words of a refusal.

use diacraft_doc::{Document, SheetRef};

use super::{MAX_LINKS, MAX_READ_BYTES, MAX_ROWS, key};
use crate::draw::{Problem, require_page, require_shape};

/// What holds a list of links, for the words of a refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Holder {
    Shape,
    Page,
}

impl Holder {
    pub(super) fn of(sheet: &SheetRef) -> Holder {
        if matches!(sheet, SheetRef::Page(_)) { Holder::Page } else { Holder::Shape }
    }

    pub(super) fn too_many_rows(self, n: usize) -> Problem {
        Problem::failed(match self {
            Holder::Shape => format!("the shape's Hyperlink section has {n} rows, and at most {MAX_ROWS} are read"),
            Holder::Page => format!("the page's Hyperlink section has {n} rows, and at most {MAX_ROWS} are read"),
        })
    }

    pub(super) fn too_much_text(self) -> Problem {
        Problem::failed(match self {
            Holder::Shape => format!("the shape's links hold more text than is read at once: at most {MAX_READ_BYTES} bytes"),
            Holder::Page => format!("the page's links hold more text than is read at once: at most {MAX_READ_BYTES} bytes"),
        })
    }

    pub(super) fn too_many_links(self) -> Problem {
        Problem::failed(match self {
            Holder::Shape => format!("the shape has more than {MAX_LINKS} hyperlinks, and at most {MAX_LINKS} are read"),
            Holder::Page => format!("the page has more than {MAX_LINKS} hyperlinks, and at most {MAX_LINKS} are read"),
        })
    }

    pub(super) fn holds_at_most(self) -> Problem {
        Problem::bad(match self {
            Holder::Shape => format!("a shape holds at most {MAX_LINKS} hyperlinks"),
            Holder::Page => format!("a page holds at most {MAX_LINKS} hyperlinks"),
        })
    }

    pub(super) fn no_link_named(self, name: &str) -> Problem {
        let name = crate::error::shown(name);
        Problem::bad(match self {
            Holder::Shape => format!("the shape has no link named {name}"),
            Holder::Page => format!("the page has no link named {name}"),
        })
    }

    pub(super) fn no_link(self) -> Problem {
        Problem::failed(match self {
            Holder::Shape => "the shape has no hyperlink",
            Holder::Page => "the page has no hyperlink",
        })
    }

    pub(super) fn went_away(self) -> Problem {
        Problem::failed(match self {
            Holder::Shape => "the shape went away",
            Holder::Page => "the page went away",
        })
    }
}

/// The sheet whose links are meant: shape `id` of page `page`, or the page itself with no `id`.
pub(super) fn sheet_of(doc: &Document, page: u32, id: Option<u32>) -> Result<SheetRef, Problem> {
    match id {
        Some(id) => require_shape(doc, page, id).map(SheetRef::Shape),
        None => require_page(doc, page).map(|()| SheetRef::Page(page)),
    }
}

/// Whether page `page` holds a link of its own, as the window asks in each frame: a look at its rows, and at none of its shapes.
pub fn page_has_links(doc: &Document, page: u32) -> bool {
    doc.page(page).and_then(|page| page.sheet.section(&key())).is_some_and(|section| !section.del && section.rows.iter().any(|row| !row.del))
}
