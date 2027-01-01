//! The masters whose words stand elsewhere than their tables put them, so that they stay whole, clear of the lines of the figure, and inside the part or
//! beside it. Where a spec gives the pin of a block and not its local pin, the local pin is chosen so that the words stand beside the figure.

use super::{Block, Of, Place, Side};

/// Words that hang from the line of a figure along its middle, under it.
const UNDER_LINE: Option<Block> = block((0.5, 0.5), Side::Share(1.0), Side::Inches(0.25), (0.5, 1.0), 0.0);

/// Words that stand on the line of a figure along its middle, over it.
const OVER_LINE: Option<Block> = block((0.5, 0.5), Side::Share(1.0), Side::Inches(0.1), (0.5, 0.0), 0.0);

/// Words that stand on the level line of the mark of a height, clear of it.
const STANDS_ON_LINE: Option<Block> = block((0.5, 0.43), Side::Inches(0.6), Side::Inches(0.14), (0.5, 0.0), 0.0);

/// Words in the tab at the upper left of a frame, a tab that stands in from the corner or one that starts at the edge.
const IN_TAB: Option<Block> = block((0.05, 0.938), Side::Share(0.37), Side::Share(0.116), (0.0, 0.5), 0.0);
const IN_EDGE_TAB: Option<Block> = block((0.004, 0.938), Side::Share(0.336), Side::Share(0.116), (0.0, 0.5), 0.0);

/// Words whose top left corner is the middle of the line: under and right of a slant that falls to the left.
const LOWER_RIGHT: Option<Block> = block((0.5, 0.5), Side::Inches(0.6), Side::Inches(0.25), (0.0, 1.0), 0.0);

/// Words whose left edge is just past the end of a leader that stops at 0.7 of the width, so that longer words run away from it.
const PAST_THE_LEADER: Option<Block> = block((0.72, 0.5), Side::Share(0.3), Side::Share(1.0), (0.0, 0.5), 0.0);

/// Words turned upright in a tall box.
const UPRIGHT: Option<Block> = block((0.5, 0.5), Side::Across(1.0), Side::Across(1.0), (0.5, 0.5), 90.0);

/// A ground of the colour of the fill of the shape that holds a number, so that the white number is whole where it is wider than the figure. The
/// shape's own cell carries the fill that a theme or a person gives it: a colour stays itself when 1 is added to it, and a number of the colour table
/// becomes the number that names that colour here. A shape with no fill of its own reads the white of the root style.
const FILLED: Option<&str> = Some("FillForegnd+1");

