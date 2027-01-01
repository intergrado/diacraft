//! The Behavior dialog's Placement tab as cells: how a shape is laid out and routed round (`shape.behavior`, `shape.set_behavior`).
//!
//! Each box is a cell:
//! the placement behavior is `ObjType` 0, 1 or 4, Do not move during placement is flag 1 of `ShapeFixedCode` and Do not allow
//! other shapes to move this shape away on drop its flag 2, each with the other flags kept; then `ShapePermeablePlace`, `ShapePlowCode`,
//! `ShapePermeableX` and `ShapePermeableY`.
//!
//! A cell that reads what is asked is not written, a cell is written locally, and a call that writes nothing is no undo step. Setting a behavior
//! routes nothing (`docs/commands/connectors.md`, "What a route goes round"). Only a two-dimensional shape has
//! these choices: a connector, a line or a guide is refused in words.

pub mod double_click;

pub mod controls;

pub mod actions;

pub mod connector_tab;

pub mod interaction;

pub(super) mod behavior_tab;
mod placement;
mod plow;
mod point_use;

pub use placement::Placement;
pub use plow::Plow;
pub(crate) use point_use::PointUse;

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Owner, ShapeRef, ShapeType, SheetRef, Value};

use self::behavior_tab::{Field, Kind, Resize};
use self::double_click::ClickChoice;
use self::interaction::Interaction;
use super::nested::untie_size;
use super::obstacle::{self, HiddenLayers, NEITHER, PLACEABLE, ROUTABLE, flags_of, read_candidate};
use super::read::Reader;
use super::{Problem, scan, write_cells};

/// `ShapeFixedCode` flag 1: layout leaves the shape where it is.
const DO_NOT_MOVE: u8 = 1;

/// `ShapeFixedCode` flag 2: the shape stays put, and a shape that shoves may not land on it.
const NO_MOVE_ON_DROP: u8 = 2;

/// What a shape holds of the Placement tab's boxes, and whether a route goes round it now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Behavior {
    pub id: u32,
    pub placement: Placement,
    /// The flags of the effective `ObjType`.
    pub obj_type: u8,
    pub route_through_x: bool,
    pub route_through_y: bool,
    /// `ShapeFixedCode` flag 1.
    pub do_not_move: bool,
    /// `ShapeFixedCode` flag 2.
    pub no_move_on_drop: bool,
    /// `ShapePermeablePlace`.
    pub allow_on_top: bool,
    pub plow: Plow,
    /// Why a route does not go round the shape, or `None` when it is an obstacle now (a connector is glued to a shape that decides, and the layers, are counted).
    pub why_not: Option<&'static str>,
    /// What the shape reads of the Behavior tab's boxes (`draw/behavior/behavior_tab.rs`).
    pub tab: behavior_tab::Values,
    /// The boxes of the Behavior tab that fit the shape: the others are greyed.
    pub fits: Vec<Field>,
    /// Whether the Placement tab's boxes are the shape's: a two-dimensional shape.
    pub placement_fits: bool,
    /// Whether the shape is a group, which alone may be set to open in a window of its own.
    pub is_group: bool,
    /// What the Double-Click tab shows, `None` for a guide, which has no double click of its own.
    pub double_click: Option<ClickChoice>,
    /// What the Connector tab's lists read, `None` for a shape that is no connector.
    pub connector: Option<connector_tab::Values>,
    /// Whether the shape is a line or a box, `None` for a guide.
    pub interaction: Option<Interaction>,
    /// Why the shape keeps the way it is handled, `None` when it may be made over.
    pub interaction_blocked: Option<interaction::Blocked>,
}

/// What a call changes: each field that is set (`None` leaves the cell).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BehaviorChange {
    pub placement: Option<Placement>,
    pub route_through_x: Option<bool>,
    pub route_through_y: Option<bool>,
    pub do_not_move: Option<bool>,
    pub no_move_on_drop: Option<bool>,
    pub allow_on_top: Option<bool>,
    pub plow: Option<Plow>,
    /// The Behavior tab's boxes (`draw/behavior/behavior_tab.rs`).
    pub tab: behavior_tab::Change,
    /// The Double-Click tab's choice (`draw/behavior/double_click/click_choice.rs`).
    pub double_click: Option<ClickChoice>,
    /// The Connector tab's lists (`draw/behavior/connector_tab.rs`).
    pub connector: connector_tab::Change,
    /// The Interaction style: make each shape a line or a box.
    pub interaction: Option<Interaction>,
}

