//! What a scene's read of a page depends on besides the shapes.

use std::sync::Arc;

use diacraft_engine::doc::{Document, Master, SharedVec, Style};

use super::among::Among;

/// What a scene's read of a page depends on besides the shapes: the page and its unit, the list the scene's own shapes are in, whether every group's members are read, and the lists of
/// masters and styles that the cells are inherited through.
pub(super) struct Stamp {
    page: u32,
    per_inch: f64,
    pub(super) all_members: bool,
    among: Among,
    masters: SharedVec<Arc<Master>>,
    styles: SharedVec<Arc<Style>>,
}

impl Stamp {
    /// What a read of the shapes in the list `among` of page `page` of `doc`, whose unit is `per_inch`, depends on.
    pub(super) fn of(doc: &Document, page: u32, per_inch: f64, all_members: bool, among: &Among) -> Stamp {
        Stamp { page, per_inch, all_members, among: among.clone(), masters: doc.masters.clone(), styles: doc.styles.clone() }
    }

    /// Whether what was read under this stamp is what is read under `now`: the same page and unit, the same masters and styles (the very lists), and members read the same way.
    pub(super) fn fits(&self, now: &Stamp) -> bool {
        self.page == now.page
            && self.per_inch.to_bits() == now.per_inch.to_bits()
            && self.all_members == now.all_members
            && self.among.carries_as(&now.among)
            && self.masters.is_same_list_as(&now.masters)
            && self.styles.is_same_list_as(&now.styles)
    }
}
