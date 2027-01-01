//! What a part of a flowchart with lanes is to other programs, and the master that says so.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Master, Page, RawAttrs, Shape, ShapeList, Sheet, Value};

use super::cover::is_of_a_size;
use super::heading::{dress, is_titled, title_on};
use crate::draw::container::lists::Dir;
use crate::draw::container::swimlane::{Create, POOL_LANE_LABEL, PoolCreate, create, create_pool};
use crate::draw::container::ties::{IN_LIST, Ties};
use crate::stencil::swimlane::{
    BPMN_POOL_ROW, DIRECTION_ROW, FRAME, LANE, LANE_LABEL, LANES, PHASE, PHASE_LABEL, PHASES, POOL, ROLE_ROW, STENCIL_ROW,
};
use crate::stencil::{MASTER_SHAPE_ID, Units, length, renewed};

/// What the `BaseID` of each of these masters begins with: a series that no stencil of DiaCraft's has.
const BASE: &str = "{D1ACFDE8-0000-4000-8000-";

/// The stencil file that the parts of a pool name.
const POOL_FILE: &str = "bpmn_u.vssx";

/// The paper millimetres in an inch, and the length and thickness of a lane as the reference drops one (M5).
const MM: f64 = 25.4;
const LANE_SIZE: (f64, f64) = (197.3 / MM, 30.0 / MM);

/// What a part of a flowchart with lanes is to other programs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum Kind {
    Frame,
    LaneList,
    PhaseList,
    Lane,
    UprightLane,
    Phase,
    UprightPhase,
    PoolLane,
    /// The frame of a pool and its list, which other programs know by the names of a flowchart's and which hold other rows.
    PoolFrame,
    PoolList,
}

impl Kind {
    const ALL: [Kind; 10] = [
        Kind::Frame,
        Kind::LaneList,
        Kind::PhaseList,
        Kind::Lane,
        Kind::UprightLane,
        Kind::Phase,
        Kind::UprightPhase,
        Kind::PoolLane,
        Kind::PoolFrame,
        Kind::PoolList,
    ];

    /// The number of the kind in the `BaseID` of its master.
    pub(super) fn number(self) -> u16 {
        match self {
            Kind::Frame => 1,
            Kind::LaneList => 2,
            Kind::PhaseList => 3,
            Kind::Lane => 4,
            Kind::UprightLane => 5,
            Kind::Phase => 6,
            Kind::UprightPhase => 7,
            Kind::PoolLane => 8,
            Kind::PoolFrame => 9,
            Kind::PoolList => 10,
        }
    }

