//! The drawing as a save is given it: each table's group as the object shape of its frame again.
//!
//! The writer of an `.odg` knows the object and not the group: the object's element keeps the table whole. A group whose members are no longer the ones its mark stamped has no object to go
//! back to, and is saved as the group of shapes it has become. What only the layout of a table's rows at opening changed is given as the file holds it, moved as far as it was moved since, so that opening
//! is no edit.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, HeldGroup, MAX_SHAPE_DEPTH, Page, Shape, ShapeList, ShapeType, TableMark, Value, looks_stamp};

use super::group::GROUP_CELLS;

/// What a table's group is when it is saved.
#[derive(Debug)]
enum Folded {
    /// The object shape again.
    Object(Arc<Shape>),
    /// A group of shapes with no table in it.
    Ordinary(Arc<Shape>),
}

/// The fold of one save: the drawing and what it was are given in turn, and what the two share stays shared, so that the writer finds no change where there is none.
#[derive(Debug)]
pub struct Fold<'a> {
    objects: &'a TableObjects,
    unlaid: Option<&'a Unlaid>,
    pages: HashMap<usize, Arc<Page>>,
    /// What a shape was folded to, by its address. The shape is kept beside it, so that no later shape can take the address.
    shapes: HashMap<usize, Kept>,
    /// What a moved shape was as read, by its address, kept in the same way: what two drawings share stays shared.
    moved: HashMap<usize, Kept>,
    ordinary: usize,
}

/// A shape and what was made of it.
type Kept = (Arc<Shape>, Arc<Shape>);

/// The object shapes of the tables of a drawing as read, by page and shape `ID`: what a fold starts from, so that a table nothing changed is the shape it was, its picture included.
pub type TableObjects = HashMap<(u32, u32), Arc<Shape>>;

/// The shapes that the layout of rows at opening changed, at any depth of groups, by page and shape `ID`: what each is as laid, and what it was as read.
pub type Unlaid = HashMap<(u32, u32), (Arc<Shape>, Arc<Shape>)>;