/// The rows, in the order of the master ids.
pub(super) static PLACES: &[Place] = &[
    grows(every("annotations.ceiling", at((0.5, 1.678), Side::Share(1.375), Side::Share(1.355)))),
    grows(Place { margins_pt: Some([0.0; 4]), align: Some((1, 2)), ..every("annotations.level", STANDS_ON_LINE) }),
    // The two values of a reference callout stand in its bubble, one over the divider and one under it, level.
    drawn("annotations.reference-callout-1", (0.0, 0.0), (0.5, 0.5), (0.2, 0.27)),
    grows(every("banners.signature-block", at((0.5, 0.25), Side::Share(1.0), Side::Share(0.5)))),
    grows(every("charting.column-header", block((0.249, 0.5), Side::Share(1.581), Side::Share(0.685), (0.5, 0.5), -63.4))),
    Place { master: "charting.feature-comparison", of: Of::Said("Product"), margins_pt: Some([1.0, 1.0, 0.0, 0.0]), ..Place::NONE },
    // The value of a graph scale stands level beside its top tick.
    Place { level: true, margins_pt: None, ..drawn("charting.graph-scale", (1.0, 0.0), (-0.3, 0.5), (0.15, 0.15)) },
    // The front face of the bar is too narrow for the word at its size: it stands under the bar.
    grows(said("charting.horizontal-text-3-d-bar", "Text", block((0.5, -0.02), Side::Share(1.0), Side::Inches(0.2), (0.5, 1.0), 0.0))),
    grows(every("charting.x-axis", UNDER_LINE)),
    // Under the tick, which the margin keeps clear.
    grows(Place { align: Some((1, 0)), ..every("charting.x-axis-label", block((0.5, 0.8), Side::Inches(0.6), Side::Share(1.0), (0.5, 1.0), 0.0)) }),
    grows(Place { master: "charting.x-y-z-axis", of: Of::Said("Y-Axis"), block: UPRIGHT, ..Place::NONE }),
    grows(every("charting.y-axis", UNDER_LINE)),
    // Left of the tick, level with it, ending at the margin before the tick's end.
    grows(Place { align: Some((2, 1)), ..every("charting.y-axis-label", block((0.8, 0.5), Side::Inches(0.6), Side::Share(1.0), (1.0, 0.5), 0.0)) }),
    grows(Place { margins_pt: Some([3.0, 0.0, 3.0, 0.0]), level: true, ..every("charting.z-axis", LOWER_RIGHT) }),
    grows(one_line("charting.z-axis-label", Of::Every, 0.6)),
    grows(Place { narrow: Some(0.75), ..one_line("com-ole.com-object", Of::Said("ObjectName"), 1.1) }),
    beside("com-ole.interface", (1.0, 0.5)),
    grows(said("com-ole.object-model", "Collection", at((0.5, 0.87), Side::Inches(1.0), Side::Share(0.26)))),
    grows(Place { level: true, past_end: true, ..every("crime-scene-indoor.callout", at((1.0, 0.0), Side::Inches(1.0), Side::Inches(0.1111))) }),
    grows(every("crime-scene-indoor.title-block", at((0.5, 0.1667), Side::Share(1.0), Side::Share(0.3333)))),
    grows(Place {
        level: true,
        past_end: true,
        align: Some((0, 1)),
        ..every("crime-scene-outdoor.callout", at((1.0, 0.0), Side::Inches(1.0), Side::Inches(0.1111)))
    }),
    grows(every("crime-scene-outdoor.title-block", at((0.5, 0.1667), Side::Share(1.0), Side::Share(0.3333)))),
    drawn("drawing-tools.right-triangle-angle-hypotenuse", (0.387, 0.0), (0.5, -0.1), (0.12, 0.13)),
    drawn("drawing-tools.sector-numeric", (0.22, 0.0), (0.5, -0.5), (0.15, 0.13)),
    // The letter of the generic component stands over its box, which is too low to hold it.
    grows(said("ee-fundamental-items-classic.generic-component", "Z", block((0.5, 0.62), Side::Share(1.0), Side::Inches(0.1), (0.5, 0.0), 0.0))),
    beside("ee-fundamental-items.buzzer", (0.5, 0.0)),
    beside("ee-fundamental-items.thermopile", (0.5, 0.0)),
    Place { master: "ee-ic-components.analog-switch-4", of: Of::Said("S1 S4"), says: Some("S1\nS4"), ..Place::NONE },
    every("ee-ic-components.horizontal-extension", OVER_LINE),
    one_line("ee-ic-components.mux-8", Of::Said("ENB"), 0.2),
    every("ee-ic-components.vertical-extension", OVER_LINE),
    beside("ee-transmission-paths.cable-group", (0.5, 0.0)),
    beside("ee-transmission-paths.lead-group", (0.5, 0.0)),
    // Along the shaft of the arrow, ending before its head: longer words run away towards the tail.
    grows(every("ee-transmission-paths.straight-bus", block((0.72, 0.5), Side::Share(0.66), Side::Share(0.44), (1.0, 0.5), 0.0))),
    // The word of a data store stands in the middle of its body, clear of the two curves.
    grows(every("enterprise-application.datastore", block((0.5, 0.4), Side::Share(1.0), Side::Share(0.36), (0.5, 0.5), 0.0))),
    every("house-of-quality.columns-slanted", at((0.1667, 0.5), Side::Share(0.2), Side::Share(1.0))),
    every("house-of-quality.row-labels", at((0.5, 0.9167), Side::Share(1.0), Side::Share(0.1667))),
    // The number of the boiler stands in the room above its coils; longer words grow upwards.
    grows(Place {
        align: Some((1, 2)),
        ..every("hvac-controls-equipment.boiler", block((0.5, 0.57), Side::Share(1.0), Side::Share(0.41), (0.5, 0.0), 0.0))
    }),
    words_under("hvac-controls-equipment.chiller", 0.02, 0.25),
    words_under("hvac-controls-equipment.converter", 0.04, 0.25),
    words_under("hvac-controls-equipment.cooling-tower", 0.02, 0.25),
    words_under("hvac-controls-equipment.equipment", 0.02, 0.25),
    // Under the tick that crosses the wire, which ends at 0.2 of the height: words as wide as the wire, so that they run downwards.
    Place { align: Some((1, 0)), ..every("hvac-controls.wire-note", block((0.5, 0.18), Side::Share(1.0), Side::Inches(0.25), (0.5, 1.0), 0.0)) },
    words_under("irrigation.backflow-preventer", 0.04, 0.16),
    grows(every("irrigation.controller", block((0.05, 0.82), Side::Share(0.24), Side::Share(0.3), (0.0, 0.5), 0.0))),
    every("irrigation.valve-key-symbol", at((0.5, 0.75), Side::Share(1.0), Side::Share(0.5))),
    words_under("irrigation.water-meter", 0.04, 0.16),
    narrower("marketing.adoption-process", "Innovators", 0.0),
    quadrant("Diversification"),
    quadrant("Market Development"),
    quadrant("Market Penetration"),
    quadrant("Product Development"),
    // The words of a divided box stand in the upper half of its front, over the divider.
    grows(said("marketing.divided-3-d-box", "Text", at((0.5, 0.75), Side::Share(1.0), Side::Share(0.45)))),
    mix_label("Product", (0.5, 0.92), (0.45, 0.15), None),
    mix_label("Promotion", (0.92, 0.5), (0.15, 0.45), Some(0.75)),
    mix_label("Price", (0.5, 0.08), (0.45, 0.15), None),
    mix_label("Distribution", (0.08, 0.5), (0.15, 0.45), Some(0.62)),
    narrower("marketing.plc", "Introductory Stage", 1.0),
    grows(one_line("marketing.position-map", Of::Said("High"), 0.42)),
    grows(one_line("marketing.position-map", Of::Said("Low"), 0.42)),
    every("me-gdt.basic-frame", at((0.417, 0.5), Side::Share(0.5), Side::Share(1.0))),
    every("me-gdt.datum-new", at((0.5, 0.75), Side::Share(1.0), Side::Share(0.5))),
    every("me-gdt.datum-targets", at((0.0, 0.0), Side::Inches(0.32), Side::Inches(0.25))),
    every("me-gdt.material-condition", at((0.5, 0.5), Side::Inches(0.25), Side::Share(1.0))),
    every("me-gdt.simple-frame", at((0.611, 0.5), Side::Share(0.778), Side::Share(1.0))),
    grows(Place {
        margins_pt: Some([0.0; 4]),
        align: Some((2, 1)),
        ..every("metro-shapes.stop-callout", block((0.0, 0.5), Side::Inches(0.6), Side::Share(1.0), (1.0, 0.5), 0.0))
    }),
    // The word over the box of the legend of the drawn network.
    grows(said("network-3d.legend", "Legend", block((0.5, 1.02), Side::Share(1.0), Side::Inches(0.2), (0.5, 0.0), 0.0))),
    grows(every("orgchart-raised.team-frame", IN_TAB)),
    grows(every("orgchart-round.team-frame", IN_TAB)),
    grows(every("orgchart-shaded.team-frame", IN_TAB)),
    grows(every("orgchart-side-bar.team-frame", IN_TAB)),
    grows(every("orgchart-spacious.team-frame", IN_TAB)),
    grows(every("orgchart-split.team-frame", IN_EDGE_TAB)),
    grows(every("orgchart-stack.team-frame", IN_EDGE_TAB)),
    grows(every("orgchart-tab.team-frame", IN_EDGE_TAB)),
    grows(every("orgchart-underline.team-frame", IN_EDGE_TAB)),
    grows(every("orgchart.team-frame", IN_TAB)),
    numbered("pin-marking.arrow-11"),
    numbered("pin-marking.arrow-7"),
    numbered("pin-marking.arrow-8"),
    numbered("pin-marking.flag"),
    in_outline("pin-marking.pin-2", 11.0, 0.65),
    numbered("pin-marking.pin-5"),
    numbered("pin-marking.pin-6"),
    in_outline("pin-marking.rounded-triangle-2", 7.0, 0.28),
    in_outline("pin-marking.star-2", 5.0, 0.42),
    numbered("pin-marking.star-4"),
    numbered("pin-marking.tick"),
    in_outline("pin-marking.triangle-2", 8.0, 0.27),
    grows(every("planting-classic.plant-callout", PAST_THE_LEADER)),
    grows(every("planting.plant-callout", PAST_THE_LEADER)),
    Place { master: "road-shapes.thin-road", align: Some((0, 0)), margins_pt: Some([0.0, 4.0, 4.0, 2.0]), ..Place::NONE },
    // The word stands in the middle of the box, under the loop that leaves its corner.
    beside("transportation-shapes.city-town-dot", (1.0, 0.5)),
    grows(every("transportation-shapes.one-way", at((0.5, -0.5), Side::Share(1.0), Side::Share(1.0)))),
    narrower("ui-dialogs.bottom-tab-item", "Text", 2.0),
    narrower("ui-dialogs.upper-tab-item", "Text", 2.0),
    beside("uml-database.attribute", (0.0, 0.5)),
    beside("uml-database.primary-key-attribute", (0.0, 0.5)),
    grows(every("warehouse-shipping.container-ramp", at((0.45, 0.5), Side::Share(0.1), Side::Share(1.0)))),
    grows(one_line("wireframe-web-navigation.pagination-2", Of::Field, 0.45)),
    grows(one_line("wireframe-web-text-and-annotations.tag-cloud", Of::Said("Software"), 0.9)),
];