    /// The name by which other programs know the part.
    pub(super) fn name(self) -> &'static str {
        match self {
            Kind::Frame | Kind::PoolFrame => "CFF Container",
            Kind::LaneList | Kind::PoolList => "Swimlane List",
            Kind::PhaseList => "Phase List",
            Kind::Lane => "Swimlane",
            Kind::UprightLane => "Swimlane (vertical)",
            Kind::Phase => "Separator",
            Kind::UprightPhase => "Separator (vertical)",
            Kind::PoolLane => "Pool / Lane",
        }
    }

    /// Whether the master is one that a person is not offered: the frame's and the lists'.
    fn is_hidden(self) -> bool {
        matches!(self, Kind::Frame | Kind::PoolFrame | Kind::LaneList | Kind::PoolList | Kind::PhaseList)
    }

    /// The part as DiaCraft makes it in a drawing of `units`, alone: tied to no other shape, with no `UniqueID`, in the middle of its master's page, under the number the shape of a master has
    /// (the reference leaves out an instance of a master whose shapes are numbered from 1), with the member that says where its title is, for a part that has one.
    /// `None` when it cannot be made.
    pub(super) fn shape(self, units: Units) -> Option<Shape> {
        let mut doc = Document::new_blank();
        let page = doc.first_foreground_page()?.id;
        if units == Units::Metric {
            show_millimetres(&mut doc)?;
        }
        make_all(&mut doc, page, self)?;
        let made = doc.page(page)?;
        let place = kinds_on(made, &HashMap::new()).into_iter().find(|(kind, _)| *kind == self)?.1;
        let mut shape = Shape::clone(made.shapes.get(place)?);
        let title = if is_titled(&shape, None) { title_on(&doc, page, shape.id) } else { None };
        shape.id = MASTER_SHAPE_ID;
        shape.raw = RawAttrs::new();
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.remove_cell(&CellAddr::direct("Relationships"));
        for (pin, side) in [("PinX", "Width"), ("PinY", "Height")] {
            let side = sheet.cell(side)?.value.as_ref()?.number()?;
            sheet.cells.put(pin, length(side / 2.0));
        }
        if let Some(title) = title {
            dress(&mut shape, &title);
        }
        Some(shape)
    }

    /// The master of the kind, called `name`, under the `ID` `id`, with the shape `shape`.
    pub(super) fn master(self, id: u32, name: &str, shape: Shape) -> Master {
        let base = format!("{BASE}{:012X}}}", self.number());
        let mut raw = RawAttrs::new();
        raw.push("BaseID", &base);
        if self.is_hidden() {
            raw.push("Hidden", "1");
        }
        let side = |name: &str| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number).unwrap_or(1.0);
        let mut sheet = Sheet::default();
        for (name, value) in [("PageWidth", side("Width")), ("PageHeight", side("Height")), ("PageScale", 1.0), ("DrawingScale", 1.0)] {
            sheet.cells.put(name, length(value));
        }
        let name: Arc<str> = Arc::from(name);
        Master {
            id,
            name: Some(Arc::clone(&name)),
            name_u: Some(name),
            unique_id: Some(Arc::from(renewed(&base, 1))),
            pattern_flags: Some(0),
            sheet: Arc::new(sheet),
            shapes: ShapeList::from_vec(vec![Arc::new(shape)]),
            raw,
            ..Master::default()
        }
    }
}

/// The number of the kind the master is, when it is one of these: it says so in its `BaseID`, and holds one shape of a size that DiaCraft makes.
pub(super) fn number_of(master: &Master) -> Option<u16> {
    let base = master.raw.get("BaseID")?.trim().to_ascii_uppercase();
    let number = u16::from_str_radix(base.strip_prefix(BASE)?.strip_suffix('}')?, 16).ok()?;
    let known = Kind::ALL.iter().any(|kind| kind.number() == number);
    (known && master.shapes.len() == 1 && master.shapes.get(0).is_some_and(|shape| is_of_a_size(shape))).then_some(number)
}

/// The parts on the page that DiaCraft made, each with its kind and its place in the page's list: those that say what they are, in a row of their own or in one of the master that `ours` has for them. (A
/// program that saves a file leaves out what a part inherits.)
pub(super) fn kinds_on(page: &Page, ours: &HashMap<u32, &Shape>) -> Vec<(Kind, usize)> {
    let held = |shape: &Shape| shape.master.and_then(|id| ours.get(&id)).copied();
    let is_list = |shape: &Shape| matches!(said(shape, held(shape), ROLE_ROW).map(Value::text), Some(LANES | PHASES));
    // Whether the members of each list stand side by side, by its `ID`.
    let side_by_side: HashMap<u32, bool> =
        page.shapes.iter().filter(|shape| is_list(shape)).map(|list| (list.id, runs_across(list, held(list)))).collect();
    let stands = |shape: &Shape| {
        let lists = Ties::of_shape(shape).map(|ties| ties.ids(IN_LIST)).unwrap_or_default();
        lists.iter().find_map(|list| side_by_side.get(list)).copied()
    };
    let kind_of = |shape: &Shape| {
        let held = held(shape);
        Some(match said(shape, held, ROLE_ROW)?.text() {
            FRAME => Kind::Frame,
            POOL => Kind::PoolFrame,
            LANES if said(shape, held, STENCIL_ROW).map(Value::text) == Some(POOL_FILE) => Kind::PoolList,
            LANES => Kind::LaneList,
            PHASES => Kind::PhaseList,
            LANE if said(shape, held, BPMN_POOL_ROW).is_some() => Kind::PoolLane,
            // Lanes side by side are upright, and phases are across them.
            LANE if stands(shape) == Some(true) => Kind::UprightLane,
            LANE => Kind::Lane,
            PHASE if stands(shape) == Some(false) => Kind::UprightPhase,
            PHASE => Kind::Phase,
            _ => return None,
        })
    };
    page.shapes.iter().enumerate().filter(|(_, shape)| !shape.del).filter_map(|(at, shape)| Some((kind_of(shape)?, at))).collect()
}

