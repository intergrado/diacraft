//! The labels of a connector that are shapes of their own (`docs/commands/file.md`). draw.io lets a connector have several labels: one is the connector's own text, and each
//! other one (a box, a figure on the line, a hidden label) is a shape tied to the route by the formula of its pin. What reads that formula is here, for the writer of `.drawio`
//! and for the delete, the cut, the copy and the move to another page, which take such a label with its connector.
//!
//! **Which shapes.** A shape that is no connector and no guide, in the same list as its connector (the page, or one group), whose `PinX` and `PinY` both still hold
//! `PNTX(PAR(POINTALONGPATH(Sheet.<c>!Geometry1.Path,<t>,<d>)))` and `PNTY(...)`, with or without a number added, of one connector and one place, and to which, or to a shape inside which, no
//! connector is glued. So is the text of an arrow of an Excalidraw file, whose pins take one point with a step along the arrow. One locked against deletion stays. A figure with a picture is a group, and is such a shape with all it holds.
//!
//! **Work.** A look at the shapes named when none of them is one-dimensional; else one pass over each list that holds a connector that goes, and a formula is looked into only when its text holds
//! `POINTALONGPATH`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, FormulaSlot, Owner, Shape, ShapeList, ShapeRef, ShapeType, Sheet, SheetRef};
use diacraft_formula::{BinaryOp, CellRef, Expr, Qualifier, Segment, UnaryOp};
use diacraft_sort::SharedSort as _;

use crate::draw::callouts::MAX_FOLLOWING;
use crate::draw::protect::{Lock, is_on};
use crate::draw::read::Reader;
use crate::draw::remap::{freeze_refs, freeze_refs_of};
use crate::draw::scan::find_named;
use crate::draw::shapes::subtree_ids;
use crate::draw::{Problem, shape_mut};

/// The longest formula of a pin that is read.
const MAX_FORMULA: usize = 2_048;

/// The call that the pin of a tied label makes.
const ALONG: &[u8] = b"POINTALONGPATH";

/// The cells of a shape that stays that become the values they show when the connector they name goes.
const NAMED_CELLS: [&str; 3] = ["PinX", "PinY", "Angle"];

/// What the formula of one pin of a tied label says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pin {
    /// The connector's `ID`.
    pub connector: u32,
    /// The share of the connector's path from its begin, 0 to 1.
    pub share: f64,
    /// The distance to the left of the way of travel, in the connector's own frame.
    pub left: f64,
    /// The step along the way of travel at that share, in the connector's own frame: the text of an arrow of an Excalidraw file has one, a label of a draw.io file has none (0).
    pub along: f64,
    /// What is added to the point along this axis, in the frame of the label's parent.
    pub added: f64,
}

/// The labels of the connectors that go.
#[derive(Debug, Default)]
pub(crate) struct Labels {
    /// Those that go with their connectors, by `ID`, at their places.
    pub going: Vec<(u32, ShapeRef)>,
    /// Those locked against deletion, which stay.
    pub staying: Vec<(u32, ShapeRef)>,
}

/// What both pins of the shape say, when they say one connector and one place on it, as a label of a draw.io file or as the text of an arrow of an Excalidraw file.
pub(crate) fn pins_of(shape: &Shape) -> Option<(Pin, Pin)> {
    drawio_pins(shape).or_else(|| arrow_pins(shape))
}

/// What both pins of a label of a draw.io file say.
fn drawio_pins(shape: &Shape) -> Option<(Pin, Pin)> {
    let x = pin(&shape.sheet.cells.get("PinX")?.formula, "PNTX")?;
    let y = pin(&shape.sheet.cells.get("PinY")?.formula, "PNTY")?;
    ((x.connector, x.share, x.left) == (y.connector, y.share, y.left)).then_some((x, y))
}

/// The `ID` of the connector that both pins of the shape are tied to.
pub(crate) fn tie_of(shape: &Shape) -> Option<u32> {
    pins_of(shape).map(|(x, _)| x.connector)
}

