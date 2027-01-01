//! Where the file puts what it holds: its pages, and on each the boxes and the paths, all counted from the corner of the page.

mod blocks;
mod board;
mod borders;
mod boxes;
mod choose;
mod ends;
mod frames;
mod glue;
mod hidden;
mod listed;
mod middles;
mod paths;
mod readings;
mod rows;
mod sheets;
mod sizes;
mod spot;
mod stacks;
mod unplaced;

use super::given::Given;
use crate::error::Error;
use crate::raw::{Raw, RawDiagram};

use board::Board;

/// The pages of the drawing, each with where everything on it stands. None at all: the file has no places, and DiaCraft lays it out as one page.
///
/// What a page holds is said by its `shapes` and `edges`, in the order they are drawn, each naming its element by a reference that has it `found`:
///
/// - A page with places is a `Source::Worked` diagram. Its shapes and edges have places from the page's corner, in the units it says, and what is wrong with the file's own places is told
///   here and nowhere else. A block or a call drawn open is a shape with `is_expanded`, and the steps of the set it opens are shapes beside it.
/// - A page without any is a `Source::Open` diagram, whose shapes only name what is on it.
///
/// What is not listed is not drawn, and is counted as missing unless it is `is_left_out` in `raw`, which is set here for what the file hides and for each connector that ends on it. A pool
/// that the file hides loses its frame by [`drop_frame`](super::pools::drop_frame). What stands in a set that no shape opens needs no mark: it is left out after this, and its block counted.
///
/// An end of a connector whose reference has nothing `found` is still without an element: one that is found here by the connector's path is written into the flow in `raw`, as the node it is
/// at or as `Owner::Point`. A connector with an end that is still without one after this is counted by its reference, and is not drawn. The envelope of a message flow is told already.
///
/// The rules run in the order of their numbers, each on what the one before it left.
pub(super) fn pages<'a>(raw: &mut Raw<'a>, given: &Given<'a>) -> Result<Vec<RawDiagram<'a>>, Error> {
    let mut board = Board::new(raw, given);
    choose::choose(&mut board);
    hidden::leave_out(&mut board);
    unplaced::leave_out(&mut board);
    sheets::find(&mut board);
    let has_places = board.is_placed.contains(&true);
    if has_places {
        middles::find(&mut board);
        readings::find(&mut board);
        stacks::stand(&mut board);
        blocks::open(&mut board);
        // What a block holds may be on a page of its own.
        board.mark_placed();
        frames::stand(&mut board);
    }
    borders::follow(&mut board);
    hidden::tell(&mut board);
    if !has_places && given.pages.is_empty() && board.pages.len() == 1 {
        return Ok(Vec::new());
    }
    sizes::tell(&mut board);
    borders::stand(&mut board);
    let by_path = ends::find(&mut board);
    paths::draw(&mut board, &by_path);
    rows::stand(&mut board);
    // The events on what stands in a row.
    borders::stand(&mut board);
    let diagrams = listed::list(&mut board);
    board.tell();
    Ok(diagrams)
}
