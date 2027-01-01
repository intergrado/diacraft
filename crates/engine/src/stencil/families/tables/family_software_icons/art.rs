//! **What each master draws** (M18): a published Tabler definition, one with a mark of DiaCraft's own, or DiaCraft's own
//! drawing, each made into the Icons family's [`Glyph`] (runs of lines and curves in shares of a square, y up, with the width of
//! their one stroke), which the finisher fits to the master's box.

use crate::iconset::IconDef;
use crate::stencil::art::{self, Drawing};
use crate::stencil::family_icons::art::{Art, Glyph, Pen};

/// The art of a master.
#[derive(Clone, Copy, Debug)]
pub(super) enum Pic {
    /// A published Tabler icon, unchanged.
    Tabler(&'static IconDef),
    /// A published icon with a mark of DiaCraft's own drawn over it on the same grid.
    Over(&'static IconDef, fn(&mut Pen)),
    /// DiaCraft's own drawing, on the set's 24 by 24 grid with its stroke.
    Own(fn(&mut Pen)),
    /// DiaCraft's own drawing of `assets/stencil-art/`, with areas over one another (`stencil::art`).
    Drawing,
}

impl Pic {
    /// The drawing of the master `id`, where its picture is one.
    pub(super) fn drawing(&self, id: &str) -> Option<&'static Drawing> {
        if matches!(self, Pic::Drawing) { art::of(id) } else { None }
    }

    /// The picture the master draws, of no run for a drawing that is no glyph.
    pub(super) fn glyph(&self) -> Glyph {
        match *self {
            Pic::Tabler(def) => Art::Tabler(def).glyph(),
            Pic::Over(def, mark) => {
                let mut glyph = Art::Tabler(def).glyph();
                glyph.runs.extend(Art::Own(mark).glyph().runs);
                glyph
            }
            Pic::Own(draw) => Art::Own(draw).glyph(),
            Pic::Drawing => Art::Drawing.glyph(),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_software_icons/art/tests.rs"]
mod tests;
