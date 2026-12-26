//! Why a field names a row that the shape has not: whole sentences for a row of shape data and for a user-defined cell.

use crate::draw::Problem;

/// The refusal of the field `field`, which the section `section` of the shape has no row for. `listed` are the rows it has.
pub(super) fn missing_row(section: &str, field: &str, listed: &[&str]) -> Problem {
    let (field, join) = (crate::error::shown(field), listed.join(", "));
    Problem::bad(match (section == "Property", listed.is_empty()) {
        (true, false) => format!(crate::said!("the shape has no shape data row named {field} (it has {join})"), field = field, join = join),
        (false, false) => format!(crate::said!("the shape has no user-defined cell row named {field} (it has {join})"), field = field, join = join),
        (true, true) => format!(crate::said!("the shape has no shape data row named {field} (it has none)"), field = field),
        (false, true) => format!(crate::said!("the shape has no user-defined cell row named {field} (it has none)"), field = field),
    })
}
