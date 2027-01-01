//! The table of the shapes of draw.io's own that are built from their formulas, one line a shape: its name, what it keeps of its style for a save, how its corners are rounded, its outline
//! and the part of its box that its label is in.

use super::figures::{analysis, boxes, ellipses, flow, iso, marks, uml, uml_state};
use super::{Ctx, Inset, Path};
use crate::style::Corners;

const POLYGON: Option<Corners> = Some(Corners::Polygon);
const BOX: Option<Corners> = Some(Corners::Box);

/// The most used in public drawings come first.
static TABLE: [Own; 46] = [
    shape("actor", &[], None, uml::actor),
    shape("component", &["jettyWidth", "jettyHeight"], None, uml::component),
    shape("message", &[], None, boxes::message),
    Own { label: boxes::ext_label, ..shape("ext", &["double", "margin", "strokeWidth"], BOX, boxes::ext) },
    shape("plus", &[], BOX, boxes::plus),
    shape("lollipop", &["size"], None, uml::lollipop),
    Own { label: flow::datastore_label, ..shape("datastore", &["strokeWidth"], None, flow::datastore) },
    shape("startState", &[], None, uml::start_state),
    shape("offPageConnector", &["size"], POLYGON, flow::off_page_connector),
    shape("endState", &[], None, uml::end_state),
    shape("delay", &[], None, flow::delay),
    shape("or", &["rounded"], None, flow::or),
    shape("isoRectangle", &[], None, iso::rectangle),
    Own { label: marks::note2_label, ..shape("note2", &["size", "boundedLbl"], None, marks::note2) },
    shape("dimension", &["strokeWidth"], None, marks::dimension),
    shape("xor", &["rounded"], None, flow::xor),
    shape("isoCube", &[], None, iso::cube),
    shape("isoCube2", &["isoAngle"], None, iso::cube2),
    shape("requires", &["size", "inset", "strokeWidth"], None, uml::requires),
    shape("requiredInterface", &[], None, uml::required_interface),
    shape("providedRequiredInterface", &["inset", "strokeWidth"], None, uml::provided_required_interface),
    shape("umlDestroy", &[], None, uml::destroy),
    Own { label: analysis::boundary_label, ..shape("umlBoundary", &[], None, analysis::boundary) },
    Own { label: analysis::control_label, ..shape("umlControl", &[], None, analysis::control) },
    shape("umlEntity", &[], None, analysis::entity),
    shape("loopLimit", &["size"], POLYGON, flow::loop_limit),
    Own { label: flow::manual_input_label, ..shape("manualInput", &["size", "boundedLbl"], POLYGON, flow::manual_input) },
    shape("orEllipse", &[], None, ellipses::or_ellipse),
    shape("sumEllipse", &[], None, ellipses::sum_ellipse),
    shape("lineEllipse", &["line"], None, ellipses::line_ellipse),
    shape("tapeData", &[], None, ellipses::tape_data),
    shape("crossbar", &[], None, marks::crossbar),
    Own { label: flow::tape_label, ..shape("tape", &["rounded", "size", "boundedLbl"], None, flow::tape) },
    shape("switch", &[], None, flow::switch),
    shape("corner", &["dx", "dy"], POLYGON, marks::corner),
    shape("tee", &["dx", "dy"], POLYGON, marks::tee),
    shape("cross", &["size"], None, marks::cross),
    shape("display", &["size"], None, flow::display),
    shape("dataStorage", &["rounded", "size", "fixedSize"], None, flow::data_storage),
    shape("collate", &[], None, boxes::collate),
    shape("sortShape", &[], None, boxes::sort_shape),
    shape("associativeEntity", &[], BOX, boxes::associative_entity),
    Own { label: boxes::process2_label, ..shape("process2", &["rounded", "size", "fixedSize"], None, boxes::process2) },
    shape("internalStorage", &["dx", "dy"], BOX, boxes::internal_storage),
    Own {
        label: uml_state::label,
        ..shape("umlState", &["rounded", "arcSize", "absoluteArcSize", "boundedLbl", "umlStateSymbol", "umlStateConnection"], None, uml_state::state)
    },
    shape("transparent", &[], None, boxes::transparent),
];

/// A shape of the table. A resize keeps what draw.io keeps in px as a length, and a share of the box as a share.
pub(in crate::model) struct Own {
    /// draw.io's name, `shape`.
    pub(in crate::model) name: &'static str,
    /// The keys of the style that drew it, besides `perimeter`, in the order a save writes them.
    pub(in crate::model) keys: &'static [&'static str],
    /// Which corners `rounded=1` rounds (S-R19); `None` for a shape that rounds none.
    pub(in crate::model) corners: Option<Corners>,
    /// Its paths in its frame, before the direction and the flips turn them.
    pub(super) paths: fn(&Ctx<'_>) -> Vec<Path>,
    /// Where its label is when it is not in the whole box.
    pub(super) label: fn(&Ctx<'_>) -> Option<Inset>,
}

/// The label of a shape whose label has the whole box.
fn whole(_: &Ctx<'_>) -> Option<Inset> {
    None
}

/// A line of the table: a shape with no label part of its own.
const fn shape(name: &'static str, keys: &'static [&'static str], corners: Option<Corners>, paths: fn(&Ctx<'_>) -> Vec<Path>) -> Own {
    Own { name, keys, corners, paths, label: whole }
}

/// The place of `name` in the table, by which its family names it.
pub(in crate::model) fn place(name: &str) -> Option<u8> {
    TABLE.iter().position(|own| own.name == name).and_then(|at| u8::try_from(at).ok())
}

/// The line at `place`, as [`place`] gave it.
pub(in crate::model) fn at(place: u8) -> Option<&'static Own> {
    TABLE.get(usize::from(place))
}

/// The line of `name`.
pub(in crate::model) fn named(name: &str) -> Option<&'static Own> {
    place(name).and_then(at)
}
