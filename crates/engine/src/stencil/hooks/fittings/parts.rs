//! The drain parts of one page, read once for an edit: what each is, where its ends are, the sizes of those and what is joined to them.
//!
//! A part is told by its cells and never by its master. A file may hold any value in them: a number that is missing reads as 0 and a size as the nearest there is, a point that is
//! missing or holds no number is no end, and a part that names a holder that is not on the page is free. Only shapes at the top of the page are parts.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Lookup, Owner, RowKey, Shape, ShapeRef, SheetRef};

use super::Point;
use super::choose::{Drawn, Role, row_of, size_at};
use crate::draw::plumbing::{FITTING_PART, PIPE_PART};
use crate::draw::{Reader, own_way_out, page_index, sheet_refs};
use crate::schedule::parts::{prop, user};

/// The most shapes of a page looked at in one edit.
const MAX_LOOKED: usize = 20_000;

/// The most parts a chain of joins is followed through: a longer one counts as a loop.
pub(super) const MAX_CHAIN: usize = 256;

/// The most rows of connection points of a part that are read: it has at most four ends, and a person may add points.
pub(super) const MAX_POINTS: usize = 256;

/// The place of the largest size in the whole list.
const LARGEST: f64 = 6.0;

/// The longest text of a cell that is read, in bytes.
const MAX_TEXT: usize = 4_096;

/// The cells that a join writes as formulas.
pub(super) const HELD: [&str; 3] = ["Angle", "PinX", "PinY"];

/// An end of a part.
#[derive(Clone, Debug)]
pub(super) struct End {
    pub number: u32,
    /// The middle of its face, on the page.
    pub place: Point,
    /// The way a pipe leaves it, on the page and of length 1; `None` for an end that looks at the reader or away.
    pub direction: Option<Point>,
    /// The place of its size in the whole list.
    pub size: usize,
    /// Whether a part may join it.
    pub is_free: bool,
}

/// What the cells of a part say holds it: its own end, the shape its place is read from, and the end of that shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Hold {
    pub own: u32,
    pub by: u32,
    pub end: u32,
}

/// A part of the page.
#[derive(Clone, Debug)]
pub(super) struct Part {
    pub id: u32,
    pub at: ShapeRef,
    /// Its `User.Kind`: `wye`, `reducer`.
    pub kind: String,
    pub is_pipe: bool,
    pub ends: Vec<End>,
    pub drawn: Drawn,
    /// What holds it: a part of the page by an end that both have.
    pub holds_by: Option<Hold>,
}

/// The parts of a page and how they hang together.
#[derive(Default)]
pub(super) struct Parts {
    list: Vec<Part>,
    by_id: HashMap<u32, usize>,
    /// The end joined to each end that is joined to one: by the formulas of a part, or by the glue of a pipe.
    partners: HashMap<EndRef, EndRef>,
    /// The parts that each part carries: those that name it, and the pipes glued to it.
    hanging: HashMap<u32, Vec<u32>>,
}

/// One end of one part: the part's `ID` and the end's number, counted from 1.
pub(super) type EndRef = (u32, u32);

/// What the masters of a drawing say of their instances, by their `ID`s: a pipe, a fitting or no part.
pub(super) type Words = HashMap<u32, Option<bool>>;

impl Parts {
    /// The parts of the first 20,000 shapes of `page`, and the shapes `also` wherever they stand on it.
    pub(super) fn read(doc: &Document, page: u32, also: &[u32]) -> Parts {
        crate::tally::stencil::drain_parts_read();
        let mut parts = Parts::default();
        let Some(held) = doc.page(page) else { return parts };
        let reader = Reader::new(doc);
        let mut words = Words::new();
        for (index, shape) in held.shapes.iter().enumerate().take(MAX_LOOKED) {
            let Ok(index) = u32::try_from(index) else { break };
            parts.add(&reader, shape, ShapeRef::top(Owner::Page(page), index), &mut words);
        }
        for id in also {
            if !parts.by_id.contains_key(id)
                && let Some(at) = page_index::find_shape(doc, page, *id).filter(|at| at.path.len() == 1)
                && let Some(shape) = doc.shape(&at)
            {
                parts.add(&reader, shape, at.clone(), &mut words);
            }
        }
        parts.tie(doc, page);
        parts
    }

