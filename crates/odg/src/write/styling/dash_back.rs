//! **What a reader makes of the dash and the line ends that a new element is written with**. The style of a shape that a reader made names the dash of its file as it was read, or names
//! none where the style above it does. The pattern that a reader takes for that dash goes by the weight and the cap of the line, and an edit, a theme or a master may have given the line others since. So the
//! writer asks the reader's own rule ([`DashRead`](crate::read::styling::dash::DashRead)) what it makes of the line as it is written. The size of another program's marker goes by the weight too, and
//! by a width that may stand in a style above.

mod dash_said;
mod line_said;
mod marker;

use std::cell::OnceCell;
use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{DefFamily, Document, Style};

use crate::read::styling::props::{MarkBox, NO_MARKER_WIDTH, nearest_class_in};
use crate::read::styling::styles::Dash;
use crate::write::styling::older_boxes::OlderBoxes;
use crate::write::styling::stylemap::Op;
use dash_said::DashSaid;
use line_said::LineSaid;
use marker::Marker;

/// The most style sheets of one chain that are looked at.
const MOST_SHEETS: usize = 64;

/// The dashes of a drawing, and what its style sheets say of a line: each made once for a save, when the first shape asks for it.
#[derive(Clone, Debug, Default)]
pub(crate) struct DashBack {
    /// What the chain from a style sheet says, by its `ID`.
    above: HashMap<u32, LineSaid>,
    /// What the end of every chain says: the default style of the file, and the root style after it.
    end: OnceCell<LineSaid>,
    /// The dashes that the file defines, the first of each name.
    dashes: OnceCell<HashMap<Arc<str>, Dash>>,
    /// The places of the style sheets in the drawing's list by `ID`, the first of each.
    places: OnceCell<HashMap<u32, usize>>,
}

impl DashBack {
    /// The `LinePattern` that a reader makes of a line whose own style is written with the attributes `ops` and names the style sheet `sheet` of `doc` (0 for none); `None` where neither that style nor
    /// one above it draws the line with a dash.
    pub(crate) fn pattern(&mut self, doc: &Document, ops: &[Op], sheet: u32, steps: &mut u64) -> Option<u8> {
        let (_, said) = self.said(doc, ops, sheet, steps);
        (said.dashed == Some(true)).then(|| said.dash.unwrap_or(DashSaid::Missing).pattern(said.weight.unwrap_or(0.0), said.capped.unwrap_or(false)))
    }

    /// The size class that a reader gives the marker at an end (0 for the begin and 1 for the end), drawn as the number that `number` gives, of a line whose own style is written with the attributes
    /// `ops` and names the style sheet `sheet` of `doc`. The marker may stand in a style above. `None` where the reader gives the line no size of its own, for another program's marker of no width,
    /// which is not drawn, and for one of DiaCraft's own that `ops` name, whose width is written for the size.
    pub(crate) fn size_of_the_end(
        &mut self,
        doc: &Document,
        ops: &[Op],
        sheet: u32,
        (end, number): (usize, impl FnOnce() -> Option<u32>),
        boxes: &OlderBoxes,
        steps: &mut u64,
    ) -> Option<u32> {
        let (own, said) = self.said(doc, ops, sheet, steps);
        let marker = said.markers.get(end).copied().flatten()?;
        let wide = said.ends.get(end).copied().flatten().unwrap_or(NO_MARKER_WIDTH);
        let own_marker = own.markers.get(end).copied().flatten();
        // (A style that says the marker, or how wide it is, says the size anew. So does one that says the weight, for another program's marker.)
        let says_the_end = own_marker.is_some() || own.ends.get(end).is_some_and(Option::is_some);
        let is_read = match marker {
            Marker::None => false,
            Marker::Own => says_the_end && own_marker.is_none(),
            Marker::OfAnotherProgram => says_the_end || own.weight.is_some(),
        };
        if !is_read {
            return None;
        }
        let n = number()?;
        // (Another program's marker has no box of DiaCraft's.)
        let mark_box = if marker == Marker::Own { boxes.of_number(n) } else { MarkBox::Current };
        let (class, _) =
            nearest_class_in(n, mark_box, said.weight.unwrap_or(0.0).max(0.0) * 72.0, wide * 72.0).filter(|_| wide > 0.0 || marker == Marker::Own)?;
        u32::try_from(class).ok()
    }

    /// What the attributes `ops` of a line say, and what they and the styles above it do, from the style sheet `sheet` of `doc` up.
    fn said(&mut self, doc: &Document, ops: &[Op], sheet: u32, steps: &mut u64) -> (LineSaid, LineSaid) {
        let dashes = self.dashes.get_or_init(|| dashes_of(doc, steps));
        let places = self.places.get_or_init(|| places_of(doc, steps));
        let end = *self.end.get_or_init(|| end_of(doc, dashes, steps));
        let above = *self.above.entry(sheet).or_insert_with(|| up_from(doc, (dashes, places), sheet, steps).over(end));
        let own = LineSaid::of_ops(ops, dashes);
        (own, own.over(above))
    }
}

/// What the style sheet `sheet` of `doc` and those it is based on say, each nearest first.
fn up_from(doc: &Document, (dashes, places): (&HashMap<Arc<str>, Dash>, &HashMap<u32, usize>), sheet: u32, steps: &mut u64) -> LineSaid {
    let (mut said, mut next) = (LineSaid::default(), sheet);
    for _ in 0..MOST_SHEETS {
        // (The root, 0, is no common style of the file.)
        let Some(style) = places.get(&next).filter(|_| next != 0).and_then(|&at| doc.styles.get(at)) else { break };
        *steps = steps.saturating_add(1);
        said = said.over(LineSaid::of_sheet(style, dashes));
        next = style.sheet.links.line.unwrap_or(0);
    }
    said
}

/// What the default style of the file says, and the weight of the root style after it.
fn end_of(doc: &Document, dashes: &HashMap<Arc<str>, Dash>, steps: &mut u64) -> LineSaid {
    let weight = |style: &Style| style.sheet.cell("LineWeight").and_then(|cell| cell.value.as_ref()?.number());
    let root = doc.styles.iter().find(|style| style.id == 0).and_then(|style| weight(style));
    LineSaid::of_default(doc, dashes, steps).over(LineSaid { weight: root, ..LineSaid::default() })
}

fn places_of(doc: &Document, steps: &mut u64) -> HashMap<u32, usize> {
    *steps = steps.saturating_add(doc.styles.len() as u64);
    let mut places = HashMap::new();
    for (at, style) in doc.styles.iter().enumerate() {
        places.entry(style.id).or_insert(at);
    }
    places
}

fn dashes_of(doc: &Document, steps: &mut u64) -> HashMap<Arc<str>, Dash> {
    let mut dashes = HashMap::new();
    for definition in doc.ext.get().into_iter().flat_map(|slot| slot.odf.definitions.iter()) {
        *steps = steps.saturating_add(1);
        if definition.family == DefFamily::StrokeDash {
            let attrs = &definition.element.attrs;
            *steps = steps.saturating_add(attrs.len() as u64);
            let said = |local: &str| attrs.iter().find(|(name, _)| name.rsplit(':').next() == Some(local)).map(|(_, value)| value);
            dashes.entry(Arc::clone(&definition.name)).or_insert_with(|| Dash::of(&definition.name, said));
        }
    }
    dashes
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/styling/dash_back/tests.rs"]
mod tests;
