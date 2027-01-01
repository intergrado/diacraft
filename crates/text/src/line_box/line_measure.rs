//! What the lines of a paragraph are measured by, with what it takes to measure them.

use super::{FaceExtent, LineBox};
use crate::breaking::LineSpan;
use crate::formats::ParaStyle;
use crate::shape::Shaped;

/// What the lines of a paragraph are measured by.
pub(crate) enum LineMeasure<'a> {
    /// The largest size on the line. `end` is the size of the line feed that ends the paragraph, which its last line holds, and `empty` is for a line with no character
    /// at all.
    Size { end: Option<f64>, empty: f64 },
    /// The faces on the line: `letters` holds how far the face of each cluster of the paragraph reaches. `empty` is for a line with no letter that no
    /// forced break ends.
    Font { letters: &'a [FaceExtent], empty: FaceExtent },
}

impl LineMeasure<'_> {
    /// The box of the line `span` of the paragraph `shaped`, with the size of its bullet where it has one.
    pub fn line_box(&self, shaped: &Shaped, span: &LineSpan, style: &ParaStyle, bullet: Option<f64>) -> LineBox {
        match self {
            LineMeasure::Size { end, empty } => {
                let size = line_size(shaped, span, *end).unwrap_or(*empty).max(0.0);
                let size = bullet.map_or(size, |bullet| size.max(bullet.max(0.0)));
                LineBox::by_size(style.line_height(size))
            }
            LineMeasure::Font { letters, empty } => LineBox::by_font(style.sp_line, line_extent(letters, span).unwrap_or(*empty)),
        }
    }
}

/// The largest size on a line. Every character of it counts, whether it draws or not: the blanks at its end, the soft break that ends it and, on the last line
/// of the paragraph, the line feed, whose size is `end`. `None` for a line with none of them.
fn line_size(shaped: &Shaped, span: &LineSpan, end: Option<f64>) -> Option<f64> {
    // A soft break is the cluster behind the line it ends.
    let on_it = shaped.clusters.get(span.start..span.full_end.saturating_add(usize::from(span.forced))).unwrap_or(&[]);
    on_it.iter().map(|cluster| cluster.line_size).chain(end.filter(|_| span.is_last(shaped.clusters.len()))).reduce(f64::max)
}

/// How far the faces on a line reach. The spaces at its end count, and the forced break that ends it counts where nothing else is on the line. `None` for a line
/// with neither.
fn line_extent(letters: &[FaceExtent], span: &LineSpan) -> Option<FaceExtent> {
    let on_it = letters.get(span.start..span.full_end).unwrap_or(&[]).iter().copied().reduce(FaceExtent::over);
    on_it.or_else(|| letters.get(span.full_end).copied().filter(|_| span.forced))
}