    fn add(&mut self, reader: &Reader<'_>, shape: &Shape, at: ShapeRef, words: &mut Words) {
        let Some(is_pipe) = is_pipe(reader.doc(), shape, words).filter(|_| !self.by_id.contains_key(&shape.id)) else { return };
        let sheet = SheetRef::Shape(at.clone());
        let kind = text(reader, &sheet, &user("Kind")).unwrap_or_default();
        let place = |row: &str| place_in_list(reader.addr_number(&sheet, &user(row)));
        let drawn = Drawn { run: place("N"), second: place("M") };
        let ends = ends(reader, &at, &kind, drawn);
        self.by_id.insert(shape.id, self.list.len());
        self.list.push(Part { id: shape.id, at, kind, is_pipe, ends, drawn, holds_by: named(shape) });
    }

    /// Finds what is joined to what, once every part is there, and which ends are free.
    fn tie(&mut self, doc: &Document, page: u32) {
        let mut taken: HashSet<EndRef> = HashSet::new();
        let holds: Vec<(u32, Option<Hold>)> = self.list.iter().map(|part| (part.id, part.holds_by)).collect();
        for (at, (id, hold)) in holds.into_iter().enumerate() {
            let there = hold.filter(|h| h.by != id && self.end((id, h.own)).is_some() && self.end((h.by, h.end)).is_some());
            if let Some(h) = there {
                taken.extend([(id, h.own), (h.by, h.end)]);
                self.pair((id, h.own), (h.by, h.end));
                self.hanging.entry(h.by).or_default().push(id);
            }
            if let Some(part) = self.list.get_mut(at) {
                part.holds_by = there;
            }
        }
        for row in doc.page(page).into_iter().flat_map(|held| held.connects.iter()) {
            let end = match row.from_cell.as_deref() {
                Some("BeginX") => 2,
                Some("EndX") => 1,
                _ => continue,
            };
            if self.get(row.from_sheet).is_none_or(|part| !part.is_pipe) {
                continue;
            }
            taken.insert((row.from_sheet, end));
            if self.get(row.to_sheet).is_none() {
                continue;
            }
            self.hanging.entry(row.to_sheet).or_default().push(row.from_sheet);
            // A connection point is the part 100 and its index, which counts from 0.
            if let Some(number) = row.to_part.and_then(|part| part.checked_sub(99)).filter(|number| self.end((row.to_sheet, *number)).is_some()) {
                taken.insert((row.to_sheet, number));
                self.pair((row.from_sheet, end), (row.to_sheet, number));
            }
        }
        for part in &mut self.list {
            for end in &mut part.ends {
                end.is_free = end.direction.is_some() && !taken.contains(&(part.id, end.number));
            }
        }
    }

    fn pair(&mut self, one: EndRef, other: EndRef) {
        self.partners.insert(one, other);
        self.partners.entry(other).or_insert(one);
    }

    pub(super) fn get(&self, id: u32) -> Option<&Part> {
        self.list.get(*self.by_id.get(&id)?)
    }

    pub(super) fn all(&self) -> &[Part] {
        &self.list
    }

    pub(super) fn end(&self, (id, number): EndRef) -> Option<&End> {
        self.get(id)?.ends.iter().find(|end| end.number == number)
    }

    /// The end joined to an end, by the formulas of a part or by the glue of a pipe.
    pub(super) fn partner(&self, end: EndRef) -> Option<EndRef> {
        self.partners.get(&end).copied()
    }

    /// What the end `number` of a part does: end 1 is the outlet. An end of a pipe whose other end is glued to a part does what that part's end does, so that a pipe
    /// carries an outlet on.
    pub(super) fn role(&self, (mut id, mut number): EndRef) -> Role {
        for _ in 0..MAX_CHAIN {
            let Some(part) = self.get(id).filter(|part| part.is_pipe) else { break };
            let Some(beyond) = self.partner((part.id, other_end(number))) else { break };
            (id, number) = beyond;
        }
        if number == 1 { Role::Outlet } else { Role::Inlet }
    }

