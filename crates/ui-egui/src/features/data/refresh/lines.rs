//! The rows of the Refresh Data box, read from the engine once and kept until what they show may have changed, so that an open box does not look through the drawing's data at every frame.
//!
//! What the rows show (the data sets listed, their names and last refreshes, the box of the drawing) is read again when the window's generation or the drawing's revision moves, when the
//! drawing's data sets are others (`data.view` changes the order of their tabs and the box of the drawing and moves no revision), when another order is chosen, and when the Progress column
//! has a new word. A question answered and a refresh ended let go of the rows as well. Whether a file is trusted or due is in none of these and in no row: whoever acts on it asks the
//! engine then. Of the files `data.refresh_status` looks only at those a program said yes to, to see that they still lie in its folders.

use std::sync::{Arc, Weak};

use diacraft_engine::doc::data_sets::DataSets;

use super::{Dialog, Order, when_shown};
use crate::app::DiacraftApp;

/// What the rows of the box were read at.
struct ReadAt {
    generation: u64,
    revision: u64,
    /// The data sets as they were. Held weakly: their rows are not kept alive, and no other data sets take their place in memory while this is held.
    data_sets: Weak<DataSets>,
    order: Order,
    /// How many words the Progress column had said.
    progress: u64,
}

/// One row of the list.
#[derive(Clone, Debug)]
pub(super) struct Line {
    pub(super) set: u32,
    pub(super) name: String,
    pub(super) last: String,
    pub(super) progress: String,
}

/// The rows of the list and the Show this dialog box on file open box, with what they were read at.
#[derive(Default)]
pub(super) struct Kept {
    pub(super) lines: Arc<[Line]>,
    pub(super) on_open: bool,
    read_at: Option<ReadAt>,
}

impl ReadAt {
    fn is(&self, now: &ReadAt) -> bool {
        (self.generation, self.revision, self.order, self.progress) == (now.generation, now.revision, now.order, now.progress)
            && self.data_sets.ptr_eq(&now.data_sets)
    }
}

impl DiacraftApp {
    /// Reads the rows of the box `d` again when what they show may have changed since they were read.
    pub(super) fn keep_refresh_lines(&mut self, d: &mut Dialog) {
        let now = ReadAt {
            generation: self.ui.generation,
            revision: self.session.revision(),
            data_sets: self.session.document().map_or_else(Weak::new, |doc| Arc::downgrade(&doc.data_sets)),
            order: d.order,
            progress: self.ui.refresh.progress.said(),
        };
        if d.kept.read_at.as_ref().is_some_and(|read| read.is(&now)) {
            return;
        }
        let (lines, on_open) = self.refresh_lines(d.order);
        d.kept = Kept { lines: lines.into(), on_open, read_at: Some(now) };
    }

    /// Lets go of the rows the box keeps, so that they are read again at its next frame: a question was answered or a refresh ended.
    pub(super) fn drop_refresh_lines(&mut self) {
        if let Some(d) = self.ui.refresh.dialog.as_mut() {
            d.kept.read_at = None;
        }
    }

    /// The rows of the list, in the order the box has chosen, and whether the drawing shows the box when it opens.
    fn refresh_lines(&mut self, order: Order) -> (Vec<Line>, bool) {
        crate::work::count(|w| w.refresh_line_reads += 1);
        let (status, on_open) = self.refresh_status();
        let mut lines: Vec<Line> = status
            .into_iter()
            .filter(|s| s.listed)
            .map(|s| Line {
                set: s.set,
                last: when_shown(s.time.as_deref()),
                progress: self.ui.refresh.progress.word(s.set).to_owned(),
                name: s.name,
            })
            .collect();
        match order {
            Order::Tabs => {}
            Order::Name => lines.sort_by_key(|l| l.name.to_lowercase()),
            Order::NameBackwards => {
                lines.sort_by_key(|l| l.name.to_lowercase());
                lines.reverse();
            }
        }
        (lines, on_open)
    }
}
