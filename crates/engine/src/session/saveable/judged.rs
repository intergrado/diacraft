//! An edit as the guard judges it, with what is measured of it: what it added and the figures of the drawing it made, each measured once however many parts of the judgement ask.

use std::cell::OnceCell;
use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_sheetxml::model::{SaveFigures, SaveGrowth, save_growth};

use super::{Work, walk};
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
        Some(Judged { before, next, vsdx, process, growth: OnceCell::new(), figures: OnceCell::new() })
    }

    /// What the edit added, at the most: a walk of what it copied.
    pub(super) fn growth(&self) -> SaveGrowth {
        *self.growth.get_or_init(|| save_growth(self.before, self.next))
    }

    /// The figures of the drawing the edit made: a walk of all of it.
    pub(super) fn figures(&self, work: &mut Work) -> SaveFigures {
        *self.figures.get_or_init(|| walk(self.next, work))
    }
}