/// The labels of the connectors among the shapes at `paths` of page `page`, but not a shape that goes already (`gone`) or that stays (`stays`). More than [`MAX_FOLLOWING`] are refused in words.
pub(crate) fn labels_of(doc: &Document, page: u32, paths: &[Vec<u32>], gone: &BTreeSet<u32>, stays: &BTreeSet<u32>) -> Result<Labels, Problem> {
    let lists = connectors_at(doc, page, paths);
    let mut found = Labels::default();
    let Some(held) = doc.page(page).filter(|_| !lists.is_empty()) else { return Ok(found) };
    let glued: HashSet<u32> = held.connects.iter().map(|connect| connect.to_sheet).collect();
    let reader = Reader::new(doc);
    // The connector's `ID` and place, and the label's.
    let mut tied: Vec<(u32, &[u32], u32, ShapeRef)> = Vec::new();
    for (parent, connectors) in &lists {
        for (place, shape) in list_at(doc, page, parent).into_iter().flat_map(ShapeList::iter).enumerate() {
            crate::tally::draw::label_looked();
            if shape.del || shape.kind == ShapeType::Guide || gone.contains(&shape.id) || stays.contains(&shape.id) {
                continue;
            }
            let Some((connector, its)) = tie_of(shape).and_then(|id| connectors.get(&id).map(|its| (id, its))) else { continue };
            let at = ShapeRef { owner: Owner::Page(page), path: child(parent, place) };
            if connector == shape.id || reader.is_one_d(&SheetRef::Shape(at.clone())) || subtree_ids(shape).iter().any(|id| glued.contains(id)) {
                continue;
            }
            tied.push((connector, its, shape.id, at));
            if tied.len() > MAX_FOLLOWING {
                return Err(Problem::failed(format!("more than {MAX_FOLLOWING} labels would go with the connectors")));
            }
        }
    }
    if tied.is_empty() {
        return Ok(found);
    }
    // An `ID` names the first shape that has it: a label of a connector whose `ID` an earlier shape holds follows that shape, not the connector that goes.
    let first = find_named(doc, page, &tied.iter().map(|label| label.0).collect())?;
    for (connector, its, id, at) in tied {
        if first.get(&connector).is_none_or(|shape| shape.path != its) {
            continue;
        }
        let list = if is_on(&reader, &SheetRef::Shape(at.clone()), Lock::Delete) { &mut found.staying } else { &mut found.going };
        list.push((id, at));
    }
    Ok(found)
}

/// `shapes` (in document order, none inside another) with the labels of the connectors among them: a copy takes those locked against deletion too (`locked`), a cut leaves them.
pub(crate) fn with_labels(doc: &Document, page: u32, shapes: Vec<(u32, ShapeRef)>, locked: bool) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    let paths: Vec<Vec<u32>> = shapes.iter().map(|(_, at)| at.path.clone()).collect();
    let taken: BTreeSet<u32> = shapes.iter().map(|(id, _)| *id).collect();
    let found = labels_of(doc, page, &paths, &taken, &BTreeSet::new())?;
    let more: Vec<(u32, ShapeRef)> = found.going.into_iter().chain(found.staying.into_iter().filter(|_| locked)).collect();
    if more.is_empty() {
        return Ok(shapes);
    }
    let mut out = shapes;
    out.extend(more);
    out.shared_sort_by(|a, b| a.1.path.cmp(&b.1.path));
    Ok(out)
}

/// The labels that stay, locked against deletion, when the shapes `ids` of page `page` go.
pub(crate) fn staying(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let paths: Vec<Vec<u32>> = find_named(doc, page, &wanted)?.into_values().map(|at| at.path).collect();
    Ok(labels_of(doc, page, &paths, &wanted.into_iter().collect(), &BTreeSet::new())?.staying)
}