    /// The parts that hang on the parts `ids`, directly or through others; `None` for more than `most`.
    pub(super) fn hanging_on(&self, ids: &[u32], most: usize) -> Option<HashSet<u32>> {
        let mut found: HashSet<u32> = HashSet::new();
        let mut next: Vec<u32> = ids.to_vec();
        // Each part is put on the list once, so the walk ends however the parts name each other.
        while let Some(one) = next.pop() {
            for id in self.hanging.get(&one).into_iter().flatten() {
                if !ids.contains(id) && found.insert(*id) {
                    if found.len() > most {
                        return None;
                    }
                    next.push(*id);
                }
            }
        }
        Some(found)
    }

    /// The free end nearest to `place`, at most `near` from it, on a part that is not among `but`, with how far it is.
    pub(super) fn nearest_free(&self, place: Point, near: f64, but: &HashSet<u32>) -> Option<(f64, EndRef)> {
        let mut best: Option<(f64, EndRef)> = None;
        for part in self.list.iter().filter(|part| !but.contains(&part.id)) {
            for end in part.ends.iter().filter(|end| end.is_free) {
                let far = (end.place.0 - place.0).hypot(end.place.1 - place.1);
                if far <= near && best.is_none_or(|(least, _)| far < least) {
                    best = Some((far, (part.id, end.number)));
                }
            }
        }
        best
    }

    /// Notes that `own` was joined to `to`, that `carried` hangs on the other part now, and the sizes the part of `own` has after it.
    pub(super) fn note_joined(&mut self, own: EndRef, to: EndRef, carried: u32, drawn: Drawn) {
        self.pair(own, to);
        let carrier = if carried == own.0 { to.0 } else { own.0 };
        self.hanging.entry(carrier).or_default().push(carried);
        for (id, number) in [own, to] {
            let Some(part) = self.by_id.get(&id).and_then(|at| self.list.get_mut(*at)) else { continue };
            if id == own.0 {
                part.drawn = drawn;
            }
            for end in &mut part.ends {
                end.is_free &= end.number != number;
                end.size = size_at(row_of(&part.kind, end.number), part.drawn);
            }
        }
    }
}

/// The other end of a pipe.
pub(super) fn other_end(number: u32) -> u32 {
    if number == 1 { 2 } else { 1 }
}

