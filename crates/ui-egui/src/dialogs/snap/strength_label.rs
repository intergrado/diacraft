//! The name of a snap strength as the Advanced tab shows it.

use diacraft_engine::snap::StrengthDef;
use diacraft_i18n::n_;

/// The name of a snap strength as the dialog shows it; the engine's name for one the list does not know.
pub(super) fn strength_label(def: &StrengthDef) -> &'static str {
    match def.name {
        "strength_ruler" => n_!("Rulers"),
        "strength_grid" => n_!("Grid"),
        "strength_guides" => n_!("Guides"),
        "strength_points" => n_!("Points"),
        "strength_geometry" => n_!("Geometry"),
        // i18n: Lines that go on past a shape, which the drawing snaps to.
        "strength_extensions" => n_!("Extensions"),
        _ => def.label,
    }
}
