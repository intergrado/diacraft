//! The glue points of a shape of the file, written when the model changed its connection points.
//!
//! A new shape writes each connection point as its own glue point ([`super::super::super::elements::geometry::glue_points_text`]). A shape of the
//! file keeps its element, and an edit of its rows is written as the file says a glue point ([`Editor::glue_edit`]): a shape whose style says
//! `diacraft:glue="own"` lists every row, and any other keeps LibreOffice's four standard points and its geometry's own, with a `draw:glue-point`
//! child for each row past those. A turned or flipped shape has its elements in the page's axes
//! ([`super::super::super::elements::geometry::GlueFrame`]); the model writer writes the same elements ([`ModelPoints`]). A section the elements
//! cannot say (a standard or a listed row that is missing, a place that is no number, more rows than
//! [`super::super::super::elements::geometry::MOST_GLUE_POINTS`]) rides in DiaCraft's data alone.

pub(crate) mod again;
mod frames;
mod said;

use std::collections::{HashMap, HashSet};

use super::super::super::WriteError;
use super::super::super::changes::compare::PointsEdit;
use super::super::super::elements::frame::Editor;
use super::super::super::elements::geometry::{
    GlueFrame, GluePoint, GlueRow, begins_with, glue_point_attributes, glue_points_listed, glue_points_of, in_a_list, point_of,
};
use super::super::super::markup::scan::{ChildKind, Kid, Kind, ScanPage, ScanShape};
use super::super::attrs::TagEdit;
use super::flip::is_empty_element;
use crate::read::values::names::Ns;
use crate::read::values::units::length;
use crate::read::{Boxed, Kindof, glue_box};
use crate::write::markup;
use diacraft_doc::{Held, RawElement, Row, Sheet};
pub(crate) use frames::Frames;
pub(crate) use said::Said;

/// A `draw:glue-point` element the shape has: where it is in the part, its start tag, the id it names, and what it says of its point when the shape moved under it.
struct Placed {
    lead: usize,
    end: usize,
    open: (usize, usize),
    scope: u32,
    id: Option<usize>,
    said: Option<Said>,
}

/// An element to write: its id, its point, and what the file's element of the same row says of it, when the row is as that element gave it.
#[derive(Clone, Copy)]
struct Wanted<'p> {
    id: usize,
    point: &'p GluePoint,
    said: Option<&'p Said>,
}

/// What a glue edit leaves for its caller.
#[derive(Default)]
pub(crate) struct GlueWrote {
    /// The attributes written on the geometry element, for the check of the bytes made.
    pub attributes: Vec<(Ns, &'static str)>,
    /// The `draw:glue-point` elements of a shape written empty, which has no place for one until it is opened.
    pub unplaced: String,
}

/// **What the model writer writes of the `draw:glue-point` elements of a shape the `.odg` reader made**: the shape is written again from the model, with the elements its file
/// had among the children it keeps, and the model's rows may differ from the file's. As the splice writes them ([`Editor::glue_elements`]): the elements of the rows from `first` on that are as
/// they were read stay, under the id of the number that the row has now, the others are taken out, and each row from `first` on that has none gets one, in LibreOffice's own form. An element whose id is
/// below `first` (a point the geometry lists), or that has no usable id, makes no row and stays as the file had it.
pub(crate) struct ModelPoints {
    first: usize,
    /// The elements that stay, by the ids the file gave them, each with the number of its row.
    keep: HashMap<usize, usize>,
    /// The elements made for the rows that have none of the file's, in row order, as text.
    pub made: String,
}

impl ModelPoints {
    /// The elements of a shape whose `Connection` rows are `sheet`'s, the places `rows` in the box of its element, for the rows from `first` on: `None` when the rows are not ones the elements can say (one below `first` is missing, a
    /// place that is no number, past [`super::super::super::elements::geometry::MOST_GLUE_POINTS`]) or a place is out of range, and then the shape's elements are written as the file had them,
    /// its rows riding in DiaCraft's data as before.
    ///
    /// **`moved` is whether the box the elements are measured in is another than when the file was read** ([`GlueFrame::moved_since`]): an element of the file is in the page's axes, so it is the
    /// row it made only in the box it was read in, and a turn or a flip made in the session leaves it where it was, to be read back as another place than the row's. Then no element is kept,
    /// and every row from `first` on is written its own, for the frame the shape has now.
    pub(crate) fn of(
        (sheet, rows): (&Sheet, &[GlueRow]),
        first: usize,
        frames: &Frames<'_>,
        moved: bool,
        pfx: &markup::emit::Pfx,
    ) -> Option<ModelPoints> {
        if !begins_with(rows, first) {
            return None;
        }
        let section = sheet.sections.iter().find(|s| s.name.as_str() == "Connection")?;
        let mut keep = HashMap::new();
        let mut made = String::new();
        let mut held = section.rows.iter();
        for GlueRow { row, point } in rows.iter().filter(|r| r.row >= first) {
            // The rows of the section are in the order of `rows`, with the deleted ones between them.
            let as_read = held.find(|r| !r.del && r.ix.and_then(|ix| usize::try_from(ix).ok()) == Some(*row)).and_then(|r| as_an_element_gave_it(r));
            let id = as_read.and_then(|h| element_id(&h.attrs)).filter(|id| *id >= first && !moved);
            if id.is_some_and(|id| keep.insert(id, *row).is_none()) {
                continue;
            }
            let said = as_read.map(|h| said_by(&h.attrs));
            made.push_str(&wanted_text(pfx, false, Wanted { id: *row, point, said: said.as_ref() }, frames)?);
        }
        Some(ModelPoints { first, keep, made })
    }