/// The text the cell at `addr` holds or inherits; `None` for one that holds none or a longer one than a part has.
pub(super) fn text(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<String> {
    let found = reader.resolver().resolve(sheet, addr)?;
    let value = found.value.cell?.value.as_ref()?.text();
    (value.len() <= MAX_TEXT).then(|| value.to_owned())
}

/// The place in the whole list that a number is read as: the nearest whole one there is.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "held to 0 to 6 just before")]
pub(super) fn place_in_list(number: f64) -> usize {
    if number.is_nan() { 0 } else { number.clamp(0.0, LARGEST).round() as usize }
}

/// Whether `shape` is a pipe or a fitting, by the word of its own `User.DiaCraftPart` or of its master's one shape; `None` for one that is no part. `words` keeps what a master of `doc`
/// says for the rest of its instances. No reader is made for it, since every edit asks it of what it wrote.
pub(super) fn is_pipe(doc: &Document, shape: &Shape, words: &mut Words) -> Option<bool> {
    let addr = user("DiaCraftPart");
    let read = |cell: &Cell| match cell.value.as_ref()?.text().trim() {
        PIPE_PART => Some(true),
        FITTING_PART => Some(false),
        _ => None,
    };
    let inherited = |id: u32| {
        let mut tops = doc.master(id)?.shapes.iter();
        let (Some(only), None) = (tops.next(), tops.next()) else { return None };
        if let Lookup::Found(cell) = only.sheet.lookup(&addr) { read(cell) } else { None }
    };
    match (shape.sheet.lookup(&addr), shape.master) {
        (Lookup::Found(cell), _) => read(cell),
        (Lookup::Missing, Some(master)) => *words.entry(master).or_insert_with(|| inherited(master)),
        (Lookup::Missing, None) | (Lookup::Deleted, _) => None,
    }
}

/// The ends of the part at `at`: its first connection points, as many as its kind has.
fn ends(reader: &Reader<'_>, at: &ShapeRef, kind: &str, drawn: Drawn) -> Vec<End> {
    let sheet = SheetRef::Shape(at.clone());
    // Only a tee, a wye and the combination have branches, and so a row for the size of them.
    let most = if reader.is_set(&sheet, &prop("Branch")) { 4 } else { 2 };
    let points = reader.connection_points_within(at, MAX_POINTS).unwrap_or_default();
    points
        .into_iter()
        .filter(|point| point.index < most && point.x.is_finite() && point.y.is_finite() && !is_broken(reader, &sheet, point.index))
        .map(|point| {
            let number = point.index + 1;
            let direction = own_way_out(reader, at, &point).filter(|way| way.0.hypot(way.1) > 1e-6).map(|way| {
                let length = way.0.hypot(way.1);
                (way.0 / length, way.1 / length)
            });
            End { number, place: (point.x, point.y), direction, size: size_at(row_of(kind, number), drawn), is_free: false }
        })
        .collect()
}

/// Whether the place of the connection point `index` did not work out.
fn is_broken(reader: &Reader<'_>, sheet: &SheetRef, index: u32) -> bool {
    ["X", "Y"].iter().any(|cell| {
        let found = reader.resolver().resolve(sheet, &CellAddr::in_row("Connection", None, RowKey::Ix(index), cell));
        found.and_then(|found| found.value.cell).is_some_and(|cell| cell.error.is_some())
    })
}

/// The number of the own end that a shape says holds it to another; `None` for 0 and for a number no end has.
pub(super) fn join_end(shape: &Shape) -> Option<u32> {
    let addr = user("JoinEnd");
    let Lookup::Found(cell) = shape.sheet.lookup(&addr) else { return None };
    let held = cell.value.as_ref()?.number()?;
    (1_u32..=4).find(|number| f64::from(*number) == held)
}

/// The formula of the shape's own cell `name`.
pub(super) fn formula<'a>(shape: &'a Shape, name: &str) -> Option<&'a str> {
    match &shape.sheet.cell(name)?.formula {
        FormulaSlot::Local(formula) => Some(&formula.source),
        _ => None,
    }
}

/// The shape that the place or the turn of `shape` is read from, by the first of the cells of a join that names one.
pub(super) fn names_one(shape: &Shape) -> Option<u32> {
    HELD.iter().filter_map(|name| formula(shape, name)).find_map(|source| sheet_refs(source).first().map(|(_, _, id)| *id))
}

/// What the cells of a shape say holds it, whole: its own end, and the shape that its place and its turn are all read from.
pub(super) fn named(shape: &Shape) -> Option<Hold> {
    let own = join_end(shape)?;
    let (by, end) = point_named(formula(shape, "PinX")?)?;
    let names = |cell: &str| formula(shape, cell).is_some_and(|source| sheet_refs(source).iter().any(|(_, _, id)| *id == by));
    (names("PinY") && names("Angle")).then_some(Hold { own, by, end })
}

/// The shape and the connection point, counted from 1, that a formula names first: `Sheet.4!Connections.X3` is the third of shape 4.
fn point_named(source: &str) -> Option<EndRef> {
    sheet_refs(source).into_iter().find_map(|(_, end, id)| {
        let rest = source.get(end..)?.strip_prefix('!')?.strip_prefix("Connections.X")?;
        let digits = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        Some((id, rest.get(..digits)?.parse().ok()?))
    })
}

/// The part `id` of `page` and its place, if it is one at the top of the page.
pub(super) fn find_part(doc: &Document, page: u32, id: u32) -> Option<(ShapeRef, Arc<Shape>)> {
    let at = page_index::find_shape(doc, page, id).filter(|at| at.path.len() == 1)?;
    let shape = Arc::clone(doc.shape(&at)?);
    is_pipe(doc, &shape, &mut Words::new()).map(|_| (at, shape))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/hooks/fittings/parts/tests.rs"]
mod tests;
