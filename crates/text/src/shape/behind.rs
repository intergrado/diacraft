//! What stands behind the words of a line and draws nothing: the blanks at its end and its break.

use diacraft_fonts::{Face, FontSlot, FontStyle};

use super::{Shaped, Shaping};
use crate::breaking::LineSpan;
use crate::formats::Hand;

impl Shaping<'_, '_> {
    /// How wide what stands behind the words of the line `span` is: the blanks at its end, those at which it wraps too, and the break that ends it as one space. On the last line of
    /// a paragraph that is its line feed or the end of the text, in the format of the run `end`. A line that wraps has no more than its blanks.
    pub(crate) fn behind(&mut self, shaped: &Shaped, span: &LineSpan, end: Option<u32>) -> f64 {
        let blanks: f64 = shaped.clusters.get(span.end..span.full_end).unwrap_or(&[]).iter().map(|cluster| cluster.adv).sum();
        let soft = shaped.clusters.get(span.full_end).filter(|_| span.forced).map(|cluster| cluster.run);
        let ends_in = soft.or_else(|| end.filter(|_| span.is_last(shaped.clusters.len())));
        blanks + ends_in.map_or(0.0, |run| self.break_width(run))
    }

    /// How wide a break in the format of the run `run` is: as a space, a raised one as a raised space.
    fn break_width(&mut self, run: u32) -> f64 {
        let Some(face) = self.break_face(run) else { return 0.0 };
        let Some(style) = self.style(run) else { return 0.0 };
        let (size, ..) = self.sizes_in(style, FontSlot::Latin, Some(&face), false);
        face.advance(face.glyph_for(' ')) / face.units_per_em().max(1.0) * size * style.scale + style.letterspace
    }

    /// The face whose space a break of the run `run` is as wide as. **It is not noted where another stands in for it**: a break draws nothing, and a face that only breaks name is missed by nobody.
    fn break_face(&mut self, run: u32) -> Option<Face> {
        let (name, hand, (bold, italic)) = self.style(run).map(|style| (style.font, style.hand, style.weight(FontSlot::Latin)))?;
        if let Some(written) = self.hand.as_ref().filter(|_| hand == Hand::Writes) {
            return Some(written.clone());
        }
        let of = (name, bold, italic);
        if let Some(entry) = self.by_request.get(&of).and_then(|entry| self.entries.get(*entry)) {
            return Some(entry.face.clone());
        }
        let db = self.db;
        Some(self.of_breaks.entry(of).or_insert_with(|| db.resolve(name, FontStyle { bold, italic }).face).clone())
    }
}
