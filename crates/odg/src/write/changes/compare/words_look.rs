//! **Whether the words of a group are the ones its face has in the file, and look as they do there**. A face is written again for a change of the group's place, its size
//! or its look, and its words stay as the file has them when no edit reached them: neither the group's own words and rows, nor what its master, its style sheets and its theme give them.

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Links, Lookup, MAX_SHAPE_DEPTH, Page, RowKey, Shape, ShapeList, Sheet};

use super::FileWords;
use super::document::in_file::InFile;
use crate::ext::text_same;
use crate::read::styling::words::WordsSaid;
use crate::write::elements::face_words::plain_in_file;
use crate::write::elements::groups::words_of;
use crate::write::elements::own;
use crate::write::elements::own::save_same::{reads_cells, text_set_same};
use crate::write::styling::shadow::same_in;
use crate::write::{WriteError, WriteWork};

/// The cells of a page and of a group that say which theme, and which part of it, gives a text its colour and its face.
const THEME_CELLS: [&str; 10] = [
    "ThemeIndex",
    "ColorSchemeIndex",
    "EffectSchemeIndex",
    "ConnectorSchemeIndex",
    "FontSchemeIndex",
    "VariationColorIndex",
    "VariationStyleIndex",
    "QuickStyleFontColor",
    "QuickStyleFontMatrix",
    "QuickStyleVariation",
];

/// The cells of a group that place it and turn it: a formula of its rows that reads none of them is not reached by a move.
const PLACE_CELLS: [&str; 7] = ["PinX", "PinY", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY"];

/// What gives the words of the groups of a drawing the look they hold no cell of, in the model and in the file.
pub(super) struct WordsLook<'d> {
    doc: &'d Document,
    base: &'d Document,
    /// Whether a style sheet, a master or a theme gives another look than in the file: looked at the first time a group asks.
    shared: OnceCell<bool>,
    /// The masters of the file that are gone, or of which a shape has other words or sets them otherwise: looked at the first time a group asks.
    masters: OnceCell<HashSet<u32>>,
    /// The style sheets that the file holds: listed the first time a shape that names another one asks.
    in_file: OnceCell<HashSet<u32>>,
}

impl<'d> WordsLook<'d> {
    pub(super) fn new(doc: &'d Document, base: &'d Document) -> WordsLook<'d> {
        WordsLook { doc, base, shared: OnceCell::new(), masters: OnceCell::new(), in_file: OnceCell::new() }
    }

    /// What the style sheets above the own style of a shape say of its words, in the file and once it is saved, for a shape with the links `was` in the file and `now` in the
    /// model: `None` where they are the same. An edit of a style sheet of the file rides in DiaCraft's data, and what its markup says of the words of others stays.
    pub(super) fn restyled(&self, was: Links, now: Links, work: &mut WriteWork) -> Result<Option<[WordsSaid; 2]>, WriteError> {
        if was == now {
            return Ok(None);
        }
        let mut steps = 0;
        let in_file = self.in_file.get_or_init(|| {
            steps = self.base.styles.len() as u64;
            self.base.styles.iter().map(|style| style.id).collect()
        });
        let (was, now) = (was.line.unwrap_or(0), now.line.unwrap_or(0));
        let before = work.words_above.file.of(self.base, was, &mut steps);
        let after = if in_file.contains(&now) {
            work.words_above.file.of(self.base, now, &mut steps)
        } else {
            work.words_above.drawing.of(self.doc, now, &mut steps)
        };
        work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        Ok(Some([before, after]))
    }

    /// The words of the group `now`, `was` in the file, as the element `face` of the file has them, when the save leaves them as they are (a group that hides them is not asked for). `figure` is the group with what its master gives it, `pages`
    /// the group's page now and in the file, and `in_file` what the file read again says, which knows whether DiaCraft's data of the words is on the element.
    pub(super) fn kept(
        &self,
        face: u32,
        (was, now, figure): (&Shape, &Shape, Option<&Shape>),
        pages: (&Page, &Page),
        in_file: &InFile<'_>,
        steps: &mut u64,
    ) -> Option<FileWords> {
        if words_differ(was, now, steps) || !self.looks_as_it_did((was, now, figure), pages, steps) {
            return None;
        }
        let data = in_file.face_words(was.id);
        let words = words_of(now, figure, false).and_then(|words| words.text.as_deref());
        match (words, data) {
            // The words the group takes from its master are held to those the file has: a field of them shows what the group's own data says.
            (Some(text), Some((fp, _))) => plain_in_file(text, fp).map(|_| FileWords { face, data }),
            // Another program's words are the group's own.
            (Some(_), None) => now.text.is_some().then_some(FileWords { face, data }),
            (None, None) => Some(FileWords { face, data }),
            (None, Some(_)) => None,
        }
    }

    /// Whether what the group's words take from beside its own rows is as it was in the file.
    fn looks_as_it_did(&self, (was, now, figure): (&Shape, &Shape, Option<&Shape>), pages: (&Page, &Page), steps: &mut u64) -> bool {
        *steps = steps.saturating_add(1);
        (was.master, was.master_shape) == (now.master, now.master_shape)
            && THEME_CELLS.iter().all(|name| same_in(name, &pages.0.sheet, &pages.1.sheet) && same_in(name, &was.sheet, &now.sheet))
            && figure.is_none_or(|figure| given_rows_stand(figure, &was.sheet, &now.sheet, steps))
            && !*self
                .shared
                .get_or_init(|| self.doc.themes != self.base.themes || self.styles_differ(steps) || !self.masters_of_other_words(steps).is_empty())
    }

    /// Whether a style sheet of the file is gone, or sets a text otherwise. (One the file lacks is named by no group as the file has it.)
    fn styles_differ(&self, steps: &mut u64) -> bool {
        let now: HashMap<u32, _> = self.doc.styles.iter().map(|style| (style.id, style)).collect();
        *steps = steps.saturating_add(self.base.styles.len() as u64);
        self.base.styles.iter().any(|was| now.get(&was.id).is_none_or(|now| !Arc::ptr_eq(was, now) && sets_another(&was.sheet, &now.sheet, steps)))
    }

    /// The masters of the file that are gone, or of which a shape has other words or sets them otherwise. (One the file lacks is named by no group as the file has it.)
    fn masters_of_other_words(&self, steps: &mut u64) -> &HashSet<u32> {
        self.masters.get_or_init(|| {
            let now: HashMap<u32, _> = self.doc.masters.iter().map(|master| (master.id, master)).collect();
            let others = self.base.masters.iter().filter(|was| {
                *steps = steps.saturating_add(1);
                now.get(&was.id).is_none_or(|now| !Arc::ptr_eq(was, now) && shapes_differ(&was.shapes, &now.shapes, steps))
            });
            others.map(|master| master.id).collect()
        })
    }

    /// Whether the group `now`, `was` in the file, shows words of its master that an edit of the master changed, or set otherwise. No cell of the group says so, and its face has the words that the master
    /// had. `figure` is the group with what its master gives it, and `in_file` what the file read again says.
    pub(super) fn master_gives_others(&self, (was, now, figure): (&Shape, &Shape, Option<&Shape>), in_file: &InFile<'_>, steps: &mut u64) -> bool {
        if now.text.is_some() || (in_file.face_words(was.id).is_none() && words_of(now, figure, false).is_none()) {
            return false;
        }
        let others = self.masters_of_other_words(steps);
        // (A group inside another names its shape of the master alone.)
        now.master.map_or(!others.is_empty(), |master| others.contains(&master))
    }
}

