//! The group a window shows alone, and the box its view was last fitted to.

use diacraft_engine::doc::{Document, Owner, ShapeType};
use diacraft_engine::shown;
use egui::Rect;

use crate::canvas::view::View;
use crate::edit::geom::P;

/// The most characters of a group's name that a title shows.
const NAME_MOST: usize = 64;

/// The group a window shows alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ShownGroup {
    page: u32,
    id: u32,
    /// The box round the members when the window was last fitted to them, in paper inches: the lower left corner and the upper right one. An edit does not change it, so that nothing jumps.
    around: (P, P),
}

impl ShownGroup {
    /// The group `id` of `page`, fitted to `around`.
    pub(super) fn new(page: u32, id: u32, around: (P, P)) -> ShownGroup {
        ShownGroup { page, id, around }
    }

    /// The page the group is on.
    pub(crate) fn page(&self) -> u32 {
        self.page
    }

    /// The group's `ID`.
    pub(crate) fn id(&self) -> u32 {
        self.id
    }

    /// The same group, fitted to `around` from now on.
    pub(super) fn fitted_to(self, around: (P, P)) -> ShownGroup {
        ShownGroup { around, ..self }
    }

    /// The same group after its page was carried by `(dx, dy)` paper inches, with the box it was fitted to.
    pub(in crate::window::drawing_views) fn carried(self, (dx, dy): P) -> ShownGroup {
        let moved = |(x, y): P| (x + dx, y + dy);
        ShownGroup { around: (moved(self.around.0), moved(self.around.1)), ..self }
    }

    /// The lower left corner of the box the window is fitted to.
    pub(crate) fn corner(&self) -> P {
        self.around.0
    }

    /// The size of the box the window is fitted to, in the place of the page's.
    pub(crate) fn size(&self) -> (f64, f64) {
        let ((left, bottom), (right, top)) = self.around;
        (right - left, top - bottom)
    }

    /// The view that shows the box in the drawing area `area`, by the rule that fits a page.
    pub(crate) fn fit(&self, area: Rect) -> View {
        self.placed(View::fit_page(area, self.size()))
    }

    /// The view that makes the box as wide as the drawing area `area`, at its top: Page Width, the box in the place of the page.
    pub(crate) fn fit_width(&self, area: Rect) -> View {
        self.placed(View::fit_width(area, self.size()))
    }

    /// `view`, made for a page of the box's size, moved to where the box is.
    fn placed(&self, view: View) -> View {
        let (left, bottom) = self.around.0;
        View { center: (view.center.0 + left, view.center.1 + bottom), ..view }
    }

    /// Whether the drawing still has the group, and it is one.
    pub(super) fn is_there(&self, doc: &Document) -> bool {
        is_group(doc, self.page, self.id)
    }

    /// The group's name in `doc`, for a title: its own, else that of its master, else `Group.` and its `ID`.
    pub(crate) fn title(&self, doc: Option<&Document>) -> String {
        doc.and_then(|doc| self.name(doc)).unwrap_or_else(|| format!("Group.{}", self.id))
    }

    fn name(&self, doc: &Document) -> Option<String> {
        let shape = doc.shape(&doc.find_shape(Owner::Page(self.page), self.id)?)?;
        let own = [shape.name.as_deref(), shape.name_u.as_deref()];
        let master = shape.master.and_then(|master| doc.master(master));
        let masters = master.into_iter().flat_map(|master| [master.name.as_deref(), master.name_u.as_deref()]);
        let name = own.into_iter().chain(masters).flatten().map(str::trim).find(|name| !name.is_empty())?;
        Some(shown(name, NAME_MOST))
    }
}

/// Whether the shape `id` of `page` is a group.
pub(crate) fn is_group(doc: &Document, page: u32, id: u32) -> bool {
    let shape = doc.find_shape(Owner::Page(page), id).and_then(|at| doc.shape(&at));
    shape.is_some_and(|shape| shape.kind == ShapeType::Group || !shape.children.is_empty())
}
