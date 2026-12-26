//! The plumbing family: the stencil Drain, Waste and Vent Fittings (`dwv-fittings`, series 1080) in Maps and Floor Plans, Building Plan:
//! a pipe, the bends, the tees and wyes, the couplings and ends, a P-trap and a closet
//! flange, drawn to scale from their nominal size.
//!
//! A part is what its cells say: [`cells`] writes on each master the data, the measures ([`sizes`]) and the formulas that draw it, and a change of
//! its size, its branch, its side or its view is a change of a cell. [`bends`], [`tees`], [`wyes`], [`test_tee`], [`couplings`], [`ends`], [`trap`]
//! and [`flange`] give the figures, [`views`] what they look like from above or from an end, and [`path`] writes their cells. The sizes a listing
//! gives come from the same numbers.

mod bends;
mod cells;
mod couplings;
mod ends;
mod figure;
mod flange;
mod menu;
mod part;
mod path;
mod pipe;
mod sizes;
mod tees;
mod test_tee;
mod trap;
mod views;
mod wyes;

use diacraft_doc::Shape;

use crate::draw::plumbing::{FITTING_PART, PIPE_PART, STENCIL};
use crate::stencil::dress::{Dress, FieldDef, FieldKind, Role};
use crate::stencil::family::Family;
use crate::stencil::meta::{Catalog, Points, Size, Sizes};
use crate::stencil::{ActionRow, CharRow, Flag, MasterSpec, More, Outline, Point, StencilSpec, Units, names, tree};

use bends::{Bend, EIGHTH, QUARTER, SIXTEENTH, SIXTH, Turn};
use part::{Branches, Draws, Part};
use tees::{Meets, Tee};

/// What `$of` gives for the place of each part in [`PARTS`].
macro_rules! each_part {
    ($of:ident) => {
        [
            $of(0),
            $of(1),
            $of(2),
            $of(3),
            $of(4),
            $of(5),
            $of(6),
            $of(7),
            $of(8),
            $of(9),
            $of(10),
            $of(11),
            $of(12),
            $of(13),
            $of(14),
            $of(15),
            $of(16),
            $of(17),
            $of(18),
            $of(19),
        ]
    };
}

/// The series of the family's identities.
const SERIES: u16 = 1080;

/// The sizes of the US list, of which each master has a part: the finisher writes the master's own, in the words of its units.
const SIZE_LIST: &str = "1-1/4 in;1-1/2 in;2 in;3 in;4 in;6 in;8 in";
const MATERIALS: &str = "PVC;ABS;Cast iron;Copper";
const SERVICES: &str = "Drain;Waste;Vent";

/// The fill follows the material, and a text that is none of the list's is drawn as PVC; the line of a vent is dashed. Neither is guarded.
const FILL: &str = "IF(STRSAME(Prop.Material,\"ABS\",1),RGB(205,208,212),IF(STRSAME(Prop.Material,\"Cast iron\",1),RGB(225,222,216),\
                    IF(STRSAME(Prop.Material,\"Copper\",1),RGB(240,214,196),RGB(250,250,246))))";
const LINE: Flag = Flag::Formula("IF(STRSAME(Prop.Service,\"Vent\",1),2,1)");

/// The box a fitting's master has in the generic build, before its own figure takes its place.
const BOX: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);

/// A sanitary tee with one branch.
const SANITARY: Tee = Tee { reach: "A90", run: Some("BST"), lower: "A90", meets: Meets::Swept, double: false };

// ---- the Shape Data ----------------------------------------------------------------------------------------------------------------

