//! **The figures of a drawing as a `.vsdx` file says it, with what its writer may give it beside** ([`save_figures_in_full`], [`save_growth_in_full`]).
//!
//! A `.diacraft` file says a sheet or a section that several shapes hold once in a part, and by name after that: [`save_figures`](super::save_figures) counts them so. A `.vsdx` file says them in
//! every shape, and its writer gives cells, rows and marks that the drawing does not hold. The figures of the one are far under what the writer of the other makes. A walk in full counts every
//! place, and for each thing that the writer may give something to, the most that it gives ([`Allowance`]).

use diacraft_doc::{Document, Section, Shape, Sheet, Text, TextPart};

use super::{Allowance, Gauge, SaveFigures, SaveGrowth, count, figures_of, growth_of};
use crate::model::weigh::Weigh;

/// A walk in full: what it allows for, the widest row of text of the styles and masters, and what each instance of a master may be given for what the shapes of the master hold.
#[derive(Clone, Copy, Debug)]
pub(in crate::model) struct Full {
    allowance: Allowance,
    widest: u64,
    of_an_instance: u64,
}

impl Full {
    /// The walk of `doc`, or of an edit that made it. An instance is allowed the most paths and the most marks that a shape of a master has, and a picture where a shape of a master has one.
    fn of(doc: &Document, allowance: Allowance) -> Full {
        let mut widest = doc.styles.iter().map(|style| widest_row(&style.sheet)).max().unwrap_or(0);
        let (mut paths, mut marks, mut picture) = (0u64, None::<u64>, 0u64);
        for master in doc.masters.iter() {
            for (shape, _) in master.shapes.walk() {
                paths = paths.max(count(shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").count()));
                widest = widest.max(widest_row(&shape.sheet));
                if let Some(text) = &shape.text {
                    marks = Some(marks.unwrap_or(0).max(marks_of(text)));
                }
                if shape.foreign.is_some() {
                    picture = allowance.picture;
                }
            }
        }
        let of_words = marks.map_or(0, |marks| allowance.of_words(marks, widest));
        let of_an_instance = allowance.path.saturating_mul(paths).saturating_add(of_words).saturating_add(picture);
        Full { allowance, widest, of_an_instance }
    }
}

impl Gauge {
    pub(in crate::model) fn counts_in_full(&self) -> bool {
        self.full.is_some()
    }

    pub(in crate::model) fn count_in_full(&mut self, full: Full) {
        self.full = Some(full);
    }

    /// The element of `shape` with its attributes, and what a walk in full allows for the shape.
    pub(in crate::model) fn shape_element(&mut self, shape: &Shape) {
        self.element(12);
        let Some(Full { allowance, widest, of_an_instance }) = self.full else { return };
        let words = shape.text.as_ref().map_or(0, |text| allowance.of_words(marks_of(text), widest.max(widest_row(&shape.sheet))));
        let picture = if shape.foreign.is_some() { allowance.picture } else { 0 };
        let instance = shape.master.is_some() || shape.master_shape.is_some();
        let items = allowance.shape.saturating_add(words).saturating_add(picture);
        self.allow(items.saturating_add(if instance { of_an_instance } else { 0 }), allowance.item_bytes);
    }

    /// The element of `section` with its attributes, and what a walk in full allows for its path or its rows.
    pub(in crate::model) fn section_element(&mut self, section: &Section) {
        self.element(4);
        let Some(Full { allowance, widest, .. }) = self.full else { return };
        let rows = count(section.rows.len());
        let items = match section.name.as_str() {
            "Geometry" => allowance.path,
            "Layer" => allowance.layer_row.saturating_mul(rows),
            "Character" | "Paragraph" => allowance.of_a_row(widest).saturating_mul(rows),
            _ => return,
        };
        self.allow(items, allowance.item_bytes);
    }

    fn allow(&mut self, items: u64, item_bytes: u64) {
        self.items = self.items.saturating_add(items);
        self.xml = self.xml.saturating_add(items.saturating_mul(item_bytes));
    }
}

fn marks_of(text: &Text) -> u64 {
    count(text.parts.iter().filter(|part| matches!(part, TextPart::Cp(_) | TextPart::Pp(_) | TextPart::Tp(_))).count())
}

/// The most cells that a row of letters, paragraphs or tabs of `sheet` has.
fn widest_row(sheet: &Sheet) -> u64 {
    let of_text = sheet.sections.iter().filter(|section| matches!(section.name.as_str(), "Character" | "Paragraph" | "Tabs"));
    of_text.flat_map(|section| section.rows.iter()).map(|row| count(row.cells.len())).max().unwrap_or(0)
}

/// [`save_figures`](super::save_figures) of `doc` as a `.vsdx` file says it, with what `allowance` gives its writer.
#[must_use]
pub fn save_figures_in_full(doc: &Document, allowance: Allowance) -> SaveFigures {
    figures_of(doc, Weigh::saved().counting_in_full(Full::of(doc, allowance)))
}

/// [`save_growth`](super::save_growth) as a `.vsdx` file says it: what the edit that made `next` of `before` added to [`save_figures_in_full`], at the most.
#[must_use]
pub fn save_growth_in_full(before: &Document, next: &Document, allowance: Allowance) -> SaveGrowth {
    growth_of(before, next, Weigh::growth().counting_in_full(Full::of(next, allowance)))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/sheetxml/src/model/gauge/in_full/tests.rs"]
mod tests;