/// **What stays names nobody who is gone**: `PinX`, `PinY` and `Angle` of each shape that stays, in a list that holds a connector that goes, that name such a connector become the values they
/// show. A shape that follows the connector so is one of its own that stays: every other cell of it that names the connector becomes its value too. `paths` are the shapes that go and `named` the `ID`s that name them. A shape on a locked layer refuses in words, since it would be written.
pub(crate) fn let_go(doc: &mut Document, page: u32, paths: &[Vec<u32>], named: &BTreeSet<u32>) -> Result<(), Problem> {
    let lists = connectors_at(doc, page, paths);
    let connectors: HashSet<u32> = lists.values().flat_map(HashMap::keys).copied().filter(|id| named.contains(id)).collect();
    if connectors.is_empty() {
        return Ok(());
    }
    let going: HashSet<&[u32]> = paths.iter().map(Vec::as_slice).collect();
    let mut freed: Vec<(Vec<u32>, u32, Arc<Sheet>)> = Vec::new();
    for parent in lists.keys() {
        for (place, shape) in list_at(doc, page, parent).into_iter().flat_map(ShapeList::iter).enumerate() {
            let mut next = freeze_refs_of(&shape.sheet, &NAMED_CELLS, |id| connectors.contains(&id));
            if !Arc::ptr_eq(&next, &shape.sheet) {
                next = freeze_refs(&next, &connectors);
            }
            let path = child(parent, place);
            if !Arc::ptr_eq(&next, &shape.sheet) && !going.contains(path.as_slice()) {
                freed.push((path, shape.id, next));
            }
        }
    }
    let written: Vec<u32> = freed.iter().map(|(_, id, _)| *id).collect();
    crate::draw::layers::refuse_locked(doc, page, &written)?;
    for (path, _, sheet) in freed {
        if let Some(shape) = shape_mut(doc, page, &path) {
            shape.sheet = sheet;
        }
    }
    Ok(())
}

/// The connectors among the shapes at `paths`, by the list each is in: the path of the group that holds it (empty for the page's own list), and for each connector its `ID` and path.
fn connectors_at(doc: &Document, page: u32, paths: &[Vec<u32>]) -> BTreeMap<Vec<u32>, HashMap<u32, Vec<u32>>> {
    let reader = Reader::new(doc);
    let mut lists: BTreeMap<Vec<u32>, HashMap<u32, Vec<u32>>> = BTreeMap::new();
    for path in paths {
        let at = ShapeRef { owner: Owner::Page(page), path: path.clone() };
        let (Some((_, parent)), Some(shape)) = (path.split_last(), doc.shape(&at)) else { continue };
        if reader.is_one_d(&SheetRef::Shape(at.clone())) {
            lists.entry(parent.to_vec()).or_default().insert(shape.id, path.clone());
        }
    }
    lists
}

/// The list of the shapes that the group at `parent` holds, the page's own for an empty path.
fn list_at<'a>(doc: &'a Document, page: u32, parent: &[u32]) -> Option<&'a ShapeList> {
    if parent.is_empty() {
        return doc.page(page).map(|p| &p.shapes);
    }
    doc.shape(&ShapeRef { owner: Owner::Page(page), path: parent.to_vec() }).map(|shape| &shape.children)
}

/// The path of the shape at `place` of the list at `parent`.
fn child(parent: &[u32], place: usize) -> Vec<u32> {
    let mut path = parent.to_vec();
    path.push(u32::try_from(place).unwrap_or(u32::MAX));
    path
}

/// Whether the text of a formula holds the call that the pin of a tied label makes, in any case.
fn calls_along(source: &str) -> bool {
    source.as_bytes().windows(ALONG.len()).any(|word| word.eq_ignore_ascii_case(ALONG))
}

/// What the formula of a pin takes of a point, `component` being `PNTX` or `PNTY`, and the number added to it. `None` for a formula of another form, or with no call along a path.
fn point_of<'a>(formula: &'a FormulaSlot, component: &str) -> Option<(&'a Expr, f64)> {
    let FormulaSlot::Local(formula) = formula else { return None };
    if formula.source.len() > MAX_FORMULA || !calls_along(&formula.source) {
        return None;
    }
    let (whole, added) = match formula.ast.as_ref().ok()? {
        Expr::Binary(BinaryOp::Add, whole, by) => (&**whole, literal(by)?),
        Expr::Binary(BinaryOp::Sub, whole, by) => (&**whole, -literal(by)?),
        whole => (whole, 0.0),
    };
    Some((only_argument(whole, component)?, added))
}

/// What the formula of a pin of a tied label of a draw.io file says. `None` for any other formula.
fn pin(formula: &FormulaSlot, component: &str) -> Option<Pin> {
    let (point, added) = point_of(formula, component)?;
    let (connector, share, left) = along_path(only_argument(point, "PAR")?)?;
    Some(Pin { connector, share, left, along: 0.0, added })
}

