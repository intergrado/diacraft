//! The connection points of a shape an `.odg` reader made, as the model writer writes them for the pose the shape has now.
//!
//! LibreOffice measures a `draw:glue-point` element on the box the shape takes up on the page, so the elements the shape kept of its file are its rows only while that box
//! stands as it stood: a turn, a flip or a resize of a turned outline has them written again. A save into the file does the same (`write::changes::compare::points_edit`,
//! [`crate::write::splice::shapes::glue`]).

use super::picture_glue;
use crate::read::{Boxed, Place};
use crate::write::changes::compare::{
    NamedPoint, WORDS_TURNED_GLUE, is_outline, off_the_quarter_turns, rows_ride, standard_point_moves, turn_or_flips_changed,
};
use crate::write::elements::geometry::{GlueFrame, LineBox, glue_rows_of, line_rows_of};
use crate::write::elements::own::{self, PageTurn};
use crate::write::elements::shapes::{Editor, Kind, LineGlue, NewShape, WriteError, local_of, rebuilt_connection, row_inside, rows_are_own};
use crate::write::markup::emit::Pfx;
use crate::write::model::shapes_as_read::{AsRead, place_as_read, size_as_read};
use crate::write::splice::shapes::glue::{Frames, ModelPoints};

/// What the element of a shape says of its rows beside its glue point elements.
#[derive(Clone, Copy)]
pub(in crate::write::elements::shapes) struct Listing {
    /// The row the elements start at of a custom shape that writes the geometry its file held: past the four standard ones and the points the geometry lists, `None` when the shape's rows are
    /// its own glue points, which the geometry lists.
    pub held_first: Option<usize>,
    /// The shape is written as a custom shape whose geometry is made from its rows.
    pub from_rows: bool,
    /// The mirrors the element had in the file ([`as_it_stood`]).
    pub mirrors: (bool, bool),
}

impl Editor<'_, '_> {
    /// What the pose a shape of the model path has now says against the one its file gave it, by the two rules a save into the file has too:
    ///
    /// * whether its `Connection` rows are carried in DiaCraft's data, its markup giving them back elsewhere ([`rows_ride`]), also where the file it was read from had them there already
    ///   ([`is_off_its_frame`]);
    /// * **the refusal, in the words of a turn of a shape of the file, of a connector glued at a standard point of a polygon, a polyline or a path that LibreOffice would end elsewhere**
    ///   ([`standard_point_moves`]): `glued` is the standard rows connectors are glued at, and whether they are named as the shape's own glue points.
    ///
    /// A shape no `.odg` reader made has no pose of a file, and neither applies; nor to a segment, whose turn is its ends' own.
    pub(in crate::write::elements::shapes) fn pose_since_read(
        &mut self,
        n: &NewShape,
        kind: Kind,
        (glued, listed): (&[u32], bool),
    ) -> Result<bool, WriteError> {
        let sheet = &*n.shape.sheet;
        let Some(read) = self.kept.read.as_ref().filter(|_| sheet.cell("BeginX").is_none()) else { return Ok(false) };
        let Some(page) = n.outer_turn.then(sheet) else { return Ok(false) };
        let Some(framed) = GlueFrame::on_page(sheet, page, Boxed::Frame) else { return Ok(false) };
        let mut steps = 0;
        let was = as_it_stood(sheet, (read, kind), self.kept.read_mirrors, framed.size, &mut steps);
        if is_outline(&read.element) && turn_or_flips_changed((was.place.angle, was.place.flip), (framed.place.angle, framed.place.flip)) {
            for &row in glued {
                let point = match kind {
                    Kind::Plain => NamedPoint::Outline,
                    _ if listed => NamedPoint::Listed { inside: row_inside(sheet, row, &framed) },
                    _ => NamedPoint::FrameSide { turned_outline: off_the_quarter_turns(was.place.angle) },
                };
                if standard_point_moves(point) {
                    return Err(WriteError::Unsupported(WORDS_TURNED_GLUE));
                }
            }
        }
        let now = GlueFrame::standing(sheet, (page, framed.size), element_of(read), &mut steps);
        let ride = rows_ride(sheet, &read.element, (&was, &now), &mut steps) || (kind == Kind::Plain && is_off_its_frame(sheet, &now));
        self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        Ok(ride)
    }

