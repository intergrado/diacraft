//! The connection points of a cell and the places of the ends glued to it, as the shares of its box that draw.io reads (of
//!
//! * **A cell with a `direction`** has its fixed points turned by draw.io with its drawing. DiaCraft's frame does not turn, so each share is turned back before it is written. A shape
//!   that keeps `anchorPointDirection=0`, and an annotation, whose frame is turned, have theirs written as they are.
//! * **A cell with a flip** has its fixed points mirrored by draw.io where their perimeter is off: that of an end is written off, and that of a point of its own by a third number, 0.

use diacraft_doc::{CellAddr, RowKey, SectionKey, Shape, ShapeRef, SheetRef};
use diacraft_geom::kurbo::{Rect, Size};
use diacraft_mxfile::library;
use diacraft_mxfile::style::Direction;
use diacraft_mxfile::write::share;

use super::super::super::{MAX_ROWS, lane, outline};
use super::super::table_row;
use super::kept_name::library_keys;
use super::{Mapper, NamedFigure, Node, drawn_as_master, keeps_library_name, user_text};
use crate::draw::pictures::shown_foreign;
use crate::draw::route::P;

impl Mapper<'_, '_> {
    /// The connection points: each `Connection` row as shares of the box of `w` by `h` from its top left, in order; `[]` for none. `turn` is the direction by which draw.io
    /// turns them ([`Mapper::turn_of_points`]), and `flipped` says that the cell has a flip. `None` when the shape is past its own [`MAX_ROWS`] or past what is left of the drawing's
    /// budget: it is written with no `points` key, so the editor offers its own points, and counted once for the shape.
    pub(super) fn points(&mut self, sheet: &SheetRef, shape: &Shape, (w, h): (f64, f64), (turn, flipped): (Direction, bool)) -> Option<String> {
        // A library shape drawn as a master of DiaCraft's writes the points of its own only: the master's are its library shape's own in draw.io (S-R52, the one exception to this rule).
        let own = drawn_as_master(self.reader, sheet, shape).is_some();
        let rows = self.connection_rows(sheet, shape, own)?;
        if own && rows.is_empty() {
            return None;
        }
        let (reader, far) = (self.reader, lane::far_mirror(self.reader, sheet, self.is_hidden(sheet)));
        let shares = rows.into_iter().map(|key| {
            let value = |name: &str| reader.addr_number(sheet, &CellAddr::in_row("Connection", None, key.clone(), name));
            let x = if w.abs() > 1e-12 { value("X") / w } else { 0.0 };
            let y = if h.abs() > 1e-12 { 1.0 - value("Y") / h } else { 0.0 };
            turn.turned_back(far((x, y)))
        });
        Some(join_shares(shares, flipped))
    }

    /// The `Connection` row keys of `shape` on `sheet` within the shape's and the drawing's budgets: its own rows for a library shape drawn as a master (`own`), else the effective rows.
    /// A library shape's own row holds cells of its own; an instance also holds its master's rows, inherited with the values they have on the shape, and its own rows are its points in draw.io.
    /// `None` after counting the shape when it is past either budget; a list with no rows when there are none.
    fn connection_rows(&mut self, sheet: &SheetRef, shape: &Shape, own: bool) -> Option<Vec<RowKey>> {
        let key = SectionKey::new("Connection", None);
        let (count, own_keys) = if own {
            let Some(section) = shape.sheet.section(&key) else { return Some(Vec::new()) };
            let own_row = |row: &diacraft_doc::Row| !row.del && row.cells.values().any(|cell| cell.origin() == diacraft_doc::Origin::Local);
            let keys: Vec<RowKey> = section.rows.iter().filter(|row| own_row(row)).filter_map(|row| row.key("Connection")).collect();
            (keys.len(), Some(keys))
        } else {
            let Some(held) = self.reader.resolver().rows_held(sheet, &key) else { return Some(Vec::new()) };
            (held, None)
        };
        if count > MAX_ROWS || count > self.point_rows.left() {
            self.count("drawio_write_points_dropped", shape);
            return None;
        }
        let keys = match own_keys {
            Some(keys) => keys,
            None => match self.reader.resolver().effective_rows_within(sheet, &key, MAX_ROWS) {
                Some(Ok(rows)) => rows.iter().map(|row| row.key.clone()).collect(),
                Some(Err(_)) => {
                    self.count("drawio_write_points_dropped", shape);
                    return None;
                }
                None => return Some(Vec::new()),
            },
        };
        self.point_rows.take(count);
        Some(keys)
    }

