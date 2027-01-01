//! The masters that keep their size on paper on a page to scale, beside the welding and the tolerance symbols: a symbol, a note or a block of a title, by stencil.
//!
//! A row says which form of a master keeps its size on paper: the metric one, the US one, or both. The two forms do not tell each other. **A master with one identity reads the metric
//! word on every page**. A stencil in which most masters change has its word on the row and names the others; one in which few change names those.

use super::super::{MasterScale, PageSides, StencilScale, UnitScale};
use super::{BASE, ON_PAPER, aids};

/// Nothing is said of the units: the master is built as one that no row holds.
const UNSAID: UnitScale = UnitScale::nothing_said();

/// The height alone is a length on paper, the width one in the drawing.
const HIGH_ON_PAPER: UnitScale = UnitScale { follows_page: PageSides::Height, ..ON_PAPER };

// ---- Stencils in which most masters change -------------------------------------------------------------------------------------------------------------

pub(super) const EE_ANALOG_DIGITAL_LOGIC: StencilScale = symbols(
    "ee-analog-digital-logic",
    ON_PAPER,
    ON_PAPER,
    &[
        metric_as_before("divider"),
        metric_as_before("function-generator"),
        metric_as_before("function-generator-2"),
        metric_as_before("function-potentiometer"),
        metric_as_before("generalized-integrator"),
        metric_as_before("integrator"),
        metric_as_before("inverter"),
        metric_as_before("multiplier"),
        metric_as_before("operational-amplifier"),
        metric_as_before("summing-amplifier"),
        metric_as_before("three-state-buffer"),
    ],
);

pub(super) const EE_COMPOSITE_ASSEMBLIES: StencilScale = symbols(
    "ee-composite-assemblies",
    ON_PAPER,
    ON_PAPER,
    &[
        metric_as_before("controlled-rectifier"),
        us_as_before("converter"),
        us_as_before("fire-extinguisher-double"),
        us_as_before("heat-source"),
        us_as_before("position-transmitter-dc-resistive"),
        us_as_before("proximity-sensor"),
        metric_as_before("rectifier"),
    ],
);

pub(super) const EE_FUNDAMENTAL_ITEMS_CLASSIC: StencilScale = symbols(
    "ee-fundamental-items-classic",
    ON_PAPER,
    ON_PAPER,
    &[
        us_as_before("accumulator"),
        neither("attenuator"),
        metric_as_before("battery"),
        us_as_before("bell"),
        us_as_before("chassis"),
        metric_as_before("circuit-breaker"),
        us_as_before("equipotentiality"),
        metric_as_before("explosive-squib"),
        us_as_before("ferrite-core"),
        us_as_before("fluorescent-lamp"),
        us_as_before("fuse"),
        neither("generic-component"),
        us_as_before("ground"),
        metric_as_before("half-inductor"),
        us_as_before("ideal-source"),
        metric_as_before("lamp"),
        us_as_before("lamp-2"),
        metric_as_before("magnet-core"),
        us_as_before("microphone"),
        metric_as_before("microphone-2"),
        metric_as_before("oscillator"),
        us_as_before("pickup-head"),
        neither("pulse"),
        us_as_before("saw-tooth"),
        neither("surge-protectors"),
        neither("surge-protectors-2"),
        metric_as_before("thermal-element"),
        us_as_before("thermocouple"),
        metric_as_before("transducer"),
        neither("transducer-2"),
    ],
);

pub(super) const EE_MAINTENANCE_SYMBOLS: StencilScale = symbols("ee-maintenance-symbols", ON_PAPER, ON_PAPER, &[]);

pub(super) const EE_MAPS_CHARTS: StencilScale =
    symbols("ee-maps-charts", ON_PAPER, UNSAID, &[us_on_paper("passive-relay"), metric_as_before("telegraph-equipment-qualifiers")]);

pub(super) const EE_ROTATING_MECHANICAL: StencilScale =
    symbols("ee-rotating-mechanical", ON_PAPER, UNSAID, &[us_on_paper("brush"), metric_as_before("rotation"), metric_as_before("synchro")]);

pub(super) const HOUSE_OF_QUALITY: StencilScale = symbols("house-of-quality", ON_PAPER, ON_PAPER, &[]);

// ---- Stencils in which few masters change --------------------------------------------------------------------------------------------------------------

pub(super) const ANNOTATIONS: StencilScale = StencilScale {
    masters: &[
        both("12pt-text"),
        both("15-ruled-column"),
        both("5-ruled-column"),
        both("6pt-text"),
        both("8pt-text"),
        metric_on_paper("ceiling"),
        metric_on_paper("datum"),
        both("drawing-scale"),
        both("info-line"),
        metric_on_paper("level"),
        both("north-arrow-1"),
        both("north-arrow-2"),
        both("north-arrow-3"),
        both("north-arrow-4"),
        both("north-arrow-5"),
        both("note-symbol"),
        both("reference-circle"),
        both("reference-hexagon"),
        both("reference-oval"),
        both("reference-rectangle"),
        both("reference-triangle"),
        both("revision-cloud"),
        both("scale-symbol"),
    ],
    ..aids("annotations")
};