    /// Whether the shape's kept `draw:glue-point` element, whose attributes are `attrs`, is written: not an element that stands for a row that was taken away or edited.
    pub(crate) fn keeps(&self, attrs: &diacraft_doc::RawAttrs) -> bool {
        match element_id(attrs) {
            Some(id) if id >= self.first && id < diacraft_doc::MAX_ROWS_PER_SECTION => self.keep.contains_key(&id),
            _ => true,
        }
    }

    /// The kept `draw:glue-point` element `el` under the id of the number that its row has now: `None` for one that is written as it is, or not at all.
    pub(crate) fn renumbered(&self, el: &RawElement) -> Option<RawElement> {
        let id = element_id(&el.attrs)?;
        let number = self.keep.get(&id).filter(|number| **number != id)?.to_string();
        let mut is_first = true;
        let attrs = el.attrs.iter().map(|(name, value)| {
            let is_the_id = names_the_id(name) && std::mem::take(&mut is_first);
            (name.to_owned(), if is_the_id { number.clone() } else { value.to_owned() })
        });
        Some(RawElement { name: el.name.clone(), attrs: diacraft_doc::RawAttrs::from_pairs(attrs), children: el.children.clone() })
    }
}

impl Editor<'_, '_> {
    /// Writes the glue points of the shape of the file whose element is `shape` (ordinal `ord`) for the edit `edit` of its connection rows. Gives the
    /// attributes written on the shape's geometry element, for the check of the bytes made; none when nothing was written there.
    ///
    /// A custom shape whose style says its rows are its own (`diacraft:glue="own"`: a shape DiaCraft wrote with points beyond the four standard ones)
    /// lists every row in the `draw:glue-points` of its geometry, from row 0, with `draw:glue-point-leaving-directions` when every row has a way out;
    /// glue id *r* + 4 is row *r*, and a `draw:glue-point` element the shape has is taken out (the reader would make a row of it). A line, the outline of a line or a picture whose
    /// style says so (one DiaCraft wrote) has one `draw:glue-point` child for each row, with the id *r* + 4 for row *r*. Any other shape of a kind whose glue points
    /// LibreOffice measures on a box of the page (a custom shape, a rectangle, an ellipse, a circle, a frame, a polygon, a polyline, a path), and a line of another program, has the
    /// four standard points, the points its geometry lists (rows 4 on) and, for each row past those, a `draw:glue-point` child with the row's number
    /// as its id, in centimetres from the box's centre in LibreOffice's form, with an escape direction. The elements the file has are kept
    /// while their row is as it was, the others are taken out, and a row the file has no element for gets one; a shape turned or flipped in the model
    /// has its elements where the reader's own mapping takes them back to the row ([`crate::read::Place::page_share`]).
    pub(crate) fn glue_edit(&mut self, scan: &ScanPage, shape: &ScanShape, ord: u32, edit: &PointsEdit) -> Result<GlueWrote, WriteError> {
        let own = self.file_glue_own(scan, ord)?;
        if !own && !measured_on_a_box(shape.kind) && shape.kind != Kind::Line {
            return Ok(GlueWrote::default());
        }
        self.work.charge_steps(edit.now.len().saturating_add(edit.was.len()))?;
        let kids: Vec<Kid> = self.kids.get(shape.kids.0 as usize..shape.kids.1 as usize).unwrap_or_default().to_vec();
        let geometry = kids.iter().find_map(|k| if let Kid::Geometry { open, scope, .. } = k { Some((*open, *scope)) } else { None });
        let placed = self.placed_points(&kids, edit.moved)?;
        if own && shape.kind == Kind::Custom {
            return Ok(GlueWrote { attributes: self.glue_listed(geometry, &placed, edit)?, unplaced: String::new() });
        }
        // Where LibreOffice measures the points of this kind of shape (a whole ellipse's own extent, a frame's box, an arc's own frame), at the shape's turn and mirrors in the model.
        let Some(frame) = self.glue_frame(shape, edit)? else { return Ok(GlueWrote::default()) };
        // The points the geometry lists are rows 4 on: only a custom shape lists any.
        let listed = match (shape.kind, geometry) {
            (Kind::Custom, Some(geometry)) => match self.listed_points(geometry)? {
                Some(pairs) => pairs,
                None => return unwritten(edit).map(|()| GlueWrote::default()),
            },
            _ => 0,
        };
        // The first row that is an element, and what its id is over its row's number: a line whose rows are its own has the element r + 4 for row r, and any other shape's rows past the
        // standard and the listed points have the elements of their own numbers.
        let (first, offset) = if own { (0, 4) } else { (listed.saturating_add(4), 0) };
        let unplaced = self.glue_elements(shape, &kids, placed, (first, offset), edit, &frame)?;
        Ok(GlueWrote { attributes: Vec::new(), unplaced })
    }

