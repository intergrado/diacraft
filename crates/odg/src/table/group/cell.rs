//! A cell of a table as a member of its group: a rectangle with its words, at a share of the group.

use std::sync::Arc;

use diacraft_doc::{Cell, CellMark, CellName, Links, MemberMark, Shape, ShapeType, Sheet, Value};

use super::super::{Grid, GridCell, VerticalAlign};
use super::frame::Frame;
use super::outline::outline;
use super::shares::Shares;
use super::ties::Ties;

/// The corners of a rectangle as shares of its box, from the lower left, the first a move.
const RECTANGLE: [(bool, f64, f64); 5] = [(true, 0.0, 0.0), (false, 1.0, 0.0), (false, 1.0, 1.0), (false, 0.0, 1.0), (false, 0.0, 0.0)];

/// The box of a cell as shares of the group: its middle from the left and from the bottom, and its sides.
struct Place {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// Puts a member for each cell of `grid` at the end of `members`, in the order of the table, the first with the `ID` `first_member`. `None` when an `ID` would pass 32 bits or a cell leaves the grid.
pub(super) fn cells(members: &mut Vec<Arc<Shape>>, grid: &Grid, shares: &Shares, frame: &Frame, first_member: u32) -> Option<()> {
    let outline = Arc::new(outline(RECTANGLE, true));
    let mut ties = Ties::new(frame.id);
    for cell in &grid.cells {
        let id = first_member.checked_add(u32::try_from(members.len()).ok()?)?;
        let place = place_of(cell, shares)?;
        let mut member = Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet_of(cell, &place, frame, &mut ties)), ..Shape::new(id) };
        Arc::make_mut(&mut member.sheet).sections.push(Arc::clone(&outline));
        member.text = cell.words.text.clone();
        let mark =
            CellMark { row: cell.row, column: cell.column, rows_spanned: cell.rows_spanned, columns_spanned: cell.columns_spanned, old_height: None };
        super::mark(&mut member, MemberMark::Cell(mark));
        members.push(Arc::new(member));
    }
    Some(())
}

/// The middle and sides of the cell, as shares of the group.
fn place_of(cell: &GridCell, shares: &Shares) -> Option<Place> {
    let (left, right) = (shares.column(cell.column)?, shares.column(cell.column.checked_add(cell.columns_spanned)?)?);
    let (top, bottom) = (shares.row(cell.row)?, shares.row(cell.row.checked_add(cell.rows_spanned)?)?);
    let (width, height) = (right - left, bottom - top);
    Some(Place { x: left + width / 2.0, y: 1.0 - (top + height / 2.0), width, height })
}

/// The sheet of the cell: what its words need, and over that its place, fill, margins, vertical place, no line and the table's layer. It links to no style.
fn sheet_of(cell: &GridCell, place: &Place, frame: &Frame, ties: &mut Ties) -> Sheet {
    let mut sheet = cell.words.sheet.clone();
    sheet.links = Links::default();
    let (width, height) = (frame.width * place.width, frame.height * place.height);
    let mut put = |name: &str, value: Cell| {
        sheet.cells.insert(CellName::new(name), value);
    };
    put("PinX", ties.share("Width", place.x, frame.width));
    put("PinY", ties.share("Height", place.y, frame.height));
    put("Width", ties.share("Width", place.width, frame.width));
    put("Height", ties.share("Height", place.height, frame.height));
    let [x, y] = ties.middle(width, height);
    put("LocPinX", x);
    put("LocPinY", y);
    put_look(&mut put, cell);
    if let Some(layer) = &frame.layer {
        put("LayerMember", layer.clone());
    }
    sheet
}

/// The fill, the line that is not drawn, the margins and where the words stand.
fn put_look(put: &mut impl FnMut(&str, Cell), cell: &GridCell) {
    let number = |n: f64| Cell::constant(Value::number9(n));
    match &cell.fill {
        Some(fill) => {
            put("FillPattern", number(1.0));
            put("FillForegnd", Cell::constant(Value::from_text(&fill.colour)));
            put("FillForegndTrans", number(fill.transparency.clamp(0.0, 1.0)));
        }
        None => put("FillPattern", number(0.0)),
    }
    put("LinePattern", number(0.0));
    let margins = [
        ("LeftMargin", cell.margins.left),
        ("TopMargin", cell.margins.top),
        ("RightMargin", cell.margins.right),
        ("BottomMargin", cell.margins.bottom),
    ];
    for (name, margin) in margins {
        put(name, number(margin.max(0.0)).with_unit("IN"));
    }
    let align = match cell.vertical_align {
        VerticalAlign::Top => 0.0,
        VerticalAlign::Middle => 1.0,
        VerticalAlign::Bottom => 2.0,
    };
    put("VerticalAlign", number(align));
}