    /// The connection points of a shape whose cell is the box `rect` (page px) and not its own frame: each `Connection` row's place on the page as shares of that box. `None` as
    /// [`Mapper::points`] gives it.
    pub(in crate::draw::copy::diagram_copy) fn points_in(&mut self, node: &Node, sheet: &SheetRef, shape: &Shape, rect: Rect) -> Option<String> {
        let rows = self.connection_rows(sheet, shape, false)?;
        let reader = self.reader;
        let shares = rows.into_iter().map(|key| {
            let value = |name: &str| reader.addr_number(sheet, &CellAddr::in_row("Connection", None, key.clone(), name));
            let at = self.px(node.to_page(reader, (value("X"), value("Y"))), (0.0, 0.0));
            let x = if rect.width() > 1e-12 { (at.0 - rect.x0) / rect.width() } else { 0.0 };
            let y = if rect.height() > 1e-12 { (at.1 - rect.y0) / rect.height() } else { 0.0 };
            (x, y)
        });
        Some(join_shares(shares, false))
    }

    /// The place `at` (page px) as shares of the box the cell of the shape `id` is, from the top left: `None` for a shape whose cell is its own frame.
    pub(in crate::draw::copy::diagram_copy) fn share_in_box(&mut self, id: u32, at: P) -> Option<P> {
        self.written_box(id).map(|(rect, _)| share_of(rect, at))
    }

    /// Where connection point `index` of shape `id` is, as shares of the box its cell is, from the top left: its own frame's, or for a curve written as a vertex its path's box,
    /// as its `points` are.
    pub(in crate::draw::copy::diagram_copy) fn point_share(&mut self, id: u32, index: u32) -> Option<P> {
        let at = self.refs.get(&id)?.clone();
        let rect = self.written_box(id).map(|(rect, _)| rect);
        // The points are on the page.
        let point = self.reader.connection_points_within(&at, MAX_ROWS)?.into_iter().find(|p| p.index == index)?;
        if let Some(rect) = rect {
            return Some(share_of(rect, self.px((point.x, point.y), (0.0, 0.0))));
        }
        Some(self.frame_share(&at, (point.x, point.y), id))
    }

    /// Where the place `at` of the page (drawing units, y up) is in the own frame of shape `id`, as shares of its box from the top left: `None` for a shape whose cell is not its own
    /// frame (a one-dimensional one, written as an edge or as a vertex of its path). The shape's turn and flips are taken back, as draw.io puts them on a constraint point again, and
    /// so is the turn of a `direction` it is written with.
    pub(in crate::draw::copy::diagram_copy) fn share_in_frame(&mut self, id: u32, at: P) -> Option<P> {
        let shape = self.refs.get(&id)?.clone();
        if self.written_box(id).is_some() {
            return None;
        }
        Some(self.frame_share(&shape, at, id))
    }

    /// The place `at` of the page (drawing units) carried back into the own frame of `shape`, whose `ID` is `id`, as shares of the box of its cell from the top left.
    fn frame_share(&mut self, shape: &ShapeRef, at: P, id: u32) -> P {
        let sheet = SheetRef::Shape(shape.clone());
        let (w, h) = (self.n(&sheet, "Width"), self.n(&sheet, "Height"));
        let (x, y) = self.reader.pose(&sheet).down(self.reader.point_from_page(shape, at));
        let over = |v: f64, size: f64| if size.abs() > 1e-12 { v / size } else { 0.0 };
        let in_frame = (over(x, w), if h.abs() > 1e-12 { 1.0 - over(y, h) } else { 0.0 });
        self.turn_of(id).turned_back(lane::far_mirror(self.reader, &sheet, self.is_hidden(&sheet))(in_frame))
    }

