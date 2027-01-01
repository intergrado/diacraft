//! The faces a line is measured by, in a block that measures its lines by the font: the ones its runs name, whatever draws a single letter.

use diacraft_fonts::FontSlot;

use super::{Shaped, Shaping, slot_for};
use crate::formats::no_name;
use crate::line_box::FaceExtent;
use crate::prepare::Paragraph;

impl Shaping<'_, '_> {
    /// How far the face of each cluster of `shaped` reaches, at the size its line counts it by.
    ///
    /// The face is the one the run names for the script of the letter, or its stand-in, so a letter it lacks that another face draws does not move the line.
    pub(crate) fn line_extents(&mut self, para: &Paragraph, shaped: &Shaped) -> Vec<FaceExtent> {
        let mut known: Option<((u32, FontSlot, u64), FaceExtent)> = None;
        let mut extents = Vec::with_capacity(shaped.clusters.len());
        for cluster in &shaped.clusters {
            let cells = para.cells.get(cluster.cells.clone()).unwrap_or(&[]);
            let slot = slot_for(cluster.kind, cells.iter().map(|cell| cell.ch));
            let of = (cluster.run, slot, cluster.line_size.to_bits());
            let extent = match known {
                Some((same, extent)) if same == of => extent,
                _ => self.named_extent(cluster.run, slot, cluster.line_size),
            };
            known = Some((of, extent));
            extents.push(extent);
        }
        extents
    }

    /// How far the face that the run `run` names for the scripts of `slot` reaches at `size`: the handwriting face where that writes the run.
    pub(crate) fn named_extent(&mut self, run: u32, slot: FontSlot, size: f64) -> FaceExtent {
        let entry = match self.style(run).cloned() {
            None => self.entry_for(""),
            Some(style) => {
                let (bold, italic) = style.weight(slot);
                let own = match slot {
                    FontSlot::Asian => style.asian,
                    FontSlot::Complex => style.complex,
                    FontSlot::Latin => style.font,
                };
                let name = if no_name(own) { style.font } else { own };
                self.hand_entry(style.hand, bold, italic).unwrap_or_else(|| self.entry(name, bold, italic))
            }
        };
        self.entries.get(entry).map_or_else(FaceExtent::default, |entry| FaceExtent::of(&entry.face, size))
    }
}