/// What the pins of the text of an arrow of an Excalidraw file say. Both take one point, `PAR(PNT(<x>,<y>))`, and each of `<x>` and `<y>` is its part of a point of the connector's path with a step
/// along the way of travel there: both name one connector, one place and one step.
fn arrow_pins(shape: &Shape) -> Option<(Pin, Pin)> {
    let (x, added_x) = point_of(&shape.sheet.cells.get("PinX")?.formula, "PNTX")?;
    let (y, added_y) = point_of(&shape.sheet.cells.get("PinY")?.formula, "PNTY")?;
    let Expr::Call(point) = only_argument(x, "PAR")? else { return None };
    if x != y || !point.qualifiers.is_empty() || !point.is("PNT") {
        return None;
    }
    let [Some(across), Some(up)] = point.args.as_slice() else { return None };
    let across = stepped(across, "PNTX", "COS")?;
    let ((connector, share, left), along) = (stepped(up, "PNTY", "SIN")? == across).then_some(across)?;
    let said = |added| Pin { connector, share, left, along, added };
    Some((said(added_x), said(added_y)))
}

/// What one coordinate of the point of an arrow's text says, `component` being its part of the point on the path and `turn` its part of the way of travel: the place on the path, and the step along.
fn stepped(coordinate: &Expr, component: &str, turn: &str) -> Option<((u32, f64, f64), f64)> {
    let Expr::Binary(BinaryOp::Add, on, along) = coordinate else { return None };
    let Expr::Binary(BinaryOp::Mul, step, way) = &**along else { return None };
    let place = along_path(only_argument(on, component)?)?;
    let Expr::Call(angle) = only_argument(way, turn)? else { return None };
    if !angle.qualifiers.is_empty() || !angle.is("ANGLEALONGPATH") {
        return None;
    }
    let [Some(Expr::Ref(path)), Some(share)] = angle.args.as_slice() else { return None };
    let turned = (path_owner(path)?, literal(share)?);
    let step = literal(step)?;
    (turned == (place.0, place.1)).then_some((place, step))
}

/// The connector, the share of its path and the distance to the left that `POINTALONGPATH(Sheet.<c>!Geometry1.Path,<t>,<d>)` names.
fn along_path(call: &Expr) -> Option<(u32, f64, f64)> {
    let Expr::Call(along) = call else { return None };
    if !along.qualifiers.is_empty() || !along.is("POINTALONGPATH") {
        return None;
    }
    let [Some(Expr::Ref(path)), Some(share), Some(left)] = along.args.as_slice() else { return None };
    let share = literal(share).filter(|share| (0.0..=1.0).contains(share))?;
    Some((path_owner(path)?, share, literal(left)?))
}

/// The one argument of the call of `name`, with no qualifier.
fn only_argument<'a>(expr: &'a Expr, name: &str) -> Option<&'a Expr> {
    let Expr::Call(call) = expr else { return None };
    if !call.qualifiers.is_empty() || !call.is(name) {
        return None;
    }
    let [Some(one)] = call.args.as_slice() else { return None };
    Some(one)
}

/// A number written as one, with its sign.
fn literal(expr: &Expr) -> Option<f64> {
    let n = match expr {
        Expr::Number(n) => n.quantity()?.stored,
        Expr::Unary(sign, inner) => {
            let Expr::Number(n) = &**inner else { return None };
            let n = n.quantity()?.stored;
            if *sign == UnaryOp::Minus { -n } else { n }
        }
        _ => return None,
    };
    n.is_finite().then_some(n)
}

/// The `ID` of the shape a reference `Sheet.<id>!Geometry1.Path` names.
fn path_owner(path: &CellRef) -> Option<u32> {
    let [Qualifier::Path(sheet)] = path.qualifiers.as_slice() else { return None };
    let [word, id] = sheet.as_slice() else { return None };
    let [section, field] = path.path.as_slice() else { return None };
    let named = |segment: &Segment, name: &str| segment.index.is_none() && segment.name.eq_ignore_ascii_case(name);
    if !named(word, "Sheet") || id.index.is_some() || !named(section, "Geometry1") || !named(field, "Path") {
        return None;
    }
    id.name.parse().ok()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/path_label/tests.rs"]
mod tests;
