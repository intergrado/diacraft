//! **The style links that an `.odg` gives a shape of a master, and that are not the shape's own**.
//!
//! An `.odg` holds no master that another program reads, so a shape's automatic style names the style that the shape follows as its parent, or none, which is the root. Read as links of its own, they
//! would go before the shape of its master and hide what that holds. So [`LeftLinks`] takes them off a shape that stands for a shape of a master:
//!
//! * a link to the root, for the file names no style there;
//! * three links to the `Theme` style, for each family that the master's shape links to it too. For another the link stays, and what the shape has read from its master becomes its own.
//!
//! A link to any other style is one that the file names, and stays.

use std::sync::Arc;

use crate::catalogue::Family;
use crate::parts::document::Document;
use crate::parts::shape::{MAX_SHAPE_DEPTH, Shape};
use crate::sheet::cell::Cell;
use crate::sheet::resolve::{MAX_MASTER_CELLS, MasterCells, Resolver, TooManyCells};
use crate::sheet::sheet_ref::{Owner, ShapeRef, SheetRef, Visit, walk};
use crate::sheet::{CellAddr, Links};

use super::OdfShape;

/// The `NameU` of the style that a shape follows to take the theme's values.
const THEME: &str = "Theme";

const FAMILIES: [Family; 3] = [Family::Line, Family::Fill, Family::Text];

/// Which shapes have their links from the reader of an `.odg`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReaderLinks {
    /// Every shape: the drawing was read from one now.
    OfAll,
    /// Those that hold the data of an element of one ([`is_from_odg`]).
    OfThoseThatCameFromOne,
}

/// What is done to one shape.
struct Left {
    at: ShapeRef,
    /// The links that stay its own.
    links: Links,
    /// Whether one is taken off.
    is_taken_off: bool,
    /// Whether the three named the style of the theme. (A link to another style is the file's own, and hides what it hides.)
    by_the_theme: bool,
    /// The cells of its master that a link which stays would hide.
    held: Vec<(CellAddr, Cell)>,
}

/// The links that the reader of an `.odg` gave the shapes of a drawing, found and not yet taken off.
pub struct LeftLinks {
    found: Vec<Left>,
}

impl LeftLinks {
    /// Finds them (the module documentation of `reader_links.rs` says which). `most` is how many cells the drawing has room for, asked where a shape is to hold one. [`TooManyCells`] for a drawing
    /// whose shapes ask for more cells of their masters than that or than [`MAX_MASTER_CELLS`]: it keeps the links that its file has.
    pub fn of(doc: &Document, whose: ReaderLinks, most: impl FnOnce() -> u64) -> Result<LeftLinks, TooManyCells> {
        if doc.masters.is_empty() {
            return Ok(LeftLinks { found: Vec::new() });
        }
        let theme = doc.styles.iter().find(|style| style.name_u.as_deref() == Some(THEME)).map(|style| style.id).filter(|id| *id != 0);
        let mut found = found_in(doc, whose, theme);
        give_what_would_be_hidden(doc, &mut found, most)?;
        found.retain(|left| left.is_taken_off || !left.held.is_empty());
        Ok(LeftLinks { found })
    }

    /// How many shapes change.
    pub fn shapes(&self) -> usize {
        self.found.len()
    }

    /// How many cells the shapes are given, to be charged before they are.
    pub fn cells(&self) -> usize {
        self.found.iter().fold(0, |cells, left| cells.saturating_add(left.held.len()))
    }

    /// Takes the links off the shapes of `doc`, the drawing they were found in. A page none of whose shapes changes is the very one it was.
    pub fn take_off(self, doc: &mut Document) {
        for left in self.found {
            let Some(mut counted) = doc.counted_mut(&SheetRef::Shape(left.at)) else { continue };
            counted.sheet.links = left.links;
            for (addr, cell) in left.held {
                // (A sheet with no room for the cell takes it from the style, as another program does.)
                let _ = counted.set_cell(&addr, cell);
            }
        }
    }
}

/// Whether a shape was read from an `.odg`: it holds the data of an element of one. The element of a group may say nothing to hold, and then its first member is asked, at any depth.
pub fn is_from_odg(shape: &Shape) -> bool {
    let mut at = shape;
    for _ in 0..=MAX_SHAPE_DEPTH {
        if at.ext.get().is_some_and(|data| data.odf != OdfShape::default()) {
            return true;
        }
        let Some(member) = at.children.iter().find(|member| !member.del) else { return false };
        at = member;
    }
    false
}

/// Notes for each shape that keeps a link the cells of its master that the link hides: what it reads there with no link of its own.
fn give_what_would_be_hidden(doc: &Document, found: &mut [Left], most: impl FnOnce() -> u64) -> Result<(), TooManyCells> {
    let keeps_the_theme = |left: &Left| left.by_the_theme && left.links != Links::default();
    if !found.iter().any(keeps_the_theme) {
        return Ok(());
    }
    let mut bare = doc.clone();
    for left in found.iter().filter(|left| keeps_the_theme(left)) {
        if let Some(counted) = bare.counted_mut(&SheetRef::Shape(left.at.clone())) {
            counted.sheet.links = Links::default();
        }
    }
    let res = Resolver::new(&bare);
    let mut cells = MasterCells::new(&res, most().min(MAX_MASTER_CELLS));
    for left in found.iter_mut().filter(|left| keeps_the_theme(left)) {
        left.held = cells.hidden_by(&left.at, left.links)?;
    }
    Ok(())
}

/// The shapes of the pages that hold such a link.
fn found_in(doc: &Document, whose: ReaderLinks, theme: Option<u32>) -> Vec<Left> {
    let res = Resolver::new(doc);
    let mut found = Vec::new();
    // (A page whose `ID` an earlier one has is named by no reference.)
    for page in doc.pages.iter().filter(|page| res.page(page.id).is_some_and(|first| Arc::ptr_eq(first, page))) {
        walk(&page.shapes, |shape, path| {
            let has_links = !shape.del && shape.sheet.links != Links::default() && (shape.master.is_some() || shape.master_shape.is_some());
            if has_links && (whose == ReaderLinks::OfAll || is_from_odg(shape)) {
                let at = ShapeRef { owner: Owner::Page(page.id), path: path.to_vec() };
                found.extend(left_of(&res, at, shape.sheet.links, theme));
            }
            if shape.children.is_empty() { Visit::Skip } else { Visit::Descend }
        });
    }
    found
}

/// What is done to the shape at `at` with the links `own`; `None` where they are its own, and for a shape that stands for none of a master.
fn left_of(res: &Resolver<'_>, at: ShapeRef, own: Links, theme: Option<u32>) -> Option<Left> {
    let step = res.master_step(&at).ok()??;
    let theirs = res.shape(&step.shape)?.sheet.links;
    let by_the_theme = theme.is_some() && FAMILIES.iter().all(|family| own.get(*family) == theme);
    let stays = |family: Family| own.get(family).filter(|id| *id != 0 && !(by_the_theme && theirs.get(family) == Some(*id)));
    let links = Links { line: stays(Family::Line), fill: stays(Family::Fill), text: stays(Family::Text) };
    let is_taken_off = links != own;
    (is_taken_off || by_the_theme).then(|| Left { at, links, is_taken_off, by_the_theme, held: Vec::new() })
}