const SIZE: FieldDef = FieldDef {
    row: "Size",
    label: "Size",
    kind: FieldKind::FixedList(SIZE_LIST),
    value: "3 in",
    prompt: "The nominal size of the part, by which it is drawn.",
};
const BRANCH: FieldDef = FieldDef {
    row: "Branch",
    label: "Branch size",
    kind: FieldKind::FixedList(SIZE_LIST),
    value: "3 in",
    prompt: "The nominal size of the branch. One above the size of the part is drawn at the size of the part.",
};
const SMALL: FieldDef = FieldDef {
    row: "Small",
    label: "Small end size",
    kind: FieldKind::FixedList(SIZE_LIST),
    value: "2 in",
    prompt: "The nominal size of the smaller end. One that is not below the size of the part is drawn as the next size below it.",
};
const MATERIAL: FieldDef = FieldDef {
    row: "Material",
    label: "Material",
    kind: FieldKind::VariableList(MATERIALS),
    value: "PVC",
    prompt: "What the part is made of. It sets the fill, and stands in the part's name.",
};
const SERVICE: FieldDef = FieldDef {
    row: "Service",
    label: "Service",
    kind: FieldKind::FixedList(SERVICES),
    value: "Drain",
    prompt: "What the part carries. The outline of a vent is dashed.",
};
const TYPE: FieldDef = FieldDef { row: "Type", label: "Type", kind: FieldKind::String, value: "", prompt: "What the part is called." };
const LENGTH: FieldDef = FieldDef {
    row: "Length",
    label: "Length",
    kind: FieldKind::Number,
    value: "0",
    prompt: "The length from face to face, without what goes into the sockets. The ends of the pipe set it.",
};
const PART: FieldDef = FieldDef {
    row: "Part",
    label: "Part",
    kind: FieldKind::String,
    value: "",
    prompt: "The part's name in a parts list, made of its size, type and material. Type another to replace it.",
};

static PIPE_DATA: [FieldDef; 6] = [SIZE, MATERIAL, SERVICE, TYPE, LENGTH, PART];
static FITTING_DATA: [FieldDef; 5] = [SIZE, MATERIAL, SERVICE, TYPE, PART];
static BRANCHED_DATA: [FieldDef; 6] = [SIZE, BRANCH, MATERIAL, SERVICE, TYPE, PART];
static REDUCER_DATA: [FieldDef; 6] = [SIZE, SMALL, MATERIAL, SERVICE, TYPE, PART];

// ---- the dresses -------------------------------------------------------------------------------------------------------------------

static CHARS: [CharRow; 1] = [CharRow { size_pt: 6.0, style: 0, color: None }];

/// The look of every part.
const LOOK: Dress = Dress {
    fill: Some(FILL),
    line_weight_pt: Some(0.75),
    line_pattern: Some(LINE),
    chars: &CHARS,
    // Neither placeable nor routable, as a Raised Bed is: no connector goes round a part, and AutoConnect joins none.
    obj_type: Some(4),
    no_rounding: true,
    role: Role::Pointless,
    ..Dress::NONE
};

/// A fitting's size follows its data, so it has no handle that changes it.
const FITTING_LOOK: Dress = Dress { user: &[("DiaCraftPart", FITTING_PART)], locks: &[("LockWidth", 1.0), ("LockHeight", 1.0)], ..LOOK };

static PIPE_DRESS: Dress = Dress { data: &PIPE_DATA, user: &[("DiaCraftPart", PIPE_PART)], ..LOOK };
static FITTING_DRESS: Dress = Dress { data: &FITTING_DATA, ..FITTING_LOOK };
static BRANCHED_DRESS: Dress = Dress { data: &BRANCHED_DATA, ..FITTING_LOOK };
static REDUCER_DRESS: Dress = Dress { data: &REDUCER_DATA, ..FITTING_LOOK };

static PIPE_MORE: More = More { dress: Some(&PIPE_DRESS), hidden: false, brings: &[] };
static FITTING_MORE: More = More { dress: Some(&FITTING_DRESS), hidden: false, brings: &[] };
static BRANCHED_MORE: More = More { dress: Some(&BRANCHED_DRESS), hidden: false, brings: &[] };
static REDUCER_MORE: More = More { dress: Some(&REDUCER_DRESS), hidden: false, brings: &[] };

