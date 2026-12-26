//! What the shapes of a sequence diagram are made into: their ids and masters, the glue between them, the texts that stand outside their boxes and the charge of the memory.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Connect, Document, RowKey, Shape, ShapeType, Text};

use super::plan::{Bar, TEXT_POINTS, TOLERANCE};
use super::rows::STEP;
use crate::draw::{EndGlue, TextExtent, imported_line, page_mut};
use crate::graphpage::cells::points;
use crate::graphpage::instances::{Instances, Unmade, dress};
use crate::graphpage::lettering::{Families, Letters, paragraphs, write};
use crate::graphpage::node;
use crate::graphpage::{Meter, NoMemory};
use crate::stencil::{attach_members, drops_as_group, find_master, plain};

/// What the model holds for a shape beside its text, and how often it holds the text.
const SHAPE_BYTES: usize = 49_152;
const TEXT_COPIES: usize = 4;
/// What the model holds for a connection point added to a shape.
const POINT_BYTES: usize = 1_024;
/// The members of the fragments that are groups: the frame and the tag.
const MEMBERS: usize = 2;

/// The most points a shape gives glue.
pub(super) const MOST_POINTS: u32 = 256;

/// The most pairs of points below the upper end of an activation.
const MOST_PAIRS: u32 = 50;

/// What the shapes are made into.
pub(super) struct Maker {
    meter: Meter,
    given: Instances,
    families: Families,
    /// The page's place of depth 0 on the first lifeline.
    origin: (f64, f64),
    /// The shapes, from back to front.
    shapes: Vec<Shape>,
    glue: Vec<Connect>,
    /// The texts that reach past the boxes of their shapes, by the shapes' places.
    texts: Vec<TextExtent>,
    /// The ends that have no point to be glued to.
    unglued: u64,
}

/// What [`Maker`] made.
pub(super) struct Made {
    pub(super) shapes: Vec<Shape>,
    pub(super) glue: Vec<Connect>,
    pub(super) texts: Vec<TextExtent>,
    pub(super) unglued: u64,
}

impl Maker {
    /// A maker for page `page` of `doc` within `room` bytes, with depth 0 of the first lifeline at `origin`.
    pub(super) fn new(doc: &Document, page: u32, room: u64, origin: (f64, f64)) -> Result<Maker, NoMemory> {
        let given = Instances::of(doc, page)?;
        let meter = Meter { left: room };
        Ok(Maker { meter, given, families: Families::new(), origin, shapes: Vec::new(), glue: Vec::new(), texts: Vec::new(), unglued: 0 })
    }

    /// The page's place of the point `across` from the first lifeline at the depth `depth`.
    pub(super) fn at(&self, across: f64, depth: f64) -> (f64, f64) {
        (self.origin.0 + across, self.origin.1 - depth)
    }

    /// A new instance of the master `master` with the text `label`, which the caller places and pushes.
    pub(super) fn instance(&mut self, doc: &mut Document, master: &str, label: &str) -> Result<Shape, Unmade> {
        self.charge(label)?;
        let mut shape = Shape { kind: ShapeType::Shape, ..Shape::new(self.given.next_id()?) };
        self.given.become_one(doc, &mut self.meter, &mut shape, master)?;
        self.letter(&mut shape, label)?;
        Ok(shape)
    }

    /// A new line of the master `master` with the text `label`, from its begin to its end, each glued where it names a point. The caller dresses and pushes it.
    pub(super) fn line(
        &mut self,
        doc: &mut Document,
        master: &str,
        label: &str,
        [begin, end]: [(Option<EndGlue>, (f64, f64)); 2],
    ) -> Result<Shape, Unmade> {
        self.charge(label)?;
        let (mut shape, rows) = imported_line(self.given.next_id()?, begin, end);
        self.given.become_one(doc, &mut self.meter, &mut shape, master)?;
        self.letter(&mut shape, label)?;
        self.glue.extend(rows);
        Ok(shape)
    }

    /// `shape`, made by [`Maker::instance`] from the master `id` that may be a group, with a member for each the master has. The page `page` holds nothing yet: the shapes made are pushed at the end.
    pub(super) fn grouped(&mut self, doc: &mut Document, page: u32, shape: Shape, id: &str) -> Result<Shape, Unmade> {
        let spec = find_master(id).ok_or(NoMemory)?;
        if !drops_as_group(spec, self.given.units()) {
            return Ok(shape);
        }
        self.meter.charge(SHAPE_BYTES.saturating_mul(MEMBERS))?;
        let (shape_id, master) = (shape.id, shape.master.ok_or(NoMemory)?);
        page_mut(doc, page).ok_or(NoMemory)?.push_shape(Arc::new(shape));
        if let Some(highest) = attach_members(doc, page, shape_id, master, shape_id).map_err(Unmade::Master)? {
            self.given.took(highest);
        }
        let held = std::mem::take(&mut page_mut(doc, page).ok_or(NoMemory)?.shapes);
        Ok(held.iter().next().cloned().map(Arc::unwrap_or_clone).ok_or(NoMemory)?)
    }

