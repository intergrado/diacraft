//! An edit as the guard judges it, with what is measured of it: what it added and the figures of the drawing it made, each measured once however many parts of the judgement ask. A VSDX file says
//! more of a drawing than a `.diacraft` file, so those of its pages are measured in full, with what its writer may give.

use std::cell::OnceCell;
use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_sheetxml::model::{SaveFigures, SaveGrowth, save_growth, save_growth_in_full};

use super::{Work, walk, walk_in_full};
use crate::file::{FileFormat, OpenFile};

/// An edit, as the guard judges it: the document it started from and the one it made.
pub(crate) struct Judged<'a> {
    pub before: &'a Arc<Document>,
    pub next: &'a Document,
    /// Whether the drawing stands on a VSDX file.
    pub vsdx: bool,
    /// What the process holds before the edit, and what it holds once the edit is made ([`super::room_to_save`]).
    pub process: (u64, u64),
    growth: OnceCell<SaveGrowth>,
    figures: OnceCell<SaveFigures>,
    growth_in_a_file: OnceCell<SaveGrowth>,
    figures_in_a_file: OnceCell<SaveFigures>,
}

impl<'a> Judged<'a> {
    /// The edit that made `next` from `before`, for the guard to judge, by what a Save of a drawing that stands on `source` writes: a `.diacraft` file for a new drawing, which has no file, for one
    /// made from a template and for a `.diacraft` file; a VSDX file for one of those. `None` for the other formats, whose drawings the guard does not judge.
    pub(crate) fn of(source: Option<&OpenFile>, before: &'a Arc<Document>, next: &'a Document, process: (u64, u64)) -> Option<Judged<'a>> {
        let vsdx = match source.and_then(OpenFile::format) {
            None | Some(FileFormat::Diacraft) => false,
            Some(FileFormat::Vsdx) => true,
            Some(_) => return None,
        };
        let (growth, figures) = (OnceCell::new(), OnceCell::new());
        Some(Judged { before, next, vsdx, process, growth, figures, growth_in_a_file: OnceCell::new(), figures_in_a_file: OnceCell::new() })
    }

    /// What the edit added, at the most: a walk of what it copied.
    pub(super) fn growth(&self) -> SaveGrowth {
        *self.growth.get_or_init(|| save_growth(self.before, self.next))
    }

    /// The figures of the drawing the edit made: a walk of all of it.
    pub(super) fn figures(&self, work: &mut Work) -> SaveFigures {
        *self.figures.get_or_init(|| walk(self.next, work))
    }

    /// [`Judged::growth`] as a VSDX file says the drawing. **A shape that was only moved adds the longer numbers of its place alone** ([`diacraft_vsdx::moved_shapes`]): what it had before is in the
    /// page already, and the writer gives it no more for the move.
    pub(super) fn growth_in_a_file(&self) -> SaveGrowth {
        *self.growth_in_a_file.get_or_init(|| {
            let of = |next: &Document| save_growth_in_full(self.before, next, diacraft_vsdx::allowance());
            let Some(moved) = diacraft_vsdx::moved_shapes(self.before, self.next) else { return of(self.next) };
            let rest = of(&moved.unmoved);
            let with = |of_the_rest: u64, of_the_moves: u64| of_the_rest.saturating_add(of_the_moves);
            SaveGrowth { charge: with(rest.charge, moved.bytes), bytes: with(rest.bytes, moved.bytes), items: with(rest.items, moved.items), ..rest }
        })
    }

    /// [`Judged::figures`] as a VSDX file says the drawing.
    pub(super) fn figures_in_a_file(&self, work: &mut Work) -> SaveFigures {
        *self.figures_in_a_file.get_or_init(|| walk_in_full(self.next, work))
    }
}