    /// The `draw:glue-point` elements among the children `kids`, with what each says of its point when `read`.
    fn placed_points(&mut self, kids: &[Kid], read: bool) -> Result<Vec<Placed>, WriteError> {
        let mut placed: Vec<Placed> = Vec::new();
        for kid in kids {
            if let Kid::Glue { open, lead, end, scope } = kid {
                let tag = TagEdit::untracked(self.bytes, *open, *scope, self.work)?;
                let mut get = |ns: Ns, local: &str| tag.find(&mut self.scopes, ns, local, self.work).map(|at| tag.text(at));
                let id = get(Ns::Draw, "id").and_then(|text| text.trim().parse::<usize>().ok());
                let said = read.then(|| Said {
                    x: get(Ns::Svg, "x").unwrap_or_default(),
                    y: get(Ns::Svg, "y").unwrap_or_default(),
                    align: get(Ns::Draw, "align"),
                    way: get(Ns::Draw, "escape-direction"),
                });
                placed.push(Placed { lead: *lead, end: *end, open: *open, scope: *scope, id, said });
            }
        }
        Ok(placed)
    }

    /// The frame the glue points of the shape of the file are written in: the edit's size, turn and mirrors, with the box LibreOffice measures this kind of shape's points in
    /// ([`glue_box`]; a whole ellipse's is its own extent, which the shape's `draw:kind` says: an arc, a cut or a section is measured in its own frame). The box of a polygon, a polyline or a
    /// path is the edit's, which the comparison worked out from the outline. `None` for a shape with no size.
    fn glue_frame(&mut self, shape: &ScanShape, edit: &PointsEdit) -> Result<Option<GlueFrame>, WriteError> {
        let Some(mut frame) = edit.frame else { return Ok(None) };
        let (kind, ellipse) = match shape.kind {
            Kind::Custom => (Kindof::Custom, false),
            Kind::Line => (Kindof::Line, false),
            Kind::Rect => (Kindof::Rect, false),
            Kind::Frame => (Kindof::Frame, false),
            Kind::Ellipse => (Kindof::Ellipse, true),
            Kind::Polygon | Kind::Polyline | Kind::Path => return Ok(Some(frame)),
            _ => (Kindof::Circle, true),
        };
        let draw_kind = if ellipse {
            let tag = TagEdit::untracked(self.bytes, shape.open, shape.scope, self.work)?;
            tag.find(&mut self.scopes, Ns::Draw, "kind", self.work).map(|at| tag.text(at))
        } else {
            None
        };
        frame.place.boxed = glue_box(kind, draw_kind.as_deref());
        Ok(Some(frame))
    }

