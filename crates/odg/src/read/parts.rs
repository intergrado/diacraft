//! A file read in parts, for a caller that has no room for a second drawing beside its own: the check after a save.
//!
//! **Two reads of the same bytes.** [`read_frame`] gives the drawing with all but the shapes of its pages, and the roll of each page: which shape stands at which place. [`read_parts`] then hands the
//! shapes over, as many at a time as the caller has room for, each as the plain read gives it.
//!
//! **Each of the two is a whole read**, whose steps after the pages meet an outline of each shape ([`outliner`]) in place of the shape. So each spends what the plain read spends, and a file that is
//! past a limit of the plain read is past it here. So is a third read, that of a file a save has just made: it takes of each shape what the writer asks ([`member_read`](super::member_read)).

mod finish;
mod frame;
mod hands;
pub(crate) mod outliner;
mod roll;
mod roll_head;
mod taking;

pub use frame::ReadFrame;
pub use roll::PageRoll;
pub use roll_head::RollHead;

use std::ops::ControlFlow;

use diacraft_doc::ShapeList;

use super::scope::Scoped;
use super::{ITEM_BYTES, Reader, read_by, scaled};
use crate::error::OdgError;
use crate::figures;
use crate::limits::Limits;
use crate::report::ReadReport;
use frame::Held;
use hands::Hands;
pub(in crate::read) use taking::{Taking, Weight};

/// Some of the shapes at the top level of a page, each with all that is in it.
#[derive(Clone, Debug)]
pub struct ShapesPart {
    /// The place of the page in the drawing.
    pub page: usize,
    /// The place of each shape in the roll of its page, ascending. The parts of a page hold each place of its roll once.
    pub places: Vec<usize>,
    /// The shapes, one for each of the places.
    pub shapes: ShapeList,
}

/// What takes the parts of a file, and may stop the read.
pub type TakesParts<'c> = dyn FnMut(ShapesPart) -> ControlFlow<()> + 'c;

/// Reads the drawing in `bytes` within `limits` as [`crate::read()`] does, but for the shapes of its pages: the pages hold none, and the rolls beside the drawing say which there are.
pub fn read_frame(bytes: &[u8], limits: &Limits) -> Result<(ReadFrame, ReadReport), OdgError> {
    let (mut orders, mut held) = (Vec::new(), Held::default());
    let read = |bytes: &[u8]| {
        let mut reader = Reader::new(limits);
        reader.scope = Scoped::in_parts(Taking::outlines());
        let read = read_by(&mut reader, bytes);
        let items = read.1.work.items.saturating_sub(reader.items_let_go());
        held = Held { items, stays: items, trees: reader.trees_held() };
        orders = reader.scope.taking().take().map(|taking| taking.into_orders()).unwrap_or_default();
        read
    };
    let (doc, mut report) = scaled::drawn(bytes, limits, read);
    let index = std::mem::take(&mut report.index);
    let mut frame = ReadFrame::of(doc?, &index, orders, held);
    drop(index);
    frame.stays(figures::held_by_a_frame(&frame, &report).div_ceil(ITEM_BYTES as u64));
    Ok((frame, report))
}

/// Reads the drawing in `bytes`, which gave `frame`, once more within `limits`, and gives `each` its shapes: a part whenever the shapes read since the last one hold `most_bytes`, and one at the end of
/// a page. A part holds one shape at the least, however large it is. The pages come in the order they are read in. Once `each` breaks, the read ends without an error.
///
/// What `frame` and its report hold counts among the items that may be held at once ([`Limits::max_held_items`]), by what they weigh. A part is held to a quarter of what is left beside what the first read
/// took, which this one takes again, and its trees: so a shape that takes less than the rest of it has room whatever was read before it.
pub fn read_parts(bytes: &[u8], limits: &Limits, frame: &ReadFrame, most_bytes: u64, each: &mut TakesParts<'_>) -> Result<ReadReport, OdgError> {
    let may_hold = (limits.max_held_items as u64).saturating_sub(frame.held().stays);
    let enough = most_bytes.div_ceil(ITEM_BYTES as u64).min(may_hold.saturating_sub(frame.held().items).saturating_sub(frame.held().trees) / 4);
    let limits = &Limits { max_held_items: usize::try_from(may_hold).unwrap_or(usize::MAX), ..limits.clone() };
    let mut stopped = false;
    let read = |bytes: &[u8]| {
        let mut reader = Reader::new(limits);
        reader.scope = Scoped::in_parts(Taking::shapes(Hands::new(frame, enough, each)));
        let read = read_by(&mut reader, bytes);
        stopped = reader.scope.taking().as_ref().is_some_and(|taking| taking.was_stopped());
        read
    };
    let (doc, report) = scaled::drawn(bytes, limits, read);
    if stopped { Ok(report) } else { doc.map(|_| report) }
}