/// Whether two sheets set the texts that follow them otherwise, or name another style sheet for it.
fn sets_another(was: &Sheet, now: &Sheet, steps: &mut u64) -> bool {
    was.links.text != now.links.text || !text_set_same(was, now, steps)
}

/// Whether two shapes hold other words, or set them otherwise.
fn words_differ(was: &Shape, now: &Shape, steps: &mut u64) -> bool {
    !text_same(was.text.as_ref(), now.text.as_ref()) || sets_another(&was.sheet, &now.sheet, steps)
}

/// Whether the rows that `figure` has from the group's master (those the group's own sheet, `was` in the file and `now`, lacks) say what they said: a row whose formulas read no cell does, one that
/// reads another shape may not, and any other does while no cell of the group but its place changed.
fn given_rows_stand(figure: &Shape, was: &Sheet, now: &Sheet, steps: &mut u64) -> bool {
    let mut reads = false;
    for section in figure.sheet.sections.iter().filter(|section| matches!(section.name.as_str(), "Character" | "Paragraph")) {
        for row in section.rows.iter() {
            let Some(ix) = row.ix else { continue };
            for (name, cell) in &row.cells {
                *steps = steps.saturating_add(1);
                let Some(elsewhere) = reads_cells(cell) else { continue };
                let own = matches!(now.lookup(&CellAddr::in_row(section.name.as_str(), None, RowKey::Ix(ix), name.as_str())), Lookup::Found(_));
                if elsewhere && !own {
                    return false;
                }
                reads |= !own;
            }
        }
    }
    !reads || own::sheet_same_but(was, now, &PLACE_CELLS, steps)
}

/// Whether the shapes of a master are other shapes than they were in the file, or one has other words or sets them otherwise: each shape a step, no deeper than the model allows.
fn shapes_differ(was: &ShapeList, now: &ShapeList, steps: &mut u64) -> bool {
    let mut lists: Vec<(&ShapeList, &ShapeList, usize)> = vec![(was, now, 1)];
    while let Some((was, now, depth)) = lists.pop() {
        if was.len() != now.len() || depth > MAX_SHAPE_DEPTH {
            return true;
        }
        for (was, now) in was.iter().zip(now.iter()) {
            *steps = steps.saturating_add(1);
            if Arc::ptr_eq(was, now) {
                continue;
            }
            if was.id != now.id || was.del != now.del || words_differ(was, now, steps) {
                return true;
            }
            lists.push((&was.children, &now.children, depth.saturating_add(1)));
        }
    }
    false
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/changes/compare/words_look/tests.rs"]
mod tests;