/// A cell and the number a write gives it.
type Write = (SheetRef, CellAddr, CellEdit);

impl BehaviorChange {
    /// Whether nothing is asked.
    pub fn is_empty(&self) -> bool {
        *self == BehaviorChange::default()
    }

    /// Whether any of the Placement tab's boxes is asked, which only a two-dimensional shape has.
    fn asks_placement(&self) -> bool {
        self.placement.is_some()
            || self.route_through_x.is_some()
            || self.route_through_y.is_some()
            || self.do_not_move.is_some()
            || self.no_move_on_drop.is_some()
            || self.allow_on_top.is_some()
            || self.plow.is_some()
    }
}

/// The Placement tab's values for the shapes `ids` of page `page`, in the order asked (each once), with whether each is an obstacle now. A shape that is not on the page is an error.
pub(crate) fn shape_behavior(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<Behavior>, Problem> {
    let wanted = scan::distinct(ids);
    let (_, found) = scan::named(doc, page, &wanted)?;
    let at: std::collections::HashMap<u32, ShapeRef> = found.into_iter().collect();
    let reader = Reader::new(doc);
    let glued = obstacle::glued_to(doc, page);
    let layers = HiddenLayers::of(doc, Owner::Page(page));
    Ok(wanted.iter().filter_map(|id| at.get(id).map(|at| describe(&reader, at, *id, &glued, &layers))).collect())
}

fn describe(reader: &Reader<'_>, at: &ShapeRef, id: u32, glued: &std::collections::HashSet<u32>, layers: &HiddenLayers) -> Behavior {
    let sheet = SheetRef::Shape(at.clone());
    let flags = flags_of(reader.number(&sheet, "ObjType"));
    let flag = |name: &str| reader.number(&sheet, name) != 0.0;
    let kind = behavior_tab::kind_of(reader, at);
    let why_not = match read_candidate(reader, at, layers) {
        Err(why) => Some(why.words()),
        Ok(facts) => facts.check(glued.contains(&id)).err().map(obstacle::NotObstacle::words),
    };
    Behavior {
        id,
        placement: Placement::of_flags(flags),
        obj_type: flags,
        route_through_x: flag("ShapePermeableX"),
        route_through_y: flag("ShapePermeableY"),
        do_not_move: flags_of(reader.number(&sheet, "ShapeFixedCode")) & DO_NOT_MOVE != 0,
        no_move_on_drop: flags_of(reader.number(&sheet, "ShapeFixedCode")) & NO_MOVE_ON_DROP != 0,
        allow_on_top: flag("ShapePermeablePlace"),
        plow: Plow::from_code(reader.number(&sheet, "ShapePlowCode")),
        why_not,
        tab: behavior_tab::read(reader, at),
        fits: Field::ALL.into_iter().filter(|field| field.fits(kind)).collect(),
        placement_fits: matches!(kind, Kind::Box | Kind::Group),
        is_group: is_group_shape(reader, at),
        double_click: (kind != Kind::Guide).then(|| ClickChoice::read(reader.resolver(), &sheet)),
        connector: connector_tab::read(reader, at),
        interaction: (kind != Kind::Guide).then(|| interaction::of(reader, at)),
        interaction_blocked: (kind != Kind::Guide).then(|| interaction::Blocked::of(reader, at)).flatten(),
    }
}

fn number_write(sheet: &SheetRef, name: &str, value: u8) -> Write {
    (sheet.clone(), CellAddr::direct(name), CellEdit::Value(Value::from_text(&value.to_string())))
}

/// The `ObjType` flags `held` with the placement `placement` says: the flags 1, 2 and 4 are what the choice writes (0, 1 or 4), and **every other flag is kept**, a group's 8 among them
/// (values add up).
const fn with_placement(held: u8, placement: Placement) -> u8 {
    (held & !(PLACEABLE | ROUTABLE | NEITHER)) | placement.flags()
}

/// The flags `held` with `flag` set or cleared, the others kept (`ShapeFixedCode` holds flags that are not one box's).
const fn with_flag(held: u8, flag: u8, on: bool) -> u8 {
    if on { held | flag } else { held & !flag }
}

/// The writes that bring the cells of one shape to what `change` asks, leaving out each that reads it already.
fn plan(reader: &Reader<'_>, sheet: &SheetRef, change: &BehaviorChange, writes: &mut Vec<Write>) {
    if let Some(placement) = change.placement {
        let held = flags_of(reader.number(sheet, "ObjType"));
        let next = with_placement(held, placement);
        if next != held {
            writes.push(number_write(sheet, "ObjType", next));
        }
    }
    for (name, wanted) in
        [("ShapePermeableX", change.route_through_x), ("ShapePermeableY", change.route_through_y), ("ShapePermeablePlace", change.allow_on_top)]
    {
        if let Some(on) = wanted
            && (reader.number(sheet, name) != 0.0) != on
        {
            writes.push(number_write(sheet, name, u8::from(on)));
        }
    }
    let held = flags_of(reader.number(sheet, "ShapeFixedCode"));
    let next = [(DO_NOT_MOVE, change.do_not_move), (NO_MOVE_ON_DROP, change.no_move_on_drop)]
        .into_iter()
        .fold(held, |code, (flag, wanted)| wanted.map_or(code, |on| with_flag(code, flag, on)));
    if next != held {
        writes.push(number_write(sheet, "ShapeFixedCode", next));
    }
    if let Some(plow) = change.plow
        && Plow::from_code(reader.number(sheet, "ShapePlowCode")) != plow
    {
        writes.push(number_write(sheet, "ShapePlowCode", plow.code()));
    }
}

/// Why shape `id` has no placement behavior, if it has none: a connector or a line, or a guide.
fn refusal(doc: &Document, reader: &Reader<'_>, id: u32, at: &ShapeRef) -> Option<Problem> {
    if doc.shape(at).is_some_and(|shape| shape.kind == ShapeType::Guide) {
        return Some(Problem::bad(format!("shape {id} is a guide: it is an aid and no shape a route goes round")));
    }
    reader.is_one_d(&SheetRef::Shape(at.clone())).then(|| {
        Problem::bad(format!(
            "shape {id} is a connector or a line: it has no placement behavior (connector.reroute and connector.style set how it is routed)"
        ))
    })
}

/// Why a box of the Behavior tab cannot be asked of the shape `id`, if one cannot: a box that does not fit it, or it is a guide.
fn tab_refusal(reader: &Reader<'_>, id: u32, at: &ShapeRef, change: &BehaviorChange) -> Option<Problem> {
    let kind = behavior_tab::kind_of(reader, at);
    change.tab.fields().find(|field| !field.fits(kind)).map(|field| behavior_tab::refuse(id, kind, field))
}

/// Whether the shape at `at` is a group, one that is a line too.
fn is_group_shape(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    reader.doc().shape(at).is_some_and(|shape| shape.kind == ShapeType::Group)
}

/// Why the double click of shape `id` cannot be set to `wanted`, if it cannot: a guide, a group window on a shape that is no group, or a cell that `GUARD` keeps.
fn double_click_refusal(reader: &Reader<'_>, id: u32, at: &ShapeRef, wanted: &ClickChoice) -> Option<Problem> {
    if behavior_tab::kind_of(reader, at) == Kind::Guide {
        return Some(Problem::bad(format!("shape {id} is a guide: it is an aid, and it has no double click of its own")));
    }
    let now = ClickChoice::read(reader.resolver(), &SheetRef::Shape(at.clone()));
    if *wanted == ClickChoice::GroupWindow && now != *wanted && !is_group_shape(reader, at) {
        return Some(Problem::bad(format!("shape {id} is no group: only a group opens in a window of its own")));
    }
    let found = reader.resolver().resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct("EventDblClick"));
    found
        .and_then(|f| f.formula.cell)
        .is_some_and(Cell::is_guarded)
        .then(|| Problem::failed(format!("the double click of shape {id} is protected by GUARD, so it cannot be changed")))
}

