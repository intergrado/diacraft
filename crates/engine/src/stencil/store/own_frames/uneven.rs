//! The frame and the figure of an uneven dimension (M5, M6, M8 and M18 of Aligned uneven and Aligned out uneven).

use super::block::Block;
use super::drawing::Drawing;
use super::end::End;
use super::{Paper, Point, arrow, end_frame, line, on_one_line, point};

/// The height of the dimension line in the frame, which its handle sets.
const LEVEL: &str = "Height";

/// An uneven dimension: its first handle is the second measured point, which sets the width, and its second the dimension line, which sets the height. The line turns with the ends.
/// `outside` has the arrowheads outside the extension lines, pointing in, and no line between them.
pub(super) fn uneven(ends: (f64, f64), wide: f64, text: Point, outside: bool, p: Paper) -> Drawing {
    let frame =
        end_frame(End::Begin, "GUARD(Controls.Row_1)".to_owned(), "GUARD(Controls.Row_2.Y)".to_owned(), "GUARD(ATAN2(EndY-BeginY,EndX-BeginX))");
    let mut drawing = Drawing::new(ends, frame);
    drawing.handles =
        vec![("Row_1", point(p.inch(wide), format!("-{}", p.inch(0.1969)))), ("Row_2", point("Width", p.inch(0.2756))), ("Row_3", text)];
    drawing.paths = vec![line(&[point("0", "0"), point("0", LEVEL)]), line(&[point("Width", "Controls.Row_1.Y"), point("Width", LEVEL)])];
    if outside {
        // The tails, 4 mm long, and the arrowheads on them: open, 2 mm long and 1.2 mm across, as every dimension's.
        for (tip, away) in [("0", "-"), ("Width", "+")] {
            let back = |long: f64| format!("{tip}{away}{}", p.mm(long));
            let wing = |side: &str| point(back(2.0), format!("{LEVEL}{side}{}", p.mm(0.6)));
            drawing.paths.push(line(&[point(back(4.0), LEVEL), point(tip, LEVEL)]));
            drawing.paths.push(line(&[wing("+"), point(tip, LEVEL), wing("-")]));
        }
    } else {
        drawing.paths.extend([
            line(&[point("0", LEVEL), point("Width", LEVEL)]),
            arrow(&point("Width", LEVEL), &point("0", LEVEL), p),
            arrow(&point("0", LEVEL), &point("Width", LEVEL), p),
        ]);
    }
    let block = Block::new(point("Controls.Row_3", "Controls.Row_3.Y"), point(on_one_line(p.inch(0.2934)), p.inch(0.1334)));
    drawing.block = Some(Block { bare: true, ..block });
    drawing
}
