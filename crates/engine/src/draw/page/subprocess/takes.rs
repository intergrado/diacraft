//! Which shapes the sub-process commands take, and the words for what they do not.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, ShapeRef, ShapeType, SheetRef};

use crate::draw::container::{Holders, with_contents};
use crate::draw::layers::{Locks, locked_words};
use crate::draw::{Problem, Reader};

/// What is said when no shape is named.
const SELECT_FIRST: &str = "Select a shape first.";
/// What is said of a background page.
const BACKGROUND: &str = "A background page has no sub-process pages.";
/// What is said of a connector, a line and a guide.
pub(crate) const LINE: &str = "A connector or a line has no sub-process page. Select a shape.";
/// What Create New says of several shapes.
const ONE_SHAPE: &str = "Create New works on one shape. Select one.";
/// What Create from Selection says of one shape that is no container.
const SEVERAL_SHAPES: &str = "Select two or more shapes, or a container.";
/// What Create from Selection says of a lane, a phase and a list of them.
const LANE: &str = "A swimlane moves only with its whole flowchart. Select the shapes in it.";
/// What Create from Selection says of a pool.
const POOL: &str = "A pool does not go on a sub-process page. Select the shapes in it.";

/// A shape named to a command, standing on the page itself.
#[derive(Clone)]
pub(crate) struct Standing {
    pub id: u32,
    pub at: ShapeRef,
    /// Why it may not be changed: it stands on a locked layer.
    pub locked: Option<String>,
}

/// The shapes named to a sub-process command.
pub(crate) struct Taken {
    /// Those that may have a sub-process page, a member of a group standing for its outermost group, each once.
    pub shapes: Vec<Standing>,
    /// The connectors, lines and guides, which have none.
    pub lines: Vec<u32>,
}

/// The one shape Create New works on.
pub(crate) fn create_takes(doc: &Document, page: u32, ids: &[u32]) -> Result<Standing, Problem> {
    let shape = create_asks(doc, page, ids)?;
    match &shape.locked {
        Some(words) => Err(Problem::bad(words.clone())),
        None => Ok(shape),
    }
}

/// The one shape Create New is asked about, on a locked layer or not.
pub(crate) fn create_asks(doc: &Document, page: u32, ids: &[u32]) -> Result<Standing, Problem> {
    let taken = taken(doc, page, ids)?;
    if taken.shapes.len().saturating_add(taken.lines.len()) > 1 {
        return Err(Problem::bad(ONE_SHAPE));
    }
    taken.shapes.into_iter().next().ok_or_else(|| Problem::bad(LINE))
}

/// The shapes Link to Existing works on, and the connectors and lines it passes over. Refused when it could change none.
pub(crate) fn link_takes(doc: &Document, page: u32, ids: &[u32]) -> Result<Taken, Problem> {
    let taken = link_asks(doc, page, ids)?;
    if taken.shapes.iter().any(|shape| shape.locked.is_none()) {
        return Ok(taken);
    }
    Err(Problem::bad(taken.shapes.into_iter().find_map(|shape| shape.locked).unwrap_or_else(|| LINE.to_owned())))
}

/// The shapes Link to Existing is asked about, on locked layers or not. Refused when there are none but connectors and lines.
pub(crate) fn link_asks(doc: &Document, page: u32, ids: &[u32]) -> Result<Taken, Problem> {
    let taken = taken(doc, page, ids)?;
    if taken.shapes.is_empty() {
        return Err(Problem::bad(LINE));
    }
    Ok(taken)
}

/// The shapes Create from Selection is asked about: two or more, connectors counted, of which one is no connector, or one container. A lane, a pool and a lock are told when the
/// command runs ([`move_takes`]).
pub(crate) fn move_asks(doc: &Document, page: u32, ids: &[u32]) -> Result<Taken, Problem> {
    let taken = taken(doc, page, ids)?;
    match taken.shapes.as_slice() {
        [] => return Err(Problem::bad(LINE)),
        [only] if taken.lines.is_empty() => {
            let holders = Holders::read(doc, page)?;
            if !holders.is_container(only.id) && !holders.is_flowchart_part(only.id)? {
                return Err(Problem::bad(SEVERAL_SHAPES));
            }
        }
        _ => {}
    }
    Ok(taken)
}

/// The shapes Create from Selection works on. Refused when a pool would move, and when a lane, a phase or a list of them is named without what holds its whole flowchart.
pub(crate) fn move_takes(doc: &Document, page: u32, ids: &[u32]) -> Result<Taken, Problem> {
    let taken = move_asks(doc, page, ids)?;
    let holders = Holders::read(doc, page)?;
    let (mut parts, mut others) = (Vec::new(), Vec::new());
    for shape in &taken.shapes {
        if holders.is_flowchart_part(shape.id)? { parts.push(shape.id) } else { others.push(shape.id) }
    }
    let carried = with_contents(doc, page, &others)?;
    for id in &carried {
        if !holders.is_flowchart_part(*id)? && holders.is_pool_frame(*id)? {
            return Err(Problem::bad(POOL));
        }
    }
    let carried: HashSet<u32> = carried.into_iter().collect();
    if parts.iter().any(|part| !carried.contains(part)) {
        return Err(Problem::bad(LANE));
    }
    Ok(taken)
}

/// Sorts the shapes `ids` of the page `page`. Refused, in words, when none is named, the page is a background page or a shape is not on it.
fn taken(doc: &Document, page: u32, ids: &[u32]) -> Result<Taken, Problem> {
    if ids.is_empty() {
        return Err(Problem::bad(SELECT_FIRST));
    }
    let on = doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if on.background {
        return Err(Problem::bad(BACKGROUND));
    }
    let ids = crate::draw::scan::distinct(ids);
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let found: HashMap<u32, ShapeRef> = crate::draw::scan::scan(doc, page, &wanted)?.found;
    let reader = Reader::new(doc);
    let mut locks = Locks::default();
    let mut taken = Taken { shapes: Vec::new(), lines: Vec::new() };
    let mut seen = HashSet::new();
    for id in ids {
        let mut at = found.get(&id).cloned().ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))?;
        at.path.truncate(1);
        let shape = doc.shape(&at).ok_or_else(|| Problem::failed("the shape's group is missing"))?;
        if !seen.insert(shape.id) {
            continue;
        }
        if shape.kind == ShapeType::Guide || reader.is_one_d(&SheetRef::Shape(at.clone())) {
            taken.lines.push(shape.id);
            continue;
        }
        let layer = locks.of(reader.worked(), page, shape, || SheetRef::Shape(at.clone()))?;
        let locked = layer.map(|layer| locked_words(shape.id, &layer));
        taken.shapes.push(Standing { id: shape.id, at, locked });
    }
    Ok(taken)
}
