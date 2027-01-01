//! The outlines of shapes: what the steps of a read that follow the pages ask of a shape, and no more.
//!
//! An outline has the shape's number, kind, names and links to a master, and outlines of its members. Of its sheet it has what is asked for:
//!
//! * the links to style sheets and the rows of its connection points, by their keys: what a glue formula may be glued to;
//! * the cells that place it, where a formula of one picks a point: what a glue formula is;
//! * the sections inherited from a master, where the read left its link out or gave it a title: which rows it is given, or relieved of;
//! * all of it, where a connection in DiaCraft's data names it or a member of it: whether the shape is there still, and stands where it stood.
//!
//! Most shapes have the first alone, and shapes that say the same there share one sheet.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{FormulaSlot, Links, MAX_SHAPE_DEPTH, Row, Section, SectionKey, Shape, ShapeList, Sheet};

use crate::ext::docfile::connects;
use crate::ext::tier3::INHERITED_SECTIONS;
use crate::read::{ITEM_BYTES, ITEMS_PER_CELL, cost};

/// The section of the connection points.
const POINTS: &str = "Connection";

/// The cells that a glue formula may stand in.
const PLACING: [&str; 7] = ["BeginX", "BeginY", "EndX", "EndY", "PinX", "PinY", "Angle"];

/// The function that every glue formula picks its point by, in capitals.
const PICKS_A_POINT: &[u8] = b"PNT";

/// The items an outline holds beside its names: a shape behind an `Arc`, whose sheet others share.
pub(crate) const OUTLINE: usize = cost::held(16 + size_of::<Shape>()).div_ceil(ITEM_BYTES);

/// How many bytes a byte of the text of a formula stands for with what is made of it.
const PARSED: usize = 8;

/// Makes the outlines of the shapes of one read.
#[derive(Default)]
pub(super) struct Outliner {
    /// The shapes that a connection in DiaCraft's data names, on whichever page.
    named: HashSet<u32>,
    /// The sheets that outlines share.
    sheets: HashMap<SheetSays, Arc<Sheet>>,
    /// The items that the outline being made holds of the shape.
    stays: usize,
}

/// What a sheet that outlines share says: the style sheets, and of the section of the connection points whether it is deleted, and its rows.
#[derive(PartialEq, Eq, Hash)]
struct SheetSays {
    styles: [Option<u32>; 3],
    points: Option<(bool, Vec<RowSays>)>,
}

/// The name of a row, its number and whether it is deleted.
type RowSays = (Option<Arc<str>>, Option<u32>, bool);

impl Outliner {
    /// The shapes that the connections in DiaCraft's document file `root` name keep all of their sheets.
    pub(super) fn names_in(&mut self, root: &El) {
        self.named = connects::shapes_named(root);
    }

    /// The outline of `shape`, and the items that it holds. `linked` are the shapes whose link to a master the read left out, or whose title it may have from one.
    pub(super) fn of(&mut self, shape: &Shape, linked: &HashSet<u32>) -> (Shape, u64) {
        self.stays = 0;
        let (outline, _) = self.outline(shape, linked, MAX_SHAPE_DEPTH);
        (outline, self.stays as u64)
    }

    fn holds(&mut self, items: usize) {
        self.stays = self.stays.saturating_add(items);
    }

    /// The outline of `shape` and of its members down to `levels` levels, and whether a connection names the shape or one of them.
    fn outline(&mut self, shape: &Shape, linked: &HashSet<u32>, levels: usize) -> (Shape, bool) {
        let mut named = self.named.contains(&shape.id);
        let mut members = Vec::with_capacity(shape.children.len());
        if let Some(below) = levels.checked_sub(1) {
            for member in shape.children.iter() {
                let (outline, holds_one) = self.outline(member, linked, below);
                named |= holds_one;
                members.push(Arc::new(outline));
            }
        }
        let names = [&shape.name, &shape.name_u].into_iter().flatten().map(|name| name.len()).fold(0, usize::saturating_add);
        // (What is held of a shape that a connection names is not counted by its parts: all of it is taken to stay.)
        self.holds(if named { usize::MAX } else { OUTLINE.saturating_add(cost::text(names).div_ceil(ITEM_BYTES)) });
        let outline = Shape {
            id: shape.id,
            name: shape.name.clone(),
            name_u: shape.name_u.clone(),
            kind: shape.kind.clone(),
            master: shape.master,
            master_shape: shape.master_shape,
            del: shape.del,
            sheet: if named { Arc::clone(&shape.sheet) } else { self.sheet(shape, linked) },
            text: shape.text.clone().filter(|_| named),
            foreign: shape.foreign.clone().filter(|_| named),
            children: ShapeList::from_vec(members),
            ..Shape::default()
        };
        (outline, named)
    }

    /// What the outline of `shape` has of its sheet.
    fn sheet(&mut self, shape: &Shape, linked: &HashSet<u32>) -> Arc<Sheet> {
        let sheet = &shape.sheet;
        let mut out = self.shared(sheet);
        if PLACING.iter().any(|name| picks_a_point(sheet, name)) {
            let own = Arc::make_mut(&mut out);
            for name in PLACING {
                if let Some(cell) = sheet.cell(name) {
                    own.cells.put(name, cell.clone());
                    let text = if let FormulaSlot::Local(formula) = &cell.formula { formula.source.len() } else { 0 };
                    self.holds(ITEMS_PER_CELL.saturating_add(text.saturating_mul(PARSED).div_ceil(ITEM_BYTES)));
                }
            }
        }
        if linked.contains(&shape.id) {
            self.holds(usize::MAX);
            let inherited = sheet.sections.iter().filter(|section| INHERITED_SECTIONS.contains(&section.name.as_str()));
            Arc::make_mut(&mut out).sections.extend(inherited.cloned());
        }
        out
    }

    /// The sheet that all outlines share whose shapes name the style sheets of `sheet` and have the connection points it has.
    fn shared(&mut self, sheet: &Sheet) -> Arc<Sheet> {
        let points = sheet.section(&SectionKey::new(POINTS, None));
        let says = SheetSays {
            styles: [sheet.links.line, sheet.links.fill, sheet.links.text],
            points: points.map(|points| (points.del, points.rows.iter().map(|row| (row.name.clone(), row.ix, row.del)).collect())),
        };
        if let Some(made) = self.sheets.get(&says) {
            return Arc::clone(made);
        }
        let [line, fill, text] = says.styles;
        let mut made = Sheet { links: Links { line, fill, text }, ..Sheet::default() };
        if let Some((del, rows)) = &says.points {
            let mut section = Section::new(POINTS, None);
            section.del = *del;
            for (name, ix, del) in rows {
                section.rows.push(Arc::new(Row { name: name.clone(), ix: *ix, del: *del, ..Row::default() }));
            }
            made.sections.push(Arc::new(section));
        }
        let made = Arc::new(made);
        self.sheets.insert(says, Arc::clone(&made));
        made
    }
}

/// Whether the cell `name` of `sheet` holds a formula of its own that may pick a point.
fn picks_a_point(sheet: &Sheet, name: &str) -> bool {
    match sheet.cell(name).map(|cell| &cell.formula) {
        Some(FormulaSlot::Local(formula)) => {
            formula.source.as_bytes().windows(PICKS_A_POINT.len()).any(|word| word.eq_ignore_ascii_case(PICKS_A_POINT))
        }
        _ => false,
    }
}