    /// How many glue points the shape's geometry element lists that the reader makes rows of: `None` for a geometry the reader stops at before them (a fontwork, a view box with
    /// no width or height), whose rows the writer cannot place.
    fn listed_points(&mut self, (open, scope): ((usize, usize), u32)) -> Result<Option<usize>, WriteError> {
        let tag = TagEdit::untracked(self.bytes, open, scope, self.work)?;
        let mut get = |ns: Ns, local: &str| tag.find(&mut self.scopes, ns, local, self.work).map(|at| tag.text(at));
        let (text_path, view_box, ty) = (get(Ns::Draw, "text-path"), get(Ns::Svg, "viewBox"), get(Ns::Draw, "type"));
        if crate::read::reads_no_glue_points(text_path.as_deref(), view_box.as_deref(), ty.as_deref()) {
            return Ok(None);
        }
        Ok(Some(get(Ns::Draw, "glue-points").map_or(0, |value| value.split_ascii_whitespace().count() / 2)))
    }

    /// A custom shape whose rows are its own glue points: every row is listed in its geometry again, and the `draw:glue-point` elements it has are taken out.
    fn glue_listed(
        &mut self,
        geometry: Option<((usize, usize), u32)>,
        placed: &[Placed],
        edit: &PointsEdit,
    ) -> Result<Vec<(Ns, &'static str)>, WriteError> {
        let Some((open, scope)) = geometry else { return Ok(Vec::new()) };
        if self.listed_points((open, scope))?.is_none() {
            return Ok(Vec::new());
        }
        let Some((points, ways)) = in_a_list(&edit.now).and_then(|points| glue_points_listed(&points)) else { return Ok(Vec::new()) };
        let mut tag = TagEdit::untracked(self.bytes, open, scope, self.work)?;
        let mut wrote: Vec<(Ns, &'static str)> = Vec::new();
        self.write(&mut tag, Ns::Draw, "glue-points", &points)?;
        wrote.push((Ns::Draw, "glue-points"));
        match ways {
            Some(ways) => {
                self.write(&mut tag, Ns::Draw, "glue-point-leaving-directions", &ways)?;
                wrote.push((Ns::Draw, "glue-point-leaving-directions"));
            }
            // A way out some row lacks is no list of directions: the attribute goes, or the file would say the wrong way out for the rows after it.
            None => {
                if let Some(at) = tag.find(&mut self.scopes, Ns::Draw, "glue-point-leaving-directions", self.work) {
                    self.work.charge_attribute(self.limits)?;
                    tag.remove(&mut self.splicer, at)?;
                }
            }
        }
        for element in placed {
            self.splicer.remove(element.lead, element.end);
        }
        Ok(wrote)
    }

    /// The `draw:glue-point` elements of a shape whose rows 0 to `first` - 1 are no elements (the four standard points and the geometry's own; see the module documentation), the element of
    /// row r having the id r + `offset`: the ones the file has whose row is as it was stay, under the id of the number that the row has now, the others go, and each row from `first` on that has none gets
    /// one. A shape written empty has no place for them: their text is given back, for the caller to open the element with.
    fn glue_elements(
        &mut self,
        shape: &ScanShape,
        kids: &[Kid],
        placed: Vec<Placed>,
        (first, offset): (usize, usize),
        edit: &PointsEdit,
        frame: &GlueFrame,
    ) -> Result<String, WriteError> {
        if !begins_with(&edit.now, first) {
            return unwritten(edit).map(|()| String::new());
        }
        // The elements of a shape whose box is not measured are read in its own frame, which turns with it.
        let moved = edit.moved && frame.place.boxed != Boxed::Own;
        let mut steps = 0;
        let renumbered_rows = edit.renumbered(first, &mut steps);
        self.work.charge_steps(steps)?;
        // The number that the row of an element has now, where that row is as the element gave it.
        let row_now = |element: &Placed| {
            let row = element.id?.checked_sub(offset).filter(|row| *row >= first)?;
            if edit.stays(row) { Some(row) } else { renumbered_rows.get(&row).copied() }
        };
        let mut kept: HashSet<usize> = HashSet::new();
        let (mut keep_end, mut taken): (Option<usize>, Vec<&Placed>) = (None, Vec::new());
        let mut renumbered: Vec<(&Placed, usize)> = Vec::new();
        for element in &placed {
            match row_now(element).filter(|_| !moved) {
                Some(row) if kept.insert(row) => {
                    keep_end = Some(element.end);
                    renumbered.extend(row.checked_add(offset).filter(|id| element.id != Some(*id)).map(|id| (element, id)));
                }
                _ => taken.push(element),
            }
        }
        let said: HashMap<usize, &Said> = taken.iter().rev().filter_map(|element| Some((row_now(element)?, element.said.as_ref()?))).collect();
        let frames = Frames { now: frame, was: edit.was_frame.as_ref() };
        let pfx = super::super::super::markup::emit::Pfx::of(&mut self.scopes, shape.scope, self.work);
        let mut made = String::new();
        for GlueRow { row, point } in edit.now.iter().filter(|r| r.row >= first && !kept.contains(&r.row)) {
            let wanted = Wanted { id: row.saturating_add(offset), point, said: said.get(row).copied() };
            let Some(element) = wanted_text(&pfx, true, wanted, &frames) else {
                return unwritten(edit).map(|()| String::new());
            };
            self.work.charge_attribute(self.limits)?;
            made.push_str(&element);
        }
        self.work.charge_copy(made.len(), self.limits)?;
        self.renumber(&renumbered)?;
        if made.is_empty() {
            for element in taken {
                self.splicer.remove(element.lead, element.end);
            }
            return Ok(String::new());
        }
        if is_empty_element(shape) {
            return Ok(made);
        }
        self.put_elements(shape, kids, (keep_end, taken), made);
        Ok(String::new())
    }

    /// Writes the id that each of these elements has now. The rest of the element is as the file has it: the side its point is placed from, and what no field reads.
    fn renumber(&mut self, elements: &[(&Placed, usize)]) -> Result<(), WriteError> {
        for (element, id) in elements {
            self.work.charge_attribute(self.limits)?;
            let tag = TagEdit::untracked(self.bytes, element.open, element.scope, self.work)?;
            if let Some(at) = tag.find(&mut self.scopes, Ns::Draw, "id", self.work) {
                tag.set(&mut self.splicer, at, &id.to_string())?;
            }
        }
        Ok(())
    }

    /// Puts the elements `made` where the schema has them, after the title and the description and the elements already there and before the text, and takes the `taken` ones out. `keep_end` is
    /// the end of the last element that stays.
    fn put_elements(&mut self, shape: &ScanShape, kids: &[Kid], (keep_end, taken): (Option<usize>, Vec<&Placed>), made: String) {
        // A frame puts them after its picture and before its title: LibreOffice reads none that stands before the picture.
        let frame_end = (shape.kind == Kind::Frame).then(|| {
            let alt = kids.iter().filter_map(|k| if let Kid::Alt { lead, .. } = k { Some(*lead) } else { None }).min();
            alt.unwrap_or(shape.close_start)
        });
        // (One the file has before the content is taken out there, and the new ones do not stand in its place.)
        let content_end = frame_end.map_or(0, |_| {
            let shown = |k: &Kid| if let Kid::Child { what, end, .. } = k { shows(*what).then_some(*end) } else { None };
            kids.iter().filter_map(shown).max().unwrap_or(0)
        });
        let after_alt = kids.iter().filter_map(|k| if let Kid::Alt { end, .. } = k { Some(*end) } else { None }).max();
        let stands = taken.iter().position(|element| element.lead >= content_end).filter(|_| keep_end.is_none());
        if let Some(end) = keep_end {
            self.splicer.insert(end, made);
        } else if let Some(element) = stands.and_then(|at| taken.get(at)) {
            // The first element taken out is where the new ones stand: one edit of that range, so that no insertion meets a removal.
            self.splicer.replace(element.lead, element.end, made);
        } else if let Some(at) = frame_end {
            self.splicer.insert(at, made);
        } else if let Some(end) = after_alt {
            self.splicer.insert(end, made);
        } else {
            self.splicer.insert_first(shape.open.1, made);
        }
        for (_, element) in taken.iter().enumerate().filter(|(at, _)| Some(*at) != stands) {
            self.splicer.remove(element.lead, element.end);
        }
    }
}

impl PointsEdit {
    /// Whether the row `row` of the file is the same point under the same number.
    fn stays(&self, row: usize) -> bool {
        matches!((point_of(&self.now, row), point_of(&self.was, row)), (Some(now), Some(was)) if same_point(now, was))
    }

