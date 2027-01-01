//! What the styles of a file above the style of a shape say of the cap and the corners of its line (5).

use diacraft_doc::{Family, Resolver, Sheet, SheetRef, Style};

use super::above::Above;
use super::{LeftOut, number};
use crate::ext::docfile::NativeStyle;

const CAP: &str = "LineCap";
/// The local name of the attribute that says how two parts of a line meet. No cell reads it.
const CORNER: &str = "stroke-linejoin";

/// The cap and the corners that a shape takes from the styles above its own.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct LineAbove {
    /// The number of the cap (`LineCap`) that the nearest style with one names.
    pub cap: Option<f64>,
    pub names_a_corner: bool,
}

impl LeftOut {
    /// What the styles above the shape at `at` say. `file` is what the markup alone gives each style sheet of the file, in their order: **a style sheet whose cap is in DiaCraft's data alone names none there**. It is empty
    /// where the markup says all that the style sheets hold.
    pub(crate) fn line_above(&self, (res, at): (&Resolver<'_>, &SheetRef), sheet: &Sheet, file: &[NativeStyle], steps: &mut u64) -> LineAbove {
        let above = Above::of((res, at), sheet, (None, CAP), Family::Line, steps);
        let sheets = &res.document().styles;
        *steps = steps.saturating_add((above.styles.len() as u64).saturating_mul(sheets.len() as u64));
        let cap_of = |style: &&Style| {
            let cap = number(style.sheet.cells.get(CAP)?)?;
            let in_the_markup = || {
                let place = sheets.iter().position(|sheet| sheet.id == style.id)?;
                number(file.get(place)?.sheet.cells.get(CAP)?)
            };
            (file.is_empty() || in_the_markup() == Some(cap)).then_some(cap)
        };
        let default = self.said_by_default(res, steps);
        let of_the_default = || default.names((None, CAP)).then(|| number(above.root?.cells.get(CAP)?)).flatten();
        LineAbove {
            cap: above.styles.iter().find_map(cap_of).or_else(of_the_default),
            names_a_corner: above.styles.iter().any(|style| names_a_corner(style)) || default.has(CORNER),
        }
    }
}

/// Whether the style of the file that `style` was read from names the form of the corners.
fn names_a_corner(style: &Style) -> bool {
    style.ext.get().is_some_and(|data| data.odf.unmapped.iter().any(|(name, _)| name.rsplit(':').next() == Some(CORNER)))
}