    /// A new shape of no master, a box of `size` with the text `label` set in `letters`, which the caller places, dresses and pushes.
    pub(super) fn boxed(&mut self, label: &str, letters: &Letters, size: (f64, f64)) -> Result<Shape, Unmade> {
        self.charge(label)?;
        let mut shape = Shape { kind: ShapeType::Shape, sheet: Arc::new(node::sheet(size)), ..Shape::new(self.given.next_id()?) };
        write(&mut shape, &paragraphs(label), Some(letters), &mut self.families, &mut self.meter)?;
        Ok(shape)
    }

    /// Charges the memory of `points` connection points added to a shape, before they are added.
    pub(super) fn charge_points(&mut self, points: u32) -> Result<(), NoMemory> {
        self.meter.charge(usize::try_from(points).unwrap_or(usize::MAX).saturating_mul(POINT_BYTES))
    }

    fn charge(&mut self, label: &str) -> Result<(), NoMemory> {
        self.meter.charge(SHAPE_BYTES.saturating_add(label.len().saturating_mul(TEXT_COPIES)))
    }

    fn letter(&mut self, shape: &mut Shape, label: &str) -> Result<(), NoMemory> {
        if label.is_empty() {
            return Ok(());
        }
        write(shape, &paragraphs(label), None, &mut self.families, &mut self.meter)
    }

    /// Puts `shape` in front of the shapes made, and gives its `ID`.
    pub(super) fn push(&mut self, shape: Shape) -> u32 {
        let id = shape.id;
        self.shapes.push(shape);
        id
    }

    /// Takes in the text of `size` of the shape pushed last, which reaches past that shape's box.
    pub(super) fn text_of_last(&mut self, size: (f64, f64)) {
        if let Some(place) = self.shapes.len().checked_sub(1) {
            self.texts.push(TextExtent { place, size });
        }
    }

    /// The glue of an end at the depth `depth` of the lifeline `id`: its point 0.25 apart from the next, `None` past the points a shape may have.
    pub(super) fn lifeline_glue(&mut self, id: u32, depth: f64) -> Option<EndGlue> {
        let found = steps(depth).filter(|steps| (1..=MOST_POINTS).contains(steps));
        self.glued(id, found.and_then(|steps| steps.checked_sub(1)))
    }

    /// The glue of an end at the depth `depth` of the bar `id`: a point of the pair that far below its upper end, on the right or on the left.
    pub(super) fn bar_glue(&mut self, id: u32, bar: &Bar, depth: f64, on_right: bool) -> Option<EndGlue> {
        let below = steps(depth - bar.start).filter(|pair| *pair <= MOST_PAIRS);
        let reaches = depth <= bar.end + TOLERANCE;
        let found = below.filter(|_| reaches).map(|pair| pair.saturating_mul(2).saturating_add(u32::from(!on_right)));
        self.glued(id, found)
    }

    /// The glue at point `index` of the shape `id`, counting an end with no point.
    fn glued(&mut self, id: u32, index: Option<u32>) -> Option<EndGlue> {
        if index.is_none() {
            self.unglued = self.unglued.saturating_add(1);
        }
        index.map(|index| EndGlue::Point { shape: id, index })
    }

    pub(super) fn made(self) -> Made {
        Made { shapes: self.shapes, glue: self.glue, texts: self.texts, unglued: self.unglued }
    }
}

/// Sets the text of `shape` in the small letters, where its master has another size.
pub(super) fn small_letters(shape: &mut Shape) {
    let size = CellAddr::in_row("Character", None, RowKey::Ix(0), "Size");
    // A sheet with no room for the cell keeps the letters of its master.
    Arc::make_mut(&mut shape.sheet).set_cell(&size, points(TEXT_POINTS)).ok();
}

/// Sets the text of `shape` aligned left, as the masters of the fragments and operands have their guards: the letters of the importer are centred.
pub(super) fn left_aligned(shape: &mut Shape) {
    let align = CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign");
    // A sheet with no room for the cell keeps the alignment of its letters.
    Arc::make_mut(&mut shape.sheet).set_cell(&align, plain(0.0)).ok();
}

/// Gives `shape` an empty text of its own, so that the words of its master are not shown.
pub(super) fn blank_text(shape: &mut Shape) {
    shape.text = Some(Arc::new(Text::default()));
}

/// [`dress`] for a line of a master that no router routes: without the route and its geometry, and without `also` cells of the tool's, so that the master's stand.
pub(super) fn unroute(shape: &mut Shape, also: &[&str]) {
    dress(shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.sections.retain(|section| !matches!(section.name.as_str(), "User" | "Geometry"));
    for name in ["ObjType", "GlueType"].iter().chain(also) {
        sheet.cells.remove(*name);
    }
}

/// How many steps of points `depth` is, `None` when it is no whole number of them.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a whole number from 0 to a lifeline's foot, checked below")]
pub(super) fn steps(depth: f64) -> Option<u32> {
    let steps = (depth / STEP).round();
    ((0.0..=f64::from(u32::MAX)).contains(&steps) && (steps * STEP - depth).abs() < 1.0e-6).then_some(steps as u32)
}