impl<'a> Fold<'a> {
    /// A fold that knows the tables of `objects`.
    pub fn new(objects: &'a TableObjects) -> Fold<'a> {
        Fold { objects, unlaid: None, pages: HashMap::new(), shapes: HashMap::new(), moved: HashMap::new(), ordinary: 0 }
    }

    /// The fold that gives a shape of `unlaid`, unchanged since opening laid it or only moved, as high as it was read.
    pub fn unlaid(mut self, unlaid: &'a Unlaid) -> Fold<'a> {
        self.unlaid = Some(unlaid);
        self
    }

    /// `doc` with each table's group as it is saved; `None` when it has none, and nothing was copied.
    pub fn document(&mut self, doc: &Document) -> Option<Document> {
        let mut folded: Option<Document> = None;
        for (at, page) in doc.pages.iter().enumerate() {
            if let Some(page) = self.page(page) {
                // The place is one of the list's own, so it is there to be set.
                let _ = folded.get_or_insert_with(|| doc.clone()).pages.set(at, page);
            }
        }
        folded
    }

    /// How many groups are saved as groups because their members are no longer their tables', counted once each.
    pub fn made_ordinary(&self) -> usize {
        self.ordinary
    }

    fn page(&mut self, page: &Arc<Page>) -> Option<Arc<Page>> {
        let key = Arc::as_ptr(page).addr();
        if let Some(done) = self.pages.get(&key) {
            return Some(Arc::clone(done));
        }
        let shapes = self.list(page.id, &page.shapes, 0)?;
        let folded = Arc::new(Page { shapes, ..Page::clone(page) });
        self.pages.insert(key, Arc::clone(&folded));
        Some(folded)
    }

    fn list(&mut self, page: u32, shapes: &ShapeList, depth: usize) -> Option<ShapeList> {
        let mut folded: Option<ShapeList> = None;
        for (at, shape) in shapes.iter().enumerate() {
            let read = self.as_read(page, shape, depth);
            if let Some(shape) = self.shape(page, read.as_ref().unwrap_or(shape), depth).or(read) {
                let _ = folded.get_or_insert_with(|| shapes.clone()).set(at, shape);
            }
        }
        folded
    }

    /// What the shape `shape` of `page` is saved from, when opening laid it and nothing has changed it since but its place. At the top level that is the shape as read. Inside a group it is a table
    /// alone, as high as read where it stands now: the group around it was fitted to the laid rows, so what was read is measured in another frame.
    fn as_read(&mut self, page: u32, shape: &Arc<Shape>, depth: usize) -> Option<Arc<Shape>> {
        let (laid, read) = self.unlaid?.get(&(page, shape.id))?;
        // A shape inside one that is given as read is as read already.
        if Arc::ptr_eq(shape, read) {
            return None;
        }
        if depth == 0 && (Arc::ptr_eq(shape, laid) || **shape == **laid) {
            return Some(Arc::clone(read));
        }
        if depth > 0 && !shape.ext.get().is_some_and(|data| TableMark::of(&data.odf).is_some()) {
            return None;
        }
        let key = Arc::as_ptr(shape).addr();
        if let Some((_, done)) = self.moved.get(&key) {
            return Some(Arc::clone(done));
        }
        if !moved_only(shape, laid)? {
            return None;
        }
        let pin = if depth == 0 { pin_moved(shape, laid, read)? } else { pin_by_corner(shape, read)? };
        let out = at_pin(read, pin);
        self.moved.insert(key, (Arc::clone(shape), Arc::clone(&out)));
        Some(out)
    }

    /// The shape as it is saved, when that is not the shape itself: a table's group, or a group that holds one.
    fn shape(&mut self, page: u32, shape: &Arc<Shape>, depth: usize) -> Option<Arc<Shape>> {
        if shape.children.is_empty() {
            return None;
        }
        let key = Arc::as_ptr(shape).addr();
        if let Some((_, done)) = self.shapes.get(&key) {
            return Some(Arc::clone(done));
        }
        let folded = match self.table(page, shape) {
            Some(Folded::Object(object)) => object,
            Some(Folded::Ordinary(group)) => {
                self.ordinary = self.ordinary.saturating_add(1);
                group
            }
            None if depth < MAX_SHAPE_DEPTH => {
                let children = self.list(page, &shape.children, depth.saturating_add(1))?;
                Arc::new(Shape { children, ..Shape::clone(shape) })
            }
            None => return None,
        };
        self.shapes.insert(key, (Arc::clone(shape), Arc::clone(&folded)));
        Some(folded)
    }

    /// What `group` is saved as, when it is a table's.
    fn table(&self, page: u32, group: &Shape) -> Option<Folded> {
        let mark = TableMark::of(&group.ext.get()?.odf)?;
        let members = || group.children.iter().map(|member| &**member);
        // Words another program changed (their stamp is off) are written back with the rest of the object: only looks or places leave no table.
        if mark.looks != looks_stamp(members()) {
            return Some(Folded::Ordinary(Arc::new(without_table(group))));
        }
        Some(Folded::Object(object(group, self.objects.get(&(page, group.id)))))
    }
}

/// The number the cell `name` of `shape` holds.
fn number(shape: &Shape, name: &str) -> Option<f64> {
    shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number())
}

/// Whether the pin is all that tells `shape` from `laid`: a move, or a group around them that was fitted again. `None` for a shape without a pin.
fn moved_only(shape: &Shape, laid: &Shape) -> Option<bool> {
    let mut back = shape.clone();
    let sheet = Arc::make_mut(&mut back.sheet);
    for name in ["PinX", "PinY"] {
        sheet.cells.put(name, laid.sheet.cell(name)?.clone());
    }
    Some(back == *laid)
}

/// The pin of `read` moved as far as `shape` stands from `laid`: the two are measured from the same place, the page.
fn pin_moved(shape: &Shape, laid: &Shape, read: &Shape) -> Option<[f64; 2]> {
    let moved = |name: &str| Some(number(read, name)? + (number(shape, name)? - number(laid, name)?));
    Some([moved("PinX")?, moved("PinY")?])
}

/// The pin that gives `read` the top left corner of `shape`, in the frame `shape` is measured in.
fn pin_by_corner(shape: &Shape, read: &Shape) -> Option<[f64; 2]> {
    let above = |shape: &Shape| Some(number(shape, "Height")? - number(shape, "LocPinY")?);
    let flip = if number(shape, "FlipY").is_none_or(|flip| flip == 0.0) { 1.0 } else { -1.0 };
    let by = (above(shape)? - above(read)?) * flip;
    let (sin, cos) = number(shape, "Angle").unwrap_or(0.0).sin_cos();
    Some([number(shape, "PinX")? - sin * by, number(shape, "PinY")? + cos * by])
}

/// `read` with its pin at `pin`, and `read` itself when its pin is there already. Each pin cell keeps what the file said of it beside its number, its unit with it.
fn at_pin(read: &Arc<Shape>, [x, y]: [f64; 2]) -> Arc<Shape> {
    if number(read, "PinX") == Some(x) && number(read, "PinY") == Some(y) {
        return Arc::clone(read);
    }
    let mut out = Shape::clone(read);
    let sheet = Arc::make_mut(&mut out.sheet);
    for (name, value) in [("PinX", x), ("PinY", y)] {
        let mut cell = sheet.cell(name).cloned().unwrap_or_default();
        cell.value = Some(Value::number9(value));
        sheet.cells.put(name, cell);
    }
    Arc::new(out)
}

/// The object shape for the group of a table: the group's place, look, links and data on a `Foreign` shape, without the members, the mark and the cells the group took. `read` is the shape as it was
/// read: its picture comes back when the object still keeps the same markup, and the very shape when nothing differs.
fn object(group: &Shape, read: Option<&Arc<Shape>>) -> Arc<Shape> {
    let mut object = group.clone();
    object.kind = ShapeType::Foreign;
    object.children = ShapeList::new();
    let sheet = Arc::make_mut(&mut object.sheet);
    for name in GROUP_CELLS {
        match read.and_then(|read| read.sheet.cell(name)) {
            Some(cell) => sheet.cells.put(name, cell.clone()),
            None => {
                sheet.remove_cell(&CellAddr::direct(name));
            }
        }
    }
    take_mark(&mut object);
    let kept = |shape: &Shape| shape.ext.get().map(|data| data.odf.kept.clone());
    object.foreign = read.filter(|read| kept(read) == kept(&object)).and_then(|read| read.foreign.clone());
    match read {
        Some(read) if **read == object => Arc::clone(read),
        _ => Arc::new(object),
    }
}

/// The group with no table in it: no mark on it or on its members, none of the markup that stood in the frame, and no style of the cells for the members' words.
pub fn without_table(group: &Shape) -> Shape {
    let mut ordinary = group.clone();
    take_mark(&mut ordinary);
    if ordinary.ext.get().is_some_and(|data| !data.odf.kept.kept.is_empty()) {
        ordinary.ext.make_mut().odf.kept.kept = diacraft_doc::Passthrough::new();
        ordinary.ext.tidy();
    }
    ordinary.children = ShapeList::from_vec(ordinary.children.iter().map(plain_member).collect());
    ordinary
}

/// A member of a table's group as a shape of its own. The styles that its words name are the table's: a file without the table does not hold them, so the words are written with the look that
/// their rows hold.
fn plain_member(member: &Arc<Shape>) -> Arc<Shape> {
    if !member.ext.get().is_some_and(|data| data.odf.held.iter().any(|held| held.group == HeldGroup::Table)) {
        return Arc::clone(member);
    }
    let mut plain = Shape::clone(member);
    take_mark(&mut plain);
    if let Some(text) = plain.text.as_mut().filter(|text| text.ext.get().is_some_and(|data| !data.odf.paragraphs.is_empty())) {
        let text = Arc::make_mut(text);
        text.ext.make_mut().odf.paragraphs = Vec::new();
        text.ext.tidy();
    }
    Arc::new(plain)
}

/// Takes the held values of the mark from `shape`.
fn take_mark(shape: &mut Shape) {
    if shape.ext.get().is_some_and(|data| data.odf.held.iter().any(|held| held.group == HeldGroup::Table)) {
        shape.ext.make_mut().odf.held.retain(|held| held.group != HeldGroup::Table);
        shape.ext.tidy();
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/table/fold/tests.rs"]
mod tests;