/// The write that makes the double click of `sheet` `wanted`, unless it is that already: the call of the choice, or for nothing the value 0 and no formula.
fn plan_double_click(reader: &Reader<'_>, sheet: &SheetRef, wanted: &ClickChoice, writes: &mut Vec<Write>) {
    if ClickChoice::read(reader.resolver(), sheet) == *wanted {
        return;
    }
    let edit = match wanted.formula() {
        Some(formula) => CellEdit::Formula { formula: Arc::new(diacraft_formula::parse(&formula)), value: Some(Value::from_text("0")) },
        None => CellEdit::Value(Value::from_text("0")),
    };
    writes.push((sheet.clone(), CellAddr::direct("EventDblClick"), edit));
}

/// Why the call cannot be made of the shape `id`, if it asks something that does not fit it.
fn refuse_what_does_not_fit(doc: &Document, reader: &Reader<'_>, (id, at): (u32, &ShapeRef), change: &BehaviorChange) -> Result<(), Problem> {
    let mut problem = tab_refusal(reader, id, at, change);
    if problem.is_none() && change.asks_placement() {
        problem = refusal(doc, reader, id, at);
    }
    if problem.is_none()
        && let Some(wanted) = &change.double_click
    {
        problem = double_click_refusal(reader, id, at, wanted);
    }
    if problem.is_none()
        && let Some(wanted) = change.interaction
    {
        problem = interaction::refusal(reader, id, at, wanted);
    }
    problem.map_or(Ok(()), Err)
}

