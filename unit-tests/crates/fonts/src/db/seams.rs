//! Seams for the tests of this crate and the crates above: the font database with its own scan time, byte limits and range limit, and the
//! search for a cluster told face by face.

use std::path::PathBuf;

use super::Question;
use super::search::Wanted;
use super::{CoverStep, CoverTrace, FontDb, FontStyle, is_ignorable};
use crate::catalog::{Budgets, Entry, MAX_ENTRIES, Origin, Round, Source};
use crate::face::parts_of;

impl FontDb {
    /// As [`FontDb::with_font_dirs`] with a time of its own for the scan, for tests that cannot wait for eight seconds.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn with_font_dirs_for(dirs: &[PathBuf], scan_time: std::time::Duration) -> FontDb {
        let mut entries = FontDb::built_in();
        let mut clock = std::time::Instant::now;
        crate::system::scan_for(dirs, Origin::System, MAX_ENTRIES, &mut entries, scan_time, scan_time, &mut clock);
        FontDb::build(entries)
    }

    /// Change the two byte limits (whole files held, `cmap` bytes read), for tests that cannot make a gigabyte of fonts. Call it
    /// before the database is used.
    pub fn with_byte_limits(mut self, held: u64, indexed: u64) -> FontDb {
        self.budgets = Budgets::with_caps(held, indexed);
        self
    }

    /// Change the most ranges of code points kept from `cmap` tables, for the same tests. Call it before the database is used.
    pub fn with_range_limit(mut self, ranges: u64) -> FontDb {
        self.budgets = std::mem::take(&mut self.budgets).with_ranges_cap(ranges);
        self
    }

    /// The search [`FontDb::covering_checked`] makes for `cluster`, face by face, for a diagnostic: every face in the order the search looks
    /// at them, with the pass it is looked at in and what the search's test made of it, and the face the search takes. This goes on to the
    /// last face, so it loads every face whose `cmap` has the cluster, and it is not remembered.
    pub fn explain_cover(&self, cluster: &[char]) -> CoverTrace {
        let wanted: Vec<char> = cluster.iter().copied().filter(|c| !is_ignorable(*c)).collect();
        let mut trace = CoverTrace { wanted: wanted.clone(), ..CoverTrace::default() };
        let Some(&first) = wanted.first() else { return trace };
        let parts = parts_of(&wanted);
        let asked = Wanted { chars: &wanted, parts: parts.as_deref(), bold: false };
        let taken = self.search_covering(&wanted, FontStyle::default(), Question::Cluster).0;
        for (pass, i) in
            [Round::Faces, Round::CarriedHan, Round::Fallback, Round::Handwriting].into_iter().flat_map(|round| self.passes(first, round))
        {
            let Some(e) = self.entries.get(i) else { continue };
            let (verdict, face) = self.judge(e, asked);
            if Some(i) == taken {
                trace.chosen = Some(trace.steps.len());
            }
            trace.steps.push(CoverStep {
                family: e.info.family.clone(),
                style: e.info.style.clone(),
                origin: e.origin,
                file: e.file(),
                index: face_index(e),
                pass,
                verdict,
                face: face.cloned(),
            });
        }
        trace
    }
}

/// The face's index in its file or collection: 0 for a plain font.
fn face_index(e: &Entry) -> u32 {
    match &e.source {
        Source::Static { index, .. } | Source::Shared { index, .. } => *index,
        #[cfg(not(target_arch = "wasm32"))]
        Source::File { index, .. } => *index,
    }
}
