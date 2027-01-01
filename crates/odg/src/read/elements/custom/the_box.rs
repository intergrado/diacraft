//! Whether a path draws nothing but the frame's box (a `rectangle` and an `ooxml-rect` are the box whatever their path says, and one that says the box keeps its rows).

use diacraft_doc::{Cell, FormulaSlot};

use super::subpath::Subpath;

/// Whether `parts` are one closed outline along the four sides of the frame, filled and stroked, whose cells are the frame's in every size.
pub(super) fn is_the_box(parts: &[Subpath]) -> bool {
    let [part] = parts else { return false };
    if part.no_fill || part.no_line || part.shade.is_some() || part.rows.len() != 5 {
        return false;
    }
    let mut corners = [(false, false); 5];
    for (at, ((kind, cells), corner)) in part.rows.iter().zip(corners.iter_mut()).enumerate() {
        if *kind != if at == 0 { "MoveTo" } else { "LineTo" } {
            return false;
        }
        let (Some(x), Some(y)) = (is_far(cells, "X", "Width"), is_far(cells, "Y", "Height")) else { return false };
        *corner = (x, y);
    }
    let [a, b, c, d, back] = corners;
    // Closed, each line along one side, and no corner twice.
    back == a && a != c && b != d && corners.windows(2).all(|w| matches!(w, [p, q] if (p.0 != q.0) != (p.1 != q.1)))
}

/// Which side the cell `name` is at: the near one (the constant 0) or the far one (`far`, the whole of the frame), and `None` for a cell that is neither.
fn is_far(cells: &[(&str, Cell)], name: &str, far: &str) -> Option<bool> {
    let (_, cell) = cells.iter().find(|(n, _)| *n == name)?;
    match &cell.formula {
        FormulaSlot::Absent => cell.value.as_ref().filter(|v| v.text() == "0").map(|_| false),
        other => (other.text() == Some(far)).then_some(true),
    }
}
