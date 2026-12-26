//! **The sets of an outline as faces** (items 2 and 4): the figure of a cube, a can or a sheet, and each face drawn over it, lighter or darker.
//!
//! A path ends a set of subpaths with `N`, and a drawing of ODF paints set after set. The model fills all the sections of a shape together by odd crossings, so a face would be a hole: the reader
//! says in the row [`FACES_ROW`](diacraft_doc::FACES_ROW) of the `User` section which set each section is of, and gives a set that lies whole on one before it `NoFill` 1, for a program that does
//! not know the row.
//!
//! **Cost**: the points of two sets are compared only in an outline of two filled sets or more, of at most [`MOST_SETS`] sets and [`MOST_ROWS`] rows, and are counted over the whole read
//! ([`ReadWork::face_steps`](crate::ReadWork)): past [`MOST_STEPS`] a set that lies on another keeps its `NoFill` 0. The row is made whatever the outline costs, charged as any row.

mod ring;
mod shades;

use std::sync::Arc;

use diacraft_doc::{Face, Row, Shade, faces_text};

use super::{Space, Subpath, named_row};
use crate::error::OdgError;
use crate::read::values::cells;
use crate::read::{Reader, cost};
use ring::Ring;
pub(super) use shades::letter_shade;

/// The most sets of an outline that are compared.
const MOST_SETS: usize = 64;

/// The most rows of an outline whose sets are compared.
const MOST_ROWS: usize = 1_024;

/// The most points held against edges in one read.
const MOST_STEPS: u64 = 200_000_000;

/// The row for the outline `secs` of a shape whose `draw:type` is `ty` (`None` for no such attribute), and the `NoFill` of the sets that lie on others. `None` for an outline of fewer than two
/// filled sets, which is left as it is.
pub(super) fn read_faces(r: &mut Reader, space: Space, ty: Option<&str>, secs: &mut [Subpath]) -> Result<Option<Arc<Row>>, OdgError> {
    let faces = numbered(ty, secs);
    let sets = faces.iter().flatten().map(|face| face.set).max().unwrap_or(0);
    if sets < 2 {
        return Ok(None);
    }
    let text = faces_text(&faces);
    r.take_items(cost::ROW)?;
    r.take_cells(1)?;
    r.take_bytes(text.len())?;
    let rows = secs.iter().fold(0_usize, |sum, sec| sum.saturating_add(sec.rows.len()));
    if usize::from(sets) <= MOST_SETS && rows <= MOST_ROWS {
        lay_on_the_figure(r, space, secs);
    }
    Ok(Some(named_row(diacraft_doc::FACES_ROW, vec![("Value", cells::text(&text))])))
}

/// The set of each section, by its number among the filled ones, and its shade.
fn numbered(ty: Option<&str>, secs: &[Subpath]) -> Vec<Option<Face>> {
    let by_letter = shades::is_shaded_by_letters(ty);
    let (mut set, mut last) = (0_u16, None);
    secs.iter()
        .map(|sec| {
            if sec.no_fill {
                return None;
            }
            if last.replace(sec.set) != Some(sec.set) {
                set = set.saturating_add(1);
            }
            let letter = sec.shade.filter(|_| by_letter);
            let shade =
                letter.map_or_else(|| Shade { percent: shades::of_type(ty, set), by_letter: false }, |percent| Shade { percent, by_letter: true });
            Some(Face { set, shade })
        })
        .collect()
}

/// Marks each filled set that lies whole on one before it, which is given `NoFill` 1 for it.
fn lay_on_the_figure(r: &mut Reader, space: Space, secs: &mut [Subpath]) {
    let mut before: Vec<Vec<Ring>> = Vec::new();
    for set in secs.chunk_by_mut(|a, b| a.set == b.set).filter(|set| set.first().is_some_and(|sec| !sec.no_fill)) {
        let steps = &mut r.report.work.face_steps;
        if *steps > MOST_STEPS {
            return;
        }
        // A set with a row that draws no line of numbers is neither.
        let Some(rings) = set.iter().map(|sec| Ring::of(&sec.rows, space)).collect::<Option<Vec<Ring>>>() else { continue };
        if before.iter().any(|figure| rings.iter().all(|ring| ring.is_on(figure, steps))) {
            for sec in set {
                sec.is_covered = true;
            }
        }
        before.push(rings);
    }
}