/// Adds to `writes` and `connectors` what brings the shape `id` to what `change` asks.
fn plan_shape(
    reader: &Reader<'_>,
    (id, at): (u32, &ShapeRef),
    change: &BehaviorChange,
    writes: &mut Vec<Write>,
    connectors: &mut connector_tab::Jobs,
) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(at.clone());
    plan(reader, &sheet, change, writes);
    behavior_tab::plan(reader, at, &change.tab, writes);
    if let Some(wanted) = &change.double_click {
        plan_double_click(reader, &sheet, wanted, writes);
    }
    if change.connector != connector_tab::Change::default() {
        let now = connector_tab::read(reader, at).ok_or_else(|| Problem::bad(format!("shape {id} is not a connector")))?;
        connectors.add(id, &now, &change.connector).map_err(Problem::bad)?;
    }
    Ok(())
}

/// Sets the Placement tab's boxes of the shapes `ids` of page `page`, written locally, each only where it differs from what the shape reads, and routes nothing.
/// Choosing Reposition only also writes numbers over the size ties of a member of a group, which would else grow with it.
/// → how many shapes were written. A shape that is not on the page, a connector, a line or a guide is an error and nothing changes (all or nothing).
pub fn set_behavior(doc: &mut Document, page: u32, ids: &[u32], change: &BehaviorChange) -> Result<usize, Problem> {
    let (_, found) = scan::named(doc, page, ids)?;
    let mut writes: Vec<Write> = Vec::new();
    // Each shape with whether a cell of it is written.
    let mut shapes: Vec<(ShapeRef, bool)> = Vec::new();
    let mut connectors = connector_tab::Jobs::default();
    {
        let reader = Reader::new(doc);
        for (id, at) in &found {
            refuse_what_does_not_fit(doc, &reader, (*id, at), change)?;
            let before = writes.len();
            plan_shape(&reader, (*id, at), change, &mut writes, &mut connectors)?;
            shapes.push((at.clone(), writes.len() > before));
        }
    }
    if !writes.is_empty() {
        write_cells(doc, writes)?;
    }
    if change.tab.in_group == Some(Resize::Reposition) {
        for (at, written) in &mut shapes {
            *written |= untie_size(doc, at)?;
        }
    }
    let mut others = connectors.apply(doc, page, &change.connector)?;
    if let Some(wanted) = change.interaction {
        others.extend(interaction::apply(doc, page, &found, wanted)?);
    }
    Ok(shapes.iter().zip(&found).filter(|((_, written), (id, _))| *written || others.contains(id)).count())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/draw/behavior/tests.rs"]
mod tests;