const fn block(pin: (f64, f64), width: Side, height: Side, local: (f64, f64), degrees: f64) -> Option<Block> {
    Some(Block { pin, width, height, local, degrees })
}

/// A block that keeps the local pin in its middle.
const fn at(pin: (f64, f64), width: Side, height: Side) -> Option<Block> {
    block(pin, width, height, (0.5, 0.5), 0.0)
}

/// Words on one line of a block `inches` wide, in the middle of the box: wider than the box where its side is shorter than they are.
const fn one_line(master: &'static str, of: Of, inches: f64) -> Place {
    Place { master, of, block: at((0.5, 0.5), Side::Inches(inches), Side::Share(1.0)), ..Place::NONE }
}

/// A row whose words a person writes: longer words widen its block.
const fn grows(place: Place) -> Place {
    Place { grows: true, ..place }
}

const fn every(master: &'static str, block: Option<Block>) -> Place {
    Place { master, block, ..Place::NONE }
}

const fn said(master: &'static str, words: &'static str, block: Option<Block>) -> Place {
    Place { master, of: Of::Said(words), block, ..Place::NONE }
}

const fn beside(master: &'static str, local: (f64, f64)) -> Place {
    Place { master, local: Some(local), ..Place::NONE }
}

/// The words of a line that its drawing sets clear of it: a block `size` inches (width, height) for the master's own words, which longer ones widen, its local pin at `local`
/// standing at the shares `pin` of the box, with no margins.
const fn drawn(master: &'static str, pin: (f64, f64), local: (f64, f64), size: (f64, f64)) -> Place {
    grows(Place { master, block: block(pin, Side::Inches(size.0), Side::Inches(size.1), local, 0.0), margins_pt: Some([0.0; 4]), ..Place::NONE })
}

