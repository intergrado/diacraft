//! What the page shows of the shapes of one page, for the check of overlapping shapes: the closed outlines of each and of its members at every depth, in the page's coordinates.
//! A member counts for nothing when it is deleted or a guide, when the layers it is on are all hidden, or when it shows no outline. A group that says `DisplayMode` 0 draws its
//! members alone.

use diacraft_doc::{CellAddr, Document, MAX_SHAPE_DEPTH, Member, Owner, Shape, ShapeRef, ShapeType, SheetRef};
use kurbo::Affine;

use super::area::Item;
use crate::draw::obstacle::HiddenLayers;
use crate::draw::read::Reader;
use crate::draw::shapeops::{self, Budget};

/// The most shapes of one page whose outlines are read, each member of a group counted. A master of many members that is placed many times holds more than a file says.
pub(super) const MAX_PARTS: usize = 500_000;

/// Reads what the shapes of one page show, counting the parts it reads.
pub(super) struct Walk<'a> {
    reader: Reader<'a>,
    hidden: HiddenLayers,
    parts_left: usize,
}

/// The page holds more parts than are read.
struct TooMany;

impl<'a> Walk<'a> {
    /// A walk of the page `page` that reads `parts` shapes at most.
    pub(super) fn new(doc: &'a Document, page: u32, parts: usize) -> Walk<'a> {
        Walk { reader: Reader::new(doc), hidden: HiddenLayers::of(doc, Owner::Page(page)), parts_left: parts }
    }

    /// What each of `candidates` shows: the shapes with an outline, and the `ID`s of those that were not read because the page holds more parts than are read.
    pub(super) fn items(mut self, candidates: &[(u32, ShapeRef)]) -> (Vec<Item>, Vec<u32>) {
        let mut items = Vec::new();
        for (k, (id, at)) in candidates.iter().enumerate() {
            match self.item(*id, at) {
                Ok(found) => items.extend(found),
                Err(TooMany) => return (items, candidates.iter().skip(k).map(|(id, _)| *id).collect()),
            }
        }
        (items, Vec::new())
    }

    /// What the shape `id` at `at` of the page shows, its members with it: `None` for a shape that shows no closed outline, and for one with more geometry than is read.
    fn item(&mut self, id: u32, at: &ShapeRef) -> Result<Option<Item>, TooMany> {
        let mut budget = Budget::new();
        let mut fills = Vec::new();
        let mut stack = vec![(at.clone(), Affine::IDENTITY, 1_usize)];
        while let Some((at, into, depth)) = stack.pop() {
            let Some(shape) = self.reader.doc().shape(&at) else { continue };
            if shape.del || shape.kind == ShapeType::Guide {
                continue;
            }
            self.parts_left = self.parts_left.checked_sub(1).ok_or(TooMany)?;
            let sheet = SheetRef::Shape(at.clone());
            let map = into * self.reader.pose(&sheet).to_affine();
            if !map.as_coeffs().iter().all(|c| c.is_finite()) {
                continue;
            }
            let members = if depth < MAX_SHAPE_DEPTH { self.members(&at, shape) } else { Vec::new() };
            if stack.len().saturating_add(members.len()) > self.parts_left {
                return Err(TooMany);
            }
            if self.shows_own(&sheet, shape, !members.is_empty()) {
                let Ok(fill) = shapeops::fill_of(&self.reader, id, &at, map, &mut budget) else { return Ok(None) };
                fills.extend(fill);
            }
            stack.extend(members.into_iter().map(|member| (member, map, depth.saturating_add(1))));
        }
        Ok(Item::of(id, fills))
    }

    /// The members of the shape, its own and the ones its master gives it, as the page draws them.
    fn members(&self, at: &ShapeRef, shape: &Shape) -> Vec<ShapeRef> {
        if shape.children.is_empty() && shape.master.is_none() && shape.master_shape.is_none() {
            return Vec::new();
        }
        let members = self.reader.resolver().effective_members(at).unwrap_or_default();
        members
            .into_iter()
            .map(|member| match member {
                Member::Local(at) | Member::Omitted(at) => at,
            })
            .collect()
    }

    /// Whether the page shows the outline of the shape itself: it is on a shown layer, and a group does not say that it draws its members alone.
    fn shows_own(&self, sheet: &SheetRef, shape: &Shape, is_group: bool) -> bool {
        let mode = CellAddr::direct("DisplayMode");
        if is_group && self.reader.is_set(sheet, &mode) && self.reader.addr_number(sheet, &mode) < 0.5 {
            return false;
        }
        !self.hidden.hides(&self.reader, sheet, shape)
    }
}
