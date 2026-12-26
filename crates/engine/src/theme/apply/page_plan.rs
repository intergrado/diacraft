//! What planning one page for a theme found.

use super::super::figure_groups::Reached;
use super::super::masters::Families;
use super::super::structures::Asked;
use super::ShapeEdit;
use super::standing::Standing;

/// What planning a page found: the shapes that need an edit, in document order, how many shapes on a locked layer it passed over, the masters' shapes those
/// read through, what the shapes that follow the style already stand for, the places of the groups the theme reaches with the families it reaches them for, and the structures that are to take its calls.
pub(super) struct PagePlan {
    pub(super) page: u32,
    pub(super) plan: Vec<ShapeEdit>,
    pub(super) locked: usize,
    pub(super) theme_locked: usize,
    pub(super) held: Families,
    pub(super) standing: Standing,
    pub(super) figures: Vec<(Vec<u32>, Reached)>,
    pub(super) asked: Asked,
}
