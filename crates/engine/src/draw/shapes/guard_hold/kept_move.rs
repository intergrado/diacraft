//! The cells of a shape's own move that a `GUARD` keeps, and the axes of the move they hold.

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::{Guarded, keeps};
use crate::draw::move_lock::{MoveLock, left_of};
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::shapes::moved_cells;

/// The cells of a shape's own move (its pin, or the ends of a line that are not glued, MOVE-1D) that a `GUARD` keeps, and the axes of the
/// move they hold: an axis is held when every cell the move writes on it is kept, as a move lock holds it. A line with one end
/// kept moves the other.
#[derive(Clone, Debug, Default)]
pub(crate) struct KeptMove {
    x: Vec<&'static str>,
    y: Vec<&'static str>,
    axes: MoveLock,
}

impl KeptMove {
    /// What the guards of the shape `id` at `sheet` keep of its move.
    pub(crate) fn of(doc: &Document, page: u32, reader: &Reader<'_>, id: u32, sheet: &SheetRef) -> KeptMove {
        // Asked of the cells first: the cells a move writes are found by a look at the page's glue, which most shapes need not pay for.
        let cells: &[[&str; 2]] = if reader.is_one_d(sheet) { &[["BeginX", "BeginY"], ["EndX", "EndY"]] } else { &[["PinX", "PinY"]] };
        if !cells.iter().flatten().any(|cell| keeps(reader, sheet, cell)) {
            return KeptMove::default();
        }
        let moved = moved_cells(doc, page, reader, id, sheet);
        let x: Vec<&'static str> = moved.iter().map(|(x, _)| *x).filter(|cell| keeps(reader, sheet, cell)).collect();
        let y: Vec<&'static str> = moved.iter().map(|(_, y)| *y).filter(|cell| keeps(reader, sheet, cell)).collect();
        let held = |kept: &[&str]| !moved.is_empty() && kept.len() == moved.len();
        let axes = MoveLock { x: held(&x), y: held(&y) };
        KeptMove { x, y, axes }
    }

    /// The axes of a move of the shape `id` that its move locks and its guards hold, for a drag that is shown before its release.
    pub(crate) fn locks(doc: &Document, page: u32, reader: &Reader<'_>, id: u32, sheet: &SheetRef) -> MoveLock {
        KeptMove::of(doc, page, reader, id, sheet).with(MoveLock::of(reader, sheet))
    }

    /// Whether any cell of the move is kept.
    pub(crate) fn any(&self) -> bool {
        !self.x.is_empty() || !self.y.is_empty()
    }

    /// Whether the move's cell `name` is kept.
    pub(crate) fn keeps_cell(&self, name: &str) -> bool {
        self.x.iter().chain(&self.y).any(|cell| *cell == name)
    }

    /// The locks `lock` and the axes the guards hold.
    pub(crate) fn with(&self, lock: MoveLock) -> MoveLock {
        MoveLock { x: lock.x || self.axes.x, y: lock.y || self.axes.y }
    }

    /// The locks `lock` and what the guards keep of one end of a line, the end whose cells are `x` and `y`.
    pub(crate) fn at_end(&self, lock: MoveLock, [x, y]: [&str; 2]) -> MoveLock {
        MoveLock { x: lock.x || self.keeps_cell(x), y: lock.y || self.keeps_cell(y) }
    }

    /// Remembers the cells a move by `own` (in the frame of the shape's parent) is kept from: those of an axis it goes along.
    pub(crate) fn note(&self, id: u32, own: P, guarded: &mut Guarded) {
        let along = [(own.0 != 0.0, &self.x), (own.1 != 0.0, &self.y)];
        for (_, cells) in along.iter().filter(|(goes, _)| *goes) {
            for cell in cells.iter() {
                guarded.add(id, cell);
            }
        }
    }
}

/// Holds the move of each of `paths` (each with where it is and the distance on the page it is to go) along the axes a `GUARD` keeps: the
/// distance becomes what is left, and `locks` (in the same order, `hold_named`'s) gain the axes. → the cells kept.
pub(crate) fn hold_moves(doc: &Document, page: u32, paths: &mut [(u32, ShapeRef, P)], locks: &mut [MoveLock]) -> Guarded {
    let reader = Reader::new(doc);
    let mut guarded = Guarded::default();
    for ((id, at, d), lock) in paths.iter_mut().zip(locks) {
        if *d == (0.0, 0.0) {
            continue;
        }
        let kept = KeptMove::of(doc, page, &reader, *id, &SheetRef::Shape(at.clone()));
        if !kept.any() {
            continue;
        }
        let own = if at.path.len() <= 1 { *d } else { reader.vector_from_page(at, *d) };
        kept.note(*id, own, &mut guarded);
        *lock = kept.with(*lock);
        *d = left_of(&reader, at, *lock, *d);
    }
    guarded
}