// ---- the parts ---------------------------------------------------------------------------------------------------------------------

/// The parts, in the order of the stencil: their names, sizes, starting values and search words.
static PARTS: [Part; 20] = [
    Part { words: "pipe tube line stack run", draws: Draws::Pipe, ..part(1, "dwv-fittings.pipe", "Pipe", (0, 6)) },
    Part { words: "elbow ell 90 quarter bend", draws: bend(QUARTER, "A90", false), ..part(2, "dwv-fittings.quarter-bend", "1/4 Bend", (0, 6)) },
    Part {
        words: "elbow ell 90 long turn sweep",
        draws: bend(QUARTER, "ALS", false),
        ..part(3, "dwv-fittings.long-sweep-quarter-bend", "Long-Sweep 1/4 Bend", (1, 5))
    },
    Part {
        words: "elbow ell 90 vent short",
        start: 2,
        service: "Vent",
        draws: bend(QUARTER, "AV", true),
        ..part(4, "dwv-fittings.vent-quarter-bend", "Vent 1/4 Bend", (1, 3))
    },
    Part { words: "elbow ell 60 sixth bend", draws: bend(SIXTH, "A60", false), ..part(5, "dwv-fittings.sixth-bend", "1/6 Bend", (1, 4)) },
    Part { words: "elbow ell 45 eighth bend", draws: bend(EIGHTH, "A45", false), ..part(6, "dwv-fittings.eighth-bend", "1/8 Bend", (0, 6)) },
    Part {
        words: "elbow ell 22.5 sixteenth bend",
        draws: bend(SIXTEENTH, "A22", false),
        ..part(7, "dwv-fittings.sixteenth-bend", "1/16 Bend", (1, 6))
    },
    Part {
        words: "san tee santee ty t",
        branches: Branches::One,
        draws: Draws::Tee(SANITARY),
        ..part(8, "dwv-fittings.sanitary-tee", "Sanitary Tee", (0, 6))
    },
    Part {
        words: "cross double tee sanitary",
        branches: Branches::Two,
        draws: Draws::Tee(Tee { double: true, ..SANITARY }),
        ..part(9, "dwv-fittings.double-sanitary-tee", "Double Sanitary Tee", (1, 4))
    },
    Part {
        words: "tee vent t",
        start: 2,
        service: "Vent",
        branches: Branches::One,
        draws: Draws::Tee(Tee { reach: "AV", run: None, lower: "AV", meets: Meets::Square, double: false }),
        ..part(10, "dwv-fittings.vent-tee", "Vent Tee", (1, 4))
    },
    Part { words: "cleanout tee test clean out plug", draws: Draws::TestTee, ..part(11, "dwv-fittings.test-tee", "Test Tee", (1, 6)) },
    Part { words: "y branch 45", branches: Branches::One, draws: Draws::Wye, ..part(12, "dwv-fittings.wye", "Wye", (0, 6)) },
    Part { words: "y cross double branch", branches: Branches::Two, draws: Draws::Wye, ..part(13, "dwv-fittings.double-wye", "Double Wye", (1, 5)) },
    Part {
        words: "combo tee wye long turn y",
        branches: Branches::One,
        draws: Draws::Tee(Tee { reach: "ACO", run: Some("BCO"), lower: "CCO", meets: Meets::Long, double: false }),
        ..part(14, "dwv-fittings.combination-wye-eighth-bend", "Combination Wye and 1/8 Bend", (1, 6))
    },
    Part { words: "connector joint union socket", draws: Draws::Coupling, ..part(15, "dwv-fittings.coupling", "Coupling", (0, 6)) },
    Part {
        words: "increaser adapter bushing",
        branches: Branches::Small,
        draws: Draws::Reducer,
        ..part(16, "dwv-fittings.reducer", "Reducer", (1, 6))
    },
    Part { words: "clean out co plug access", draws: Draws::Cleanout, ..part(17, "dwv-fittings.cleanout", "Cleanout", (0, 6)) },
    Part { words: "end plug stop", draws: Draws::Cap, ..part(18, "dwv-fittings.cap", "Cap", (0, 6)) },
    Part { words: "trap sink bend seal", start: 1, service: "Waste", draws: Draws::PTrap, ..part(19, "dwv-fittings.p-trap", "P-Trap", (1, 4)) },
    Part {
        words: "toilet water closet wc flange ring",
        draws: Draws::ClosetFlange,
        ..part(20, "dwv-fittings.closet-flange", "Closet Flange", (3, 4))
    },
];