/// Whether the members of the list `list`, an instance of `held` when that is given, stand side by side.
fn runs_across(list: &Shape, held: Option<&Shape>) -> bool {
    said(list, held, DIRECTION_ROW).and_then(Value::number) == Some(1.0)
}

/// The kind of the lanes of the list of lanes `list`, an instance of `held` when that is given, of a flowchart that is no pool.
pub(super) fn item_kind(list: &Shape, held: Option<&Shape>) -> Option<Kind> {
    said(list, held, DIRECTION_ROW)?;
    Some(if runs_across(list, held) { Kind::UprightLane } else { Kind::Lane })
}

/// What the `User` cell `name` of the shape says, an instance of `held` when that is given: its own cell, else its master's.
fn said<'a>(shape: &'a Shape, held: Option<&'a Shape>, name: &str) -> Option<&'a Value> {
    value(shape, name).or_else(|| held.and_then(|held| value(held, name)))
}

/// The shape's own `User` cell `name`.
pub(super) fn cell<'a>(shape: &'a Shape, name: &str) -> Option<&'a Cell> {
    let rows = &shape.sheet.sections.iter().find(|section| section.name.as_str() == "User")?.rows;
    rows.iter().find(|row| row.name.as_deref() == Some(name))?.cells.get("Value")
}

pub(super) fn value<'a>(shape: &'a Shape, name: &str) -> Option<&'a Value> {
    cell(shape, name)?.value.as_ref()
}

pub(super) fn text<'a>(shape: &'a Shape, name: &str) -> Option<&'a str> {
    value(shape, name).map(Value::text)
}

/// Makes the page of `doc` a metric one.
fn show_millimetres(doc: &mut Document) -> Option<()> {
    let page = Arc::make_mut(doc.pages.get_mut(0)?);
    let sheet = Arc::make_mut(&mut page.sheet);
    for name in ["PageScale", "DrawingScale"] {
        sheet.cells.put(name, length(1.0).with_unit("MM"));
    }
    Some(())
}

/// Makes the flowchart or the pool that a part of the kind `kind` is in: one lane, and for a flowchart one phase.
fn make_all(doc: &mut Document, page: u32, kind: Kind) -> Option<()> {
    let (length, thickness) = LANE_SIZE;
    if matches!(kind, Kind::PoolFrame | Kind::PoolList | Kind::PoolLane) {
        let pool =
            PoolCreate { left: 1.0, top: 9.0, width: length, height: thickness, inch: 1.0, name: "Pool", lane_label: POOL_LANE_LABEL, above: 0 };
        return create_pool(doc, page, pool).ok().map(|_| ());
    }
    let flowchart = Create {
        dir: if matches!(kind, Kind::UprightLane | Kind::UprightPhase) { Dir::Across } else { Dir::Down },
        lanes: 1,
        phases: 1,
        left: 1.0,
        top: 9.0,
        length,
        thickness,
        lane_label: LANE_LABEL,
        phase_label: PHASE_LABEL,
        lane_labels: &[],
        thicknesses: &[],
        margin: None,
        phase_band: None,
        above: 0,
    };
    create(doc, page, flowchart).ok().map(|_| ())
}
