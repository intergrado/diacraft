use super::Pic;
use crate::iconset::IconDef;

impl Pic {
    /// The published definitions the master refers to, none for its own drawing.
    pub(in crate::stencil::families::tables::family_software_icons) fn definitions(&self) -> Vec<&'static IconDef> {
        match *self {
            Pic::Tabler(def) | Pic::Over(def, _) => vec![def],
            Pic::Own(_) | Pic::Drawing => Vec::new(),
        }
    }
}