    /// The glue point elements the model writer writes of a shape the `.odg` reader made, for the rows the session changed and for the box the shape takes up on the page now
    /// ([`ModelPoints`]): of the shapes [`first_element`] names. `None` for any other shape (a line and a picture with points of their own write all their rows themselves, [`LineGlue`],
    /// [`picture_glue::of`]), and when the rows are not ones the elements can say.
    pub(in crate::write::elements::shapes) fn model_points(
        &mut self,
        n: &NewShape,
        kind: Kind,
        read: Option<&AsRead>,
        listing: Listing,
        pfx: &Pfx,
    ) -> Result<Option<ModelPoints>, WriteError> {
        let sheet = &*n.shape.sheet;
        let Some(read) = read else { return Ok(None) };
        let mut steps = 0;
        let Some(first) = first_element(n, (kind, read), listing, self.work.model_path, &mut steps) else { return Ok(None) };
        // The elements are in the page's axes: from the turn and flips the page shows the shape with.
        let page = n.outer_turn.then(sheet).ok_or(WriteError::Unsupported("a new shape whose frame is not numbers"))?;
        let rows: usize = sheet.sections.iter().filter(|s| s.name.as_str() == "Connection").map(|s| s.rows.len()).sum();
        self.work.charge_steps(rows)?;
        let (points, now, was, moved) = if kind == Kind::Line {
            let Some((points, now)) = line_rows_of(sheet, &n.outer, LineBox::Ends, &mut steps) else { return Ok(None) };
            // A line holds no turn of its own: its ends say it, and its elements are the file's while they are where the file had them.
            (Some(points), now, None, !own::ends(sheet, &n.outer).is_some_and(|ends| self.ends_as_read(read, ends)))
        } else {
            let element = if kind == Kind::Custom { ("custom-shape", None) } else { element_of(read) };
            let Some(mut now) = GlueFrame::of_element(sheet, page, element, &mut steps) else { return Ok(None) };
            let was = as_it_stood(sheet, (read, kind), listing.mirrors, now.size, &mut steps);
            // A frame that holds more than its text box says no flips of its own, which are DiaCraft's data: a reader places its points in the frame the element says.
            if read.more_than_text && kind == Kind::Plain {
                now.place.flip = was.place.flip;
            }
            // An outline the session edited has another box than the one its elements were read in, and a shape whose box is not measured is read in its own frame.
            let edited = is_outline(&read.element) && !read.outline_holds;
            (glue_rows_of(sheet), now, Some(was), now.place.boxed != Boxed::Own && (edited || now.moved_since(&was)))
        };
        self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        let frames = Frames { now: &now, was: was.as_ref() };
        let Some(points) = points.and_then(|rows| ModelPoints::of((sheet, &rows), first, &frames, moved, pfx)) else { return Ok(None) };
        self.work.charge_copy(points.made.len(), self.limits)?;
        Ok(Some(points))
    }
}

/// The first row of the shape that is a `draw:glue-point` element of its own number: past the four standard ones, and past the points the geometry its file held lists. `None` for a shape whose
/// element has none, or says all its rows another way.
fn first_element(n: &NewShape, (kind, read): (Kind, &AsRead), listing: Listing, model_path: bool, steps: &mut u64) -> Option<usize> {
    match (kind, read.element.as_str()) {
        // A shape written from its rows lists them in its geometry when it can; one whose rows leave a gap in their numbers keeps the elements.
        (Kind::Custom, _) if listing.from_rows => (!rows_are_own(&n.shape.sheet, None)).then_some(4),
        (Kind::Custom, _) => listing.held_first,
        (Kind::Plain, "rect" | "ellipse" | "circle" | "polygon" | "polyline" | "path" | "frame") => Some(4),
        (Kind::Picture, "frame") => picture_glue::of(n, model_path).is_none().then_some(4),
        (Kind::Line, "line") => LineGlue::of(n, kind, steps).is_none_or(|glue| !glue.is_own()).then_some(4),
        _ => None,
    }
}

/// Whether the shape has the four side middles of its frame while a reader puts its standard points on the box its outline takes up on the page, `now`: a polygon, a polyline or a path that stands turned
/// or flipped. The file it was read from held such rows in DiaCraft's data, from the save that turned it.
fn is_off_its_frame(sheet: &diacraft_doc::Sheet, now: &GlueFrame) -> bool {
    let upright = GlueFrame { place: Place { angle: 0.0, flip: (false, false), boxed: now.place.boxed }, size: now.size };
    matches!(now.place.boxed, Boxed::Outline(_)) && now.posed_since(&upright) && rebuilt_connection(sheet, true)
}

/// The element the shape was read from: its local name, and its `draw:kind`.
fn element_of(read: &AsRead) -> (&str, Option<&str>) {
    (&read.element, read.outline.iter().find(|(name, _)| local_of(name) == "kind").map(|(_, value)| value.as_str()))
}

/// The frame the shape had on the page when its file was read, in the box its element's points were measured in, from the outline it has now: `mirrors` are those its element had, a custom
/// shape's of its geometry and a picture's of its style, and `size` the one it has now, for a shape whose element held none.
pub(super) fn as_it_stood(
    sheet: &diacraft_doc::Sheet,
    (read, kind): (&AsRead, Kind),
    mirrors: (bool, bool),
    size: (f64, f64),
    steps: &mut u64,
) -> GlueFrame {
    let (angle, flip) = if kind == Kind::Picture {
        // The turn of a picture's frame is the model's own, whatever mirrors its style says.
        let (angle, (_, flipped)) = place_as_read(read, (false, false));
        (angle, (mirrors.0, mirrors.1 != flipped))
    } else {
        place_as_read(read, mirrors)
    };
    let sign = |on: bool| if on { -1.0 } else { 1.0 };
    let turn = PageTurn { angle, flips: (sign(flip.0), sign(flip.1)) };
    GlueFrame::standing(sheet, (turn, size_as_read(read).unwrap_or(size)), element_of(read), steps)
}
