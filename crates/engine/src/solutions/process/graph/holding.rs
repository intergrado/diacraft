//! What holds a shape of a page: the walk upward through containers, edges and lists.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_doc::SheetRef;

use super::rows::Rows;
use crate::draw::container::Holders;
use crate::draw::ties::{IN_CONTAINER, IN_LIST, ON_EDGE, Ties};
use crate::draw::{Problem, Reader};

/// The most steps of a walk upward: a shape held by more is held by none.
const MAX_STEPS: usize = 64;

/// The most shapes the ties read for one page may name in all. A page names each shape once for each thing that holds it.
const MAX_NAMED: usize = 2_000_000;

/// The shapes that hold the shapes of one page, each looked at once.
pub(super) struct Holding<'r, 'a> {
    reader: &'r Reader<'a>,
    holders: Holders<'a>,
    above: HashMap<u32, Rc<Vec<u32>>>,
    frames: HashMap<u32, bool>,
    lanes: HashMap<u32, bool>,
    named: usize,
}

/// What a holder is to the walk upward that comes to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Met {
    /// It was put down before, with all that hold it.
    Before,
    /// It is still on the way, so that it holds itself in the end, or it is one too many: the walk gives nothing.
    Stop,
    /// It goes on the way.
    New,
}

impl<'r, 'a> Holding<'r, 'a> {
    pub(super) fn read(reader: &'r Reader<'a>, page: u32) -> Result<Holding<'r, 'a>, Problem> {
        let holders = Holders::read(reader.doc(), page)?;
        Ok(Holding { reader, holders, above: HashMap::new(), frames: HashMap::new(), lanes: HashMap::new(), named: 0 })
    }

    /// The sheet of the shape `id` of the page's own list.
    pub(super) fn sheet(&self, id: u32) -> Option<SheetRef> {
        self.holders.shape_ref(id).map(SheetRef::Shape)
    }

    /// The place of the shape `id` in the page's own list.
    pub(super) fn place(&self, id: u32) -> Option<u32> {
        self.holders.shape_ref(id)?.path.first().copied()
    }

    /// Whether the shape is the frame of a pool or of a cross-functional flowchart.
    pub(super) fn is_frame(&mut self, id: u32) -> Result<bool, Problem> {
        if let Some(known) = self.frames.get(&id) {
            return Ok(*known);
        }
        let is_frame = self.holders.is_frame(id)?;
        self.frames.insert(id, is_frame);
        Ok(is_frame)
    }

    /// Whether the shape is a lane of a pool or of a cross-functional flowchart: its category says so.
    pub(super) fn is_lane(&mut self, id: u32) -> bool {
        if let Some(known) = self.lanes.get(&id) {
            return *known;
        }
        let categories = self.sheet(id).map(|sheet| Rows::new(self.reader, &sheet).categories()).unwrap_or_default();
        let is_lane = categories.iter().any(|word| word.eq_ignore_ascii_case("Swimlane"));
        self.lanes.insert(id, is_lane);
        is_lane
    }

    /// The first shape of `held`, which is a walk upward, that is a frame.
    pub(super) fn frame_among(&mut self, held: &[u32]) -> Result<Option<u32>, Problem> {
        for id in held {
            if self.is_frame(*id)? {
                return Ok(Some(*id));
            }
        }
        Ok(None)
    }

    /// The lanes of the frame `frame` that stand in it, in the order its list names them.
    pub(super) fn lanes_of(&mut self, frame: u32) -> Result<Vec<u32>, Problem> {
        let mut lanes = Vec::new();
        let mut seen = HashSet::new();
        for part in self.holders.parts(frame)? {
            for id in self.holders.list_members_of(part)? {
                // A lane that is in no list, or in another frame's, says so itself.
                let stands = seen.insert(id) && self.is_lane(id) && {
                    let held = self.upward(id)?;
                    self.frame_among(&held)? == Some(frame)
                };
                if stands {
                    lanes.push(id);
                }
            }
        }
        Ok(lanes)
    }

    /// The shape `id` and all that hold it, each once and before whatever holds it, so that the first of a sort is the innermost. Of two that do not hold each other the one named
    /// first comes first. Empty for a shape that holds itself in the end, and for one held by more than [`MAX_STEPS`] shapes: it counts as held by none.
    pub(super) fn upward(&mut self, id: u32) -> Result<Vec<u32>, Problem> {
        walk_up(id, |shape, place| Ok(self.above(shape)?.get(place).copied()))
    }

    /// The containers on whose edge the shape stands, in the order it names them: left, right, top, bottom.
    pub(super) fn edges(&mut self, id: u32) -> Result<Vec<u32>, Problem> {
        let ties = self.ties(id)?;
        Ok(ON_EDGE.iter().flat_map(|code| ties.ids(*code)).filter(|holder| *holder != id).collect())
    }

    /// The shapes of the page that hold the shape itself, the last named first: its containers, those on whose edge it stands and its list.
    fn above(&mut self, id: u32) -> Result<Rc<Vec<u32>>, Problem> {
        if let Some(known) = self.above.get(&id) {
            return Ok(Rc::clone(known));
        }
        let ties = self.ties(id)?;
        let codes = std::iter::once(IN_CONTAINER).chain(ON_EDGE).chain([IN_LIST]);
        let mut above: Vec<u32> = codes.flat_map(|code| ties.ids(code)).filter(|holder| self.holders.shape_ref(*holder).is_some()).collect();
        above.reverse();
        let above = Rc::new(above);
        self.above.insert(id, Rc::clone(&above));
        Ok(above)
    }

    fn ties(&mut self, id: u32) -> Result<Ties, Problem> {
        let Some(sheet) = self.sheet(id) else { return Ok(Ties::default()) };
        let ties = Ties::of_sheet(self.reader, &sheet);
        self.named = self.named.saturating_add(ties.named());
        if self.named > MAX_NAMED {
            return Err(Problem::failed("The containers of this page name too many shapes to read it as a process."));
        }
        Ok(ties)
    }
}

/// The walk of [`Holding::upward`] from `id`. `holder_of` tells the shape that stands at a place of the list of those that hold another, and nothing past the end of that list.
fn walk_up<E>(id: u32, mut holder_of: impl FnMut(u32, usize) -> Result<Option<u32>, E>) -> Result<Vec<u32>, E> {
    // A walk in depth, each shape put down when all that hold it are: turned round, a shape comes before its holders.
    let mut order: Vec<u32> = Vec::new();
    let mut way = vec![(id, 0_usize)];
    while let Some((shape, next)) = way.last_mut() {
        let Some(holder) = holder_of(*shape, *next)? else {
            order.push(*shape);
            way.pop();
            continue;
        };
        *next = next.saturating_add(1);
        match met(order.contains(&holder), way.iter().any(|(shape, _)| *shape == holder), order.len().saturating_add(way.len())) {
            Met::Before => {}
            Met::Stop => return Ok(Vec::new()),
            Met::New => way.push((holder, 0)),
        }
    }
    order.reverse();
    Ok(order)
}

/// What the walk makes of a holder, after it met `count` shapes: whether it has put that one down, and whether it is on the way.
fn met(is_down: bool, is_on_way: bool, count: usize) -> Met {
    if is_down {
        Met::Before
    } else if is_on_way || count > MAX_STEPS {
        Met::Stop
    } else {
        Met::New
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/graph/holding/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/solutions/process/graph/holding/kani_proofs.rs"]
mod kani_proofs;
