//! **What the file said of a line that the shape shows no more.** A shape keeps the dash of its file, and that the file named no cap, beside its cells. A theme, an edit of its master or another master
//! changes the line it shows with those cells as they were, and a new element is then written with the line shown (`held::graphic_ops_said`).

use diacraft_doc::{Held, Resolver, ShapeRef, SheetRef};

use super::held::{has_a_constant_cap, has_another_cap, has_another_pattern, is_the_dash_shown, names_no_cap, value_of};
use super::left_out::LeftOut;
use super::line_ends::{number, shown};
use crate::read::HeldValue;

/// The least `LinePattern` that is drawn with a dash.
const FIRST_DASH: f64 = 2.0;

/// What the held values of a shape say of a line that the shape shows no more. A save writes the line shown, so the check after it does not ask for them.
#[derive(Clone, Copy)]
pub struct LineBefore {
    /// A cap is named for it: the shape shows neither a line of its own nor a dash, the two that a reader gives flat ends where no cap is named, or its cap is a theme's or one that was set
    /// after the read, or a style above it names one, over which its own says the flat cap.
    is_capped: bool,
    /// It has another pattern than its dash says, or its cells and those of its style say that dash.
    holds_no_dash: bool,
}

impl LineBefore {
    /// For the shape at `at`, which holds `values`: each is looked at once.
    pub fn of(values: &[Held], res: &Resolver<'_>, at: &ShapeRef) -> LineBefore {
        let Some(shape) = res.shape(at) else { return LineBefore { is_capped: false, holds_no_dash: false } };
        let sheet = &*shape.sheet;
        let place = SheetRef::Shape(at.clone());
        let line = |cell: &str| number(shown(res, &place, sheet, cell));
        let pattern = line("LinePattern");
        // (A chain of styles is looked up as far as a read looks.)
        let has_a_cap_above = || values.iter().any(names_no_cap) && LeftOut::has_a_cap_above((res, &place), sheet, &mut 0);
        LineBefore {
            is_capped: !has_a_constant_cap(sheet)
                || has_another_cap(sheet, values)
                || sheet.cell("BeginX").is_none() && pattern.is_none_or(|pattern| pattern < FIRST_DASH)
                || has_a_cap_above(),
            holds_no_dash: has_another_pattern(sheet, values) || is_the_dash_shown(values, pattern, line("LineCap")),
        }
    }

    /// Whether `held`, one of those values, says it.
    pub fn says(self, held: &Held) -> bool {
        if names_no_cap(held) {
            return self.is_capped;
        }
        self.holds_no_dash && matches!(value_of(held), Some(HeldValue::Dash | HeldValue::DashStroke))
    }
}
