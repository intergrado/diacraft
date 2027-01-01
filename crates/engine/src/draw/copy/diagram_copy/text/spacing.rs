//! The room each paragraph of a label takes, as its `div` says it (S-W4).

use std::collections::HashMap;

use diacraft_mxfile::PaperScale;
use diacraft_mxfile::write_html::{LineHeight, Spacing};

use super::{CharLook, Line, ParaLook};

/// The `style` room of each of `lines`, whose paragraph rows are `paras`, in a label whose cell has the look `cell`. draw.io takes the larger of two spaces, so the space between two
/// paragraphs is said as the one `margin-top` that DiaCraft shows: their sum, or the larger of the two in a drawing measured by the font.
pub(super) fn spacings(lines: &[Line], paras: &[ParaLook], looks: &HashMap<u32, CharLook>, cell: &CharLook, paper: PaperScale) -> Vec<Spacing> {
    let mut above: f64 = 0.0;
    lines
        .iter()
        .zip(paras)
        .enumerate()
        .map(|(n, (line, para))| {
            let before = paper.px(para.before);
            let top = if para.by_font { above.max(before) } else { above + before };
            above = paper.px(para.after);
            let line_height = para.line_height().map(|line| match line {
                LineHeight::Px(inches) => LineHeight::Px(paper.px(inches)),
                share => share,
            });
            Spacing {
                size_px: smaller(line, looks, cell),
                line_height,
                margin_top: top,
                margin_bottom: if n + 1 == lines.len() { above } else { 0.0 },
                margin_left: paper.px(para.left),
                margin_right: paper.px(para.right),
                text_indent: paper.px(para.first),
            }
        })
        .collect()
}

/// The least size of the letters of `line`, when it is below the cell's: a line is never lower than its block's, so draw.io would set such lines too far apart.
fn smaller(line: &Line, looks: &HashMap<u32, CharLook>, cell: &CharLook) -> Option<f64> {
    let around = cell.size()?;
    let least = line.segments.iter().filter_map(|segment| looks.get(&segment.cp).filter(|look| !look.no_size)?.size()).reduce(f64::min)?;
    (least < around).then_some(least)
}