    /// The direction by which draw.io turns the fixed points of the shape `id`, found once: that of the style its cell is written with, whether the cell is written already or not.
    fn turn_of(&mut self, id: u32) -> Direction {
        if let Some(held) = self.turns.get(&id) {
            return *held;
        }
        let found = self.find_turn(id).unwrap_or(Direction::East);
        self.turns.insert(id, found);
        found
    }

    fn find_turn(&self, id: u32) -> Option<Direction> {
        let (cell, node) = (self.ids.get(&id)?, Node::of(self.refs.get(&id)?.clone()));
        let (reader, sheet, shape) = (self.reader, node.sheet(), self.reader.resolver().shape(node.at())?);
        // Most shapes have no name of draw.io's, and so no `direction`: they are left here, before their outline is read. A picture is written as one.
        let picture = || shown_foreign(reader.resolver(), node.at(), shape).is_some_and(|foreign| foreign.picture.is_some());
        if !keeps_library_name(reader, &sheet) || keeps_points_unturned(self, &sheet) || picture() || self.turned_node(&node, &sheet, shape).is_some()
        {
            return None;
        }
        let (sections, cut) = outline::shown_for(reader, &sheet, self.rows, self.is_hidden(&sheet));
        let style = match NamedFigure::of(self, &node, &sheet, shape, (sections.as_slice(), cut)) {
            Some(figure) => {
                let mut style = Vec::new();
                figure.keys(&mut style);
                style
            }
            None => {
                let size = Size::new(self.n(&sheet, "Width"), self.n(&sheet, "Height"));
                let walked = outline::walk_all(&sections, size);
                let named = table_row::named_of(reader, &sheet, (&sections, &walked, cut), (size, self.n(&sheet, "Rounding").max(0.0)));
                library_keys(reader, &sheet, shape, (&sections, cut), named.as_deref())?
            }
        };
        self.turn_of_points(&node, cell, &style)
    }

    /// The `direction` of `style`, the style so far of the cell `cell` of the shape of `node`, when it turns the cell's fixed points in the shape's frame. `None` for a cell with none; for an
    /// annotation, whose frame is turned by it; and for a group with a front cell, which has the `direction`, while the points are on the group's own cell.
    pub(super) fn turn_of_points(&self, node: &Node, cell: &str, style: &[(&'static str, String)]) -> Option<Direction> {
        if node.direction().is_some() || self.stems.fronted.contains(cell) {
            return None;
        }
        // A key said twice has its last value.
        let word = style.iter().rev().find(|(key, _)| *key == "direction").map(|(_, word)| word.as_str())?;
        Some(Direction::named(word)).filter(|direction| *direction != Direction::East)
    }
}

/// Whether the shape keeps draw.io's `anchorPointDirection=0`: its `direction` turns its drawing and not its fixed points.
pub(super) fn keeps_points_unturned(mapper: &Mapper<'_, '_>, sheet: &SheetRef) -> bool {
    user_text(mapper.reader, sheet, library::ANCHOR_ROW).as_deref() == Some("0")
}

/// The place `at` as shares of the box `rect`, from its top left. A box of no height or width (a line, or its frame) has the place at the start of it: what is left of a turn's rounding
/// is no size.
fn share_of(rect: Rect, at: P) -> P {
    let share = |v: f64, from: f64, size: f64| if size > 1e-6 { (v - from) / size } else { 0.0 };
    (share(at.0, rect.x0, rect.width()), share(at.1, rect.y0, rect.height()))
}

/// The shares `(x, y)` as a `points` value: each pair from its top left, rounded to four decimals, joined. On a cell that is `flipped` each has its perimeter off, by which draw.io
/// mirrors it with the shape.
fn join_shares(points: impl IntoIterator<Item = (f64, f64)>, flipped: bool) -> String {
    let perimeter = if flipped { ",0" } else { "" };
    let pairs: Vec<String> = points.into_iter().map(|(x, y)| format!("[{},{}{perimeter}]", share(x), share(y))).collect();
    format!("[{}]", pairs.join(","))
}