/// The ends of each part at its default size: the first ones are the part's own ([`Part::ends`]).
static PLACES: [[Point; 4]; 20] = each_part!(places);

static MASTERS: [MasterSpec; 20] = each_part!(master);
static MASTER_NAMES: [(&str, &str); 20] = each_part!(name);
static CATALOGS: [Catalog; 20] = each_part!(catalog);
static CATALOG: [((u16, u16), &Catalog); 20] = each_part!(known);

static STENCIL_NAMES: [(&str, &str); 1] = [(STENCIL, "Drain, Waste and Vent Fittings")];

static STENCILS: [StencilSpec; 1] =
    [StencilSpec::closed(STENCIL, names::in_table(&STENCIL_NAMES, STENCIL), &tree::BUILDING_PLAN, &MASTERS).quick(&[
        "dwv-fittings.pipe",
        "dwv-fittings.quarter-bend",
        "dwv-fittings.eighth-bend",
        "dwv-fittings.sanitary-tee",
        "dwv-fittings.wye",
        "dwv-fittings.p-trap",
    ])];

pub(in crate::stencil) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &STENCIL_NAMES,
    master_names: &MASTER_NAMES,
    series: &[(STENCIL, SERIES)],
    catalog: &CATALOG,
    keywords,
    finish: Some(finish),
    ..Family::EMPTY
};

/// Whether a drop of the one-dimensional master `spec` holds a solid fill: the pipe, a filled body between its ends.
pub(in crate::stencil) fn drops_filled(spec: &MasterSpec) -> bool {
    part_of(spec).is_some_and(Part::is_pipe)
}

/// The base of a part of the ordinal `at`: with no branch, for drains, and of 3 inches at the start.
const fn part(at: u16, id: &'static str, name: &'static str, (from, to): (usize, usize)) -> Part {
    Part { at, id, name, words: "", from, to, start: 3, service: "Drain", branches: Branches::None, draws: Draws::Pipe }
}

const fn bend(turn: Turn, reach: &'static str, vent: bool) -> Draws {
    Draws::Bend(Bend { turn, reach, vent })
}

/// The size of the part `ix` as it starts, in inches, with a pipe `length` long.
const fn size(ix: usize, length: f64) -> Size {
    let part = &PARTS[ix];
    let (width, height) = match &part.draws {
        Draws::Pipe => (length, sizes::inches("D", part.start)),
        Draws::Bend(bend) => bends::size(bend, part.start),
        Draws::Tee(tee) => tees::size(tee, part.start),
        Draws::Wye => wyes::size(matches!(part.branches, Branches::Two), part.start),
        Draws::TestTee => test_tee::size(part.start),
        Draws::Coupling => couplings::size(part.start),
        Draws::Reducer => couplings::reducer_size(part.start, couplings::SMALL_START),
        Draws::Cleanout => ends::cleanout_size(part.start),
        Draws::Cap => ends::cap_size(part.start),
        Draws::PTrap => trap::size(part.start),
        Draws::ClosetFlange => flange::size(part.start),
    };
    Size { width, height }
}

/// The ends of a part of two, twice over, as [`PLACES`] holds them.
const fn twice([outlet, inlet]: [Point; 2]) -> [Point; 4] {
    [outlet, inlet, outlet, inlet]
}

