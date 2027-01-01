//! The frame and the figure of an uneven dimension (M5, M6, M8 and M18 of Aligned uneven and Aligned out uneven).

use super::block::Block;
use super::drawing::Drawing;
use super::end::End;
use super::{Paper, end_frame, line, point};
use crate::stencil::Units;
use crate::stencil::hooks::dims::extension_line;
use crate::stencil::hooks::dims::form::{Form, LEVEL_WORDS, before_the_begin};

/// The height of the dimension line in the frame, which its handle sets.
const LEVEL: &str = "Height";

/// The uneven dimension `id`: its first handle is the second measured point, which sets the width, and its second the dimension line, which sets the height. The line turns with the ends.
/// `outside` has the line ends outside the extension lines, pointing in, and no line between them. The drop on a US page has the lengths of the US stencil (S-R13).
pub(super) fn uneven(id: &str, units: Units, outside: bool, p: Paper) -> Drawing {
    let form = Form::of(id, units);
    // How far the end stands from the begin along each axis, in millimetres; how wide the shape is, and how far its two handles stand below and above the begin, in inches.
    let run = if outside { form.pick(3.54, 0.17678 * 25.4) } else { form.pick(10.61, 0.35355 * 25.4) };
    let wide = if outside { form.pick(0.3937, 0.5) } else { form.pick(0.9843, 1.0) };
    let (below, above) = form.pick((0.1969, 0.2756), (0.25, 0.25));
    let frame =
        end_frame(End::Begin, "GUARD(Controls.Row_1)".to_owned(), "GUARD(Controls.Row_2.Y)".to_owned(), "GUARD(ATAN2(EndY-BeginY,EndX-BeginX))");
    let mut drawing = Drawing::new((run, run), frame);
    // The number stands at its handle, which is on the middle of the line. That of an outside one is level with the line ends and stands before the begin (S-R12).
    let along = if outside { before_the_begin(|inches| p.inch(inches)) } else { "Width*0.5".to_owned() };
    let low = (!outside).then(|| form.number_low("TxtHeight", |inches| p.inch(inches)));
    drawing.handles =
        vec![("Row_1", point(p.inch(wide), format!("-{}", p.inch(below)))), ("Row_2", point("Width", p.inch(above))), ("Row_3", point(along, LEVEL))];
    // The extension lines: at the begin, and at the second measured point, which is the end's line (S-R9).
    drawing.paths = vec![
        extension_line(line(&[point("0", "0"), point("0", LEVEL)]), "End only"),
        extension_line(line(&[point("Width", "Controls.Row_1.Y"), point("Width", LEVEL)]), "Begin only"),
    ];
    let end = |x: &str, way: f64| form.line_end([x, LEVEL], way, |n| p.mm(n));
    if outside {
        // The line ends, each on a tail of 4 mm.
        for (tip, away, way) in [("0", "-", 1.0), ("Width", "+", -1.0)] {
            drawing.paths.push(line(&[point(format!("{tip}{away}{}", p.mm(4.0)), LEVEL), point(tip, LEVEL)]));
            drawing.paths.push(end(tip, way));
        }
    } else {
        drawing.paths.extend([line(&[point("0", LEVEL), point("Width", LEVEL)]), end("0", -1.0), end("Width", 1.0)]);
    }
    let [wide_words, high] = form.number_size(|inches| p.inch(inches));
    let block = Block::new(point("Controls.Row_3", "Controls.Row_3.Y"), point(wide_words, high));
    let angle = form.is_level().then_some(LEVEL_WORDS);
    drawing.block = Some(Block { bare: true, low, angle, ..block });
    drawing
}
