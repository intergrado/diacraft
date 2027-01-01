//! Which fields a refresh looks at.

use diacraft_doc::ShapeRef;

/// Which fields a refresh looks at.
#[derive(Clone, Copy, Debug)]
pub enum Scope<'a> {
    /// Every page.
    All,
    /// Every page, and of the fields only those that show the name of a page (`PAGENAME()`, `BKGPAGENAME()`): what a save that gave a page another name works out.
    PageNames,
    /// One page.
    Page(u32),
    /// These shapes of a page.
    Shapes(u32, &'a [u32]),
    /// These shapes of a page, where they are.
    Refs(u32, &'a [ShapeRef]),
    /// The shapes of a page that an edit made, where they are: a field that tells the time keeps the text it was made with.
    Made(u32, &'a [ShapeRef]),
}

impl Scope<'_> {
    /// Whether the refresh is for the fields that show the name of a page only ([`Scope::PageNames`]).
    pub(super) fn shows_names_only(&self) -> bool {
        matches!(self, Scope::PageNames)
    }

    /// Whether the refresh is of the shapes an edit made, which keep the time they were made with ([`Scope::Made`]).
    pub(super) fn keeps_the_making(&self) -> bool {
        matches!(self, Scope::Made(..))
    }
}