const fn places(ix: usize) -> [Point; 4] {
    let part = &PARTS[ix];
    match &part.draws {
        Draws::Pipe => twice(pipe::POINTS),
        Draws::Bend(bend) => twice(bends::places(bend, part.start)),
        Draws::Tee(tee) => tees::places(tee, part.start),
        Draws::Wye => wyes::places(matches!(part.branches, Branches::Two), part.start),
        Draws::TestTee => twice(test_tee::places(part.start)),
        Draws::Coupling | Draws::Reducer => twice(couplings::PLACES),
        Draws::Cleanout | Draws::Cap => [ends::PLACE; 4],
        Draws::PTrap => twice(trap::places(part.start)),
        Draws::ClosetFlange => [flange::PLACE; 4],
    }
}

const fn master(ix: usize) -> MasterSpec {
    let part = &PARTS[ix];
    let Size { width, height } = size(ix, pipe::US_LENGTH);
    MasterSpec {
        identity: (SERIES, part.at),
        id: part.id,
        name: part.name,
        width,
        height,
        // A fitting's own figure is written by the finisher, in place of its box.
        outline: if matches!(part.draws, Draws::Pipe) { pipe::OUTLINE } else { BOX },
        points: PLACES[ix].split_at(part.ends()).0,
        more: match (&part.draws, part.branches) {
            (Draws::Pipe, _) => &PIPE_MORE,
            (_, Branches::None) => &FITTING_MORE,
            (_, Branches::Small) => &REDUCER_MORE,
            _ => &BRANCHED_MORE,
        },
    }
}

const fn name(ix: usize) -> (&'static str, &'static str) {
    (PARTS[ix].id, PARTS[ix].name)
}

const fn catalog(ix: usize) -> Catalog {
    let part = &PARTS[ix];
    let data: &'static [FieldDef] = match (&part.draws, part.branches) {
        (Draws::Pipe, _) => &PIPE_DATA,
        (_, Branches::None) => &FITTING_DATA,
        (_, Branches::Small) => &REDUCER_DATA,
        _ => &BRANCHED_DATA,
    };
    // A part whose two sides are alike has nothing to swap, and one with a single end no next end to be joined by.
    let actions: &'static [ActionRow] = match (&part.draws, part.swaps()) {
        (Draws::Pipe, _) => &menu::PIPE,
        (_, true) => &menu::SIDED,
        (_, false) if part.ends() > 1 => &menu::EVEN,
        (_, false) => &menu::ENDED,
    };
    let layers: &'static [&'static str] =
        if matches!(part.draws, Draws::Pipe) { &["Plumbing", "Flow Segment"] } else { &["Plumbing", "Flow Fitting"] };
    // The US and the metric master each have an identity of their own, and the same lengths but for the pipe's.
    let sizes = Sizes::Variants { us: size(ix, pipe::US_LENGTH), metric: size(ix, pipe::METRIC_LENGTH) };
    #[expect(clippy::cast_possible_truncation, reason = "a part has one to four ends")]
    let points = Points::Observed(part.ends() as u16);
    Catalog { sizes, data, actions, layers, points, ..Catalog::NONE }
}

const fn known(ix: usize) -> ((u16, u16), &'static Catalog) {
    ((SERIES, PARTS[ix].at), &CATALOGS[ix])
}

/// The part the master `spec` is; `None` for a master of another family.
fn part_of(spec: &MasterSpec) -> Option<&'static Part> {
    PARTS.iter().find(|part| part.id == spec.id)
}

/// The search words of a master.
fn keywords(id: &str) -> &'static str {
    PARTS.iter().find(|part| part.id == id).map_or("", |part| part.words)
}

/// The finisher of the family.
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some(part) = part_of(spec) {
        cells::finish(part, units, shape);
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/drawn/family_plumbing/tests.rs"]
mod tests;