const fn numbered(master: &'static str) -> Place {
    Place { master, of: Of::Number, ground: FILLED, ..Place::NONE }
}

/// The number of a marker drawn in outlines: letters small enough to stand between the lines, at `height` of the marker's height, with no ground.
const fn in_outline(master: &'static str, size_pt: f64, height: f64) -> Place {
    Place { master, of: Of::Number, block: at((0.5, height), Side::Share(1.0), Side::Share(0.3)), size_pt: Some(size_pt), ..Place::NONE }
}

/// Words that hang under the figure, `gap` of its height clear of it, in a block `inches` high, which longer words widen.
const fn words_under(master: &'static str, gap: f64, inches: f64) -> Place {
    grows(Place { master, block: block((0.5, -gap), Side::Share(1.0), Side::Inches(inches), (0.5, 1.0), 0.0), align: Some((1, 0)), ..Place::NONE })
}

const fn narrower(master: &'static str, words: &'static str, margins: f64) -> Place {
    Place { master, of: Of::Said(words), margins_pt: Some([margins, margins, 4.0, 4.0]), ..Place::NONE }
}

/// A level label centered in a ring piece. The side pieces take narrower lettering at the same point size.
const fn mix_label(text: &'static str, pin: (f64, f64), (width, height): (f64, f64), narrow: Option<f64>) -> Place {
    Place {
        narrow,
        margins_pt: Some([0.0; 4]),
        align: Some((1, 1)),
        ..said("marketing.marketing-mix", text, at(pin, Side::Share(width), Side::Share(height)))
    }
}

const fn quadrant(words: &'static str) -> Place {
    Place { size_pt: Some(8.0), ..narrower("marketing.ansoff-matrix", words, 2.0) }
}