/// The frame and the zones are page-sized, so they have no size of their own to keep.
pub(super) const TITLE_BLOCKS: StencilScale = StencilScale {
    masters: &[
        both("15-ruled-column"),
        both("5-ruled-column"),
        both("continuation-sheet-large"),
        both("continuation-sheet-small"),
        both("parts-list-block"),
        both("projection-symbol"),
        both("revisions-block"),
        both("si-symbol"),
        both("section-header"),
        both("title-block-large"),
        both("title-block-small"),
    ],
    ..aids("title-blocks")
};

/// Its four tubes have one identity, so their metric word holds on every page.
pub(super) const EE_SEMICONDUCTORS_CLASSIC: StencilScale = few(
    "ee-semiconductors-classic",
    &[
        metric_on_paper("backward-diode"),
        us_on_paper("breakdown-diode"),
        metric_on_paper("controlled-switch"),
        us_on_paper("darlington"),
        metric_on_paper("diac"),
        us_on_paper("junction"),
        us_on_paper("latch"),
        us_on_paper("transverse"),
        metric_on_paper("tube-diode"),
        metric_on_paper("tube-pentode"),
        metric_on_paper("tube-tetrode"),
        metric_on_paper("tube-triode"),
        metric_on_paper("tunnel-diode"),
        metric_on_paper("turn-off-triode"),
        us_on_paper("unijunction"),
    ],
);

pub(super) const FILL_PATTERNS_UNSCALED: StencilScale = few("fill-patterns-unscaled", &[both("pattern-help")]);

pub(super) const LINE_PATTERNS: StencilScale = few("line-patterns", &[both("pattern-help")]);

pub(super) const IDEF0: StencilScale = few("idef0", &[both("title-block")]);

/// Their US forms keep their size in the drawing.
pub(super) const EE_QUALIFYING_SYMBOLS_CLASSIC: StencilScale = few(
    "ee-qualifying-symbols-classic",
    &[
        metric_on_paper("2-phase-3-wire"),
        metric_on_paper("2-phase-4-wire"),
        metric_on_paper("3-phase-delta-1"),
        metric_on_paper("3-phase-delta-3"),
        metric_on_paper("3-phase-delta-4"),
        metric_on_paper("3-phase-t"),
        metric_on_paper("3-phase-v"),
        metric_on_paper("3-phase-zigzag"),
        metric_on_paper("6-phase-double-delta"),
        metric_on_paper("6-phase-fork"),
        metric_on_paper("6-phase-hexagonal"),
        metric_on_paper("coaxial-symbol"),
        metric_on_paper("electret"),
        metric_on_paper("negative-polarity"),
        metric_on_paper("neutral-symbol"),
        metric_on_paper("positive-polarity"),
        metric_on_paper("radiation"),
        metric_on_paper("special-connector"),
    ],
);

// ---- One side on paper, the other in the drawing -------------------------------------------------------------------------------------------------------

/// The distance across a bus is on paper, its length in the drawing.
pub(super) const EE_TRANSMISSION_PATHS: StencilScale = few("ee-transmission-paths", &[high("2-line-bus"), high("3-line-bus"), high("4-line-bus")]);

pub(super) const GANTT: StencilScale = few("gantt", &[high("title")]);

pub(super) const UML_ACTIVITY: StencilScale = few("uml-activity", &[high("note")]);

pub(super) const UML_CLASS: StencilScale = few("uml-class", &[high("note")]);

pub(super) const UML_COMPONENT: StencilScale = few("uml-component", &[high("note")]);

pub(super) const UML_DEPLOYMENT: StencilScale = few("uml-deployment", &[high("note")]);

pub(super) const UML_STATE: StencilScale = few("uml-state", &[high("note")]);

// ---- The forms of a row --------------------------------------------------------------------------------------------------------------------------------

/// A stencil whose masters are built with `metric` and `us`, but for those that `others` names.
const fn symbols(stencil: &'static str, metric: UnitScale, us: UnitScale, others: &'static [MasterScale]) -> StencilScale {
    StencilScale { stencil, metric, us, masters: others, ..BASE }
}

/// A stencil of which the masters that `named` says change, and no other.
const fn few(stencil: &'static str, named: &'static [MasterScale]) -> StencilScale {
    symbols(stencil, UNSAID, UNSAID, named)
}

/// A master whose two forms are as large on paper on every page.
const fn both(master: &'static str) -> MasterScale {
    MasterScale::of(master).metric(ON_PAPER).us(ON_PAPER)
}

/// A master whose metric form is as large on paper on every page.
const fn metric_on_paper(master: &'static str) -> MasterScale {
    MasterScale::of(master).metric(ON_PAPER)
}

/// A master whose US form is as large on paper on every page.
const fn us_on_paper(master: &'static str) -> MasterScale {
    MasterScale::of(master).us(ON_PAPER)
}

/// A master whose two forms keep their height on paper.
const fn high(master: &'static str) -> MasterScale {
    MasterScale::of(master).metric(HIGH_ON_PAPER).us(HIGH_ON_PAPER)
}

/// A master of a stencil whose others change: its metric form is built as if no row held it.
const fn metric_as_before(master: &'static str) -> MasterScale {
    MasterScale::of(master).metric(UNSAID)
}

/// A master of a stencil whose others change: its US form is built as if no row held it.
const fn us_as_before(master: &'static str) -> MasterScale {
    MasterScale::of(master).us(UNSAID)
}

/// A master of a stencil whose others change: neither form changes.
const fn neither(master: &'static str) -> MasterScale {
    MasterScale::of(master).metric(UNSAID).us(UNSAID)
}

// Sources.
