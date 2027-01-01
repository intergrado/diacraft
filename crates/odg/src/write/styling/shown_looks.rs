//! What the shapes of a drawing show that their own cells do not say, as the caller of a save works it out: this crate reads the cells of a shape as they are and resolves no theme.

mod shown_gradient;

pub use shown_gradient::{OutlineBoxes, ShownGradient};

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Owner, Sheet};

/// The looks of the shapes that show one, by the `ID` of the page and of the shape.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShownLooks {
    /// The effect cells an extrusion is made from, as constants.
    pub effects: HashMap<(u32, u32), Arc<Sheet>>,
    /// The gradient a fill is, whatever says it: the shape's own rows, those of its master or its style, a theme, or a fill pattern of 25 to 40.
    pub gradients: HashMap<(u32, u32), ShownGradient>,
    /// The gradient of the fill of the figure that a group draws itself ([`crate::WriteOptions::group_figures`]), by the `ID`s of the page and of the group.
    pub figures: HashMap<(u32, u32), ShownGradient>,
}

/// What the shapes show of the effect cells and of a gradient, by the `ID` of the page and of the shape ([`crate::WriteOptions::shown_effects`]).
pub type ShownEffects = Arc<ShownLooks>;

impl ShownLooks {
    /// What is known of the shape `at`, by the `ID` of its page and its own.
    pub fn of(&self, at: (u32, u32)) -> (Option<&Arc<Sheet>>, Option<&ShownGradient>) {
        (self.effects.get(&at), self.gradients.get(&at))
    }

    /// The boxes of the filled outline of the shape `id` of `owner`, where they are told.
    pub(crate) fn outline(&self, owner: Owner, id: u32) -> Option<OutlineBoxes> {
        let Owner::Page(page) = owner else { return None };
        self.gradients.get(&(page, id))?.outline
    }
}