    /// The rows of the file, from `first` on, that are the same points under other numbers, each with the number that it has in the model: a row that was taken out moves those after it up, and they keep
    /// their order. Each comparison of two points is a step.
    fn renumbered(&self, first: usize, steps: &mut usize) -> HashMap<usize, usize> {
        let others = |rows: &[GlueRow]| -> Vec<GlueRow> { rows.iter().filter(|r| r.row >= first && !self.stays(r.row)).copied().collect() };
        let (was, now) = (others(&self.was), others(&self.now));
        let mut left = now.as_slice();
        let mut found = HashMap::new();
        for old in was {
            let at = left.iter().position(|new| same_point(&new.point, &old.point));
            *steps = steps.saturating_add(at.unwrap_or(left.len()).saturating_add(1));
            if let Some((new, rest)) = at.and_then(|at| left.get(at..)?.split_first()) {
                found.insert(old.row, new.row);
                left = rest;
            }
        }
        found
    }
}

/// The kinds of element whose style may say that their rows are their own glue points (`diacraft:glue="own"`): a custom shape, whose geometry lists them, and a line, a polyline, a path
/// and a frame, whose `draw:glue-point` elements they are.
pub(crate) fn may_list_its_own(kind: Kind) -> bool {
    matches!(kind, Kind::Custom | Kind::Line | Kind::Polyline | Kind::Path | Kind::Frame)
}

/// The kinds of element whose glue points LibreOffice measures on a box the shape takes up on the page, so that a turn of the shape moves them.
pub(crate) fn measured_on_a_box(kind: Kind) -> bool {
    matches!(kind, Kind::Custom | Kind::Rect | Kind::Ellipse | Kind::Circle | Kind::Frame | Kind::Polygon | Kind::Polyline | Kind::Path)
}

/// Whether a child of a frame is its content: what LibreOffice reads the frame's glue points after.
fn shows(what: ChildKind) -> bool {
    matches!(what, ChildKind::TextBox | ChildKind::Image | ChildKind::Object)
}

/// Whether two glue points are the same place and way out: places within a thousand-millionth of the frame.
pub(crate) fn same_point(a: &GluePoint, b: &GluePoint) -> bool {
    let near = |p: f64, q: f64| (p - q).abs() <= 1e-9;
    near(a.x, b.x)
        && near(a.y, b.y)
        && match (a.way, b.way) {
            (None, None) => true,
            (Some(p), Some(q)) => near(p.0, q.0) && near(p.1, q.1),
            _ => false,
        }
}

/// What an edit of the points that cannot be written does: nothing, as before, **but for a turn the elements were to be written again for**: the shape's plan has gone on as if they would be
/// (it does not refuse the turn), so the save is refused in words.
fn unwritten(edit: &PointsEdit) -> Result<(), WriteError> {
    if edit.moved { Err(WriteError::Unsupported(super::super::super::changes::compare::WORDS_TURNED_GLUE)) } else { Ok(()) }
}

/// The text of a `draw:glue-point` element with the id `id` for a point of a shape in `frame`, under the prefixes `pfx` ([`glue_point_attributes`]): the declarations the prefixes need go on it when
/// `declare` (an element put where the shape's own tag does not carry them). `None` when the place is out of range.
pub(crate) fn element_text(pfx: &markup::emit::Pfx, declare: bool, id: usize, point: &GluePoint, frame: &GlueFrame) -> Option<String> {
    wanted_text(pfx, declare, Wanted { id, point, said: None }, &Frames { now: frame, was: None })
}

/// [`element_text`] for the point `wanted` of a shape in `frames`: the element has the form the file gave the point where that still says it ([`Said::turned`]), and LibreOffice's own otherwise.
fn wanted_text(pfx: &markup::emit::Pfx, declare: bool, wanted: Wanted<'_>, frames: &Frames<'_>) -> Option<String> {
    let mut attrs: Vec<(&'static str, String)> = Vec::from(glue_point_attributes(wanted.id, wanted.point, frames.now)?);
    let turned = wanted.said.and_then(|said| said.turned(wanted.point, frames));
    let align = turned.as_ref().and_then(|position| position.align);
    // The way out of a point on a line's box is written only where it is along an axis of the page.
    let turns = frames.now.place.boxed != Boxed::Line && (frames.now.turned() || wanted.said.is_some());
    for (local, value) in &mut attrs {
        match (*local, &turned) {
            ("x", Some(position)) => value.clone_from(&position.x),
            ("y", Some(position)) => value.clone_from(&position.y),
            // A way out along no axis of the page: the nearest side's.
            ("escape-direction", _) if turns => *value = said::way_out(wanted.point, wanted.said, frames).to_owned(),
            _ => {}
        }
    }
    if let Some(word) = align {
        attrs.push(("align", word.to_owned()));
    }
    let mut text = format!("<{}:glue-point{}", pfx.draw, if declare { pfx.declare.as_str() } else { "" });
    for (local, value) in &attrs {
        let ns = if matches!(*local, "x" | "y") { Ns::Svg } else { Ns::Draw };
        text.push_str(&pfx.attr(ns, local, value));
    }
    text.push_str("/>");
    Some(text)
}

/// What a kept element's attributes say of its point, whatever prefixes the file binds.
fn said_by(attrs: &diacraft_doc::RawAttrs) -> Said {
    let get =
        |local: &str| attrs.iter().find(|(name, _)| name.rsplit_once(':').map_or(*name, |(_, l)| l) == local).map(|(_, value)| value.to_owned());
    Said { x: get("x").unwrap_or_default(), y: get("y").unwrap_or_default(), align: get("align"), way: get("escape-direction") }
}

/// The id a `draw:glue-point` element's attributes name (`draw:id`, whatever prefix the file binds to ODF's drawing namespace): `None` when it names none, or a number that is none.
fn element_id(attrs: &diacraft_doc::RawAttrs) -> Option<usize> {
    attrs.iter().find(|(name, _)| names_the_id(name)).and_then(|(_, value)| value.trim().parse().ok())
}

/// Whether an attribute of the name `name` is the id of a `draw:glue-point` element, whatever prefix the file binds.
fn names_the_id(name: &str) -> bool {
    name != "xml:id" && name.rsplit_once(':').map_or(name, |(_, local)| local) == "id"
}

/// Whether the row `ix` of a shape is **as the file's `draw:glue-point` element gave it**: the element is held beside the row, with the row's own id, and the stamp of the row's cells is the
/// one the reader set it with ([`diacraft_doc::stamp_row`]).
fn row_as_read(row: &Row, ix: usize) -> bool {
    as_an_element_gave_it(row).is_some_and(|h| element_id(&h.attrs) == Some(ix))
}

/// The `draw:glue-point` element of the file that gave `row` as it is, whatever number the row has now: `None` for a row that is another since, and for one that no element gave.
fn as_an_element_gave_it(row: &Row) -> Option<&Held> {
    let held = row.ext.get()?.odf.held.as_ref()?;
    (held.group == diacraft_doc::HeldGroup::Glue && held.stamp == Some(diacraft_doc::stamp_row(row))).then_some(held)
}

/// The way out of a point, as a direction of the page, that the file's element of the id `id` beside `row` names: `None` for a row that is not as the element gave it, and for a word that names no side.
pub(crate) fn way_as_said(row: &Row, id: usize) -> Option<(f64, f64)> {
    let held = row.ext.get()?.odf.held.as_ref().filter(|_| row_as_read(row, id))?;
    said::word_direction(said_by(&held.attrs).way.as_deref()?)
}

/// The rows of `shape` whose `draw:glue-point` element in the file says a way out **through the shape**: back over the middle of the box its own place is measured from, by lengths. The cells of such a row
/// are the same as those of the way out on the point's own side, so only the element tells the two apart, however the shape was turned since. A row that is
/// not as the element gave it is none.
pub fn rows_left_through(shape: &diacraft_doc::Shape) -> HashSet<u32> {
    let rows = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Connection").flat_map(|section| section.rows.iter());
    rows.filter(|row| !row.del && is_left_through(row)).filter_map(|row| row.ix).collect()
}

/// Whether the element that made `row` says a way out through the shape ([`rows_left_through`]).
fn is_left_through(row: &Row) -> bool {
    let held = row.ext.get().and_then(|ext| ext.odf.held.as_ref()).filter(|held| held.group == diacraft_doc::HeldGroup::Glue);
    let Some(held) = held else { return false };
    let said = said_by(&held.attrs);
    let (Some(way), Some(right), Some(down)) = (said.way.as_deref().and_then(said::word_direction), length(&said.x), length(&said.y)) else {
        return false;
    };
    // The lengths run right and down the page.
    let is_back = said.align.is_none() && way.0 * right.inches - way.1 * down.inches < 0.0;
    is_back && held.stamp == Some(diacraft_doc::stamp_row(row))
}

/// The numbers of an attribute that lists them (`draw:glue-points`, `draw:glue-point-leaving-directions`): `None` when any is no finite number.
fn numbers_of(text: &str) -> Option<Vec<f64>> {
    text.split(|c: char| c.is_ascii_whitespace() || c == ',' || c == ';')
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<f64>().ok().filter(|n| n.is_finite()))
        .collect()
}

/// Whether two lists of numbers are the same within a millionth.
fn same_numbers(a: &str, b: &str) -> bool {
    match (numbers_of(a), numbers_of(b)) {
        (Some(p), Some(q)) => p.len() == q.len() && p.iter().zip(&q).all(|(x, y)| (x - y).abs() <= 1e-6),
        _ => false,
    }
}

/// **The geometry a shape whose rows are its own glue points writes**: the held `draw:enhanced-geometry` `el` with its `draw:glue-points` and
/// `draw:glue-point-leaving-directions` made again from `sheet`'s rows, every row listed from row 0 as a new shape lists them ([`glue_points_listed`]), and how many it lists. `None` when the
/// element already lists the rows (within a millionth: the element is written as it was held), or the rows are not a list a geometry can say.
pub(crate) fn relisted(el: &diacraft_doc::RawElement, sheet: &Sheet) -> Option<(diacraft_doc::RawElement, usize)> {
    let points = glue_points_of(sheet)?;
    let (text, ways) = glue_points_listed(&points)?;
    let local = |name: &str| name.rsplit_once(':').map_or(name.to_owned(), |(_, l)| l.to_owned());
    let named = |wanted: &str| el.attrs.iter().find(|(name, _)| local(name) == wanted).map(|(_, value)| value.to_owned());
    let (listed, directions) = (named("glue-points"), named("glue-point-leaving-directions"));
    let same_points = listed.as_deref().is_some_and(|value| same_numbers(value, &text));
    let same_ways = match (&directions, &ways) {
        (None, None) => true,
        (Some(value), Some(ways)) => same_numbers(value, ways),
        _ => false,
    };
    if same_points && same_ways {
        return None;
    }
    let prefix = el.name.split_once(':').map(|(p, _)| format!("{p}:")).unwrap_or_default();
    let mut pairs: Vec<(String, String)> = Vec::new();
    let (mut wrote_points, mut wrote_ways) = (false, false);
    for (name, value) in el.attrs.iter() {
        match local(name).as_str() {
            "glue-points" => {
                pairs.push((name.to_owned(), text.clone()));
                wrote_points = true;
            }
            "glue-point-leaving-directions" => {
                if let Some(ways) = &ways {
                    pairs.push((name.to_owned(), ways.clone()));
                }
                wrote_ways = true;
            }
            _ => pairs.push((name.to_owned(), value.to_owned())),
        }
    }
    if !wrote_points {
        pairs.push((format!("{prefix}glue-points"), text));
    }
    if let (false, Some(ways)) = (wrote_ways, &ways) {
        pairs.push((format!("{prefix}glue-point-leaving-directions"), ways.clone()));
    }
    let attrs = diacraft_doc::RawAttrs::from_pairs(pairs);
    Some((diacraft_doc::RawElement { name: el.name.clone(), attrs, children: el.children.clone() }, points.len()))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/splice/shapes/glue/tests.rs"]
mod tests;
