//! The outlines that `@{ shape: ... }` asks for, by their short names and aliases.

use super::{Asked, Outline, is_own};

/// Every documented name, the short one of each shape first: its outline, and whether the drawing only stands in for the shape. A name that is not here is a box.
static NAMES: [Row; 53] = [
    (Outline::Process, false, &["rect", "proc", "process", "rectangle"]),
    (Outline::Rounded, true, &["rounded", "event"]),
    (Outline::Terminator, false, &["stadium", "pill", "terminal"]),
    (Outline::Subroutine, false, &["fr-rect", "framed-rectangle", "subproc", "subprocess", "subroutine"]),
    (Outline::Cylinder, false, &["cyl", "cylinder", "database", "db"]),
    (Outline::Circle, false, &["circle", "circ"]),
    (Outline::Asymmetric, true, &["odd"]),
    (Outline::Decision, false, &["diam", "decision", "diamond", "question"]),
    (Outline::Hexagon, false, &["hex", "hexagon", "prepare"]),
    (Outline::LeanRight, false, &["lean-r", "lean-right", "in-out"]),
    (Outline::LeanLeft, false, &["lean-l", "lean-left", "out-in"]),
    (Outline::Trapezoid, false, &["trap-b", "trapezoid", "trapezoid-bottom", "priority"]),
    (Outline::ManualOperation, false, &["trap-t", "trapezoid-top", "inv-trapezoid", "manual"]),
    (Outline::DoubleCircle, true, &["dbl-circ", "double-circle"]),
    (Outline::Document, false, &["doc", "document"]),
    (Outline::Documents, false, &["docs", "documents", "st-doc", "stacked-document"]),
    (Outline::Delay, false, &["delay", "half-rounded-rectangle"]),
    (Outline::Display, false, &["curv-trap", "curved-trapezoid", "display"]),
    (Outline::InternalStorage, false, &["win-pane", "window-pane", "internal-storage"]),
    (Outline::ManualInput, false, &["sl-rect", "sloped-rectangle", "manual-input"]),
    (Outline::CrossedCircle, false, &["cross-circ", "crossed-circle", "summary"]),
    (Outline::Triangle, false, &["tri", "triangle", "extract"]),
    (Outline::FlippedTriangle, false, &["flip-tri", "flipped-triangle", "manual-file"]),
    (Outline::Text, false, &["text"]),
    (Outline::SmallCircle, true, &["sm-circ", "small-circle", "start"]),
    (Outline::Circle, true, &["fr-circ", "framed-circle", "stop"]),
    (Outline::FilledCircle, true, &["f-circ", "filled-circle", "junction"]),
    (Outline::Document, true, &["lin-doc", "lined-document"]),
    (Outline::Document, true, &["tag-doc", "tagged-document"]),
    (Outline::LyingCylinder, true, &["h-cyl", "horizontal-cylinder", "das"]),
    (Outline::Cylinder, true, &["lin-cyl", "lined-cylinder", "disk"]),
    (Outline::Process, true, &["bang"]),
    (Outline::Process, true, &["browser"]),
    (Outline::Process, true, &["bucket"]),
    (Outline::Process, true, &["notch-rect", "card", "notched-rectangle"]),
    (Outline::Process, true, &["cloud"]),
    (Outline::Process, true, &["hourglass", "collate"]),
    (Outline::Process, true, &["bolt", "com-link", "lightning-bolt"]),
    (Outline::Process, true, &["brace", "brace-l", "comment"]),
    (Outline::Process, true, &["brace-r"]),
    (Outline::Process, true, &["braces"]),
    (Outline::Process, true, &["console"]),
    (Outline::Process, true, &["datastore", "data-store"]),
    (Outline::Process, true, &["div-rect", "div-proc", "divided-process", "divided-rectangle"]),
    (Outline::Process, true, &["folder", "directory"]),
    (Outline::Process, true, &["fork", "join"]),
    (Outline::Process, true, &["lin-rect", "lin-proc", "lined-process", "lined-rectangle", "shaded-process"]),
    (Outline::Process, true, &["notch-pent", "loop-limit", "notched-pentagon"]),
    (Outline::Process, true, &["st-rect", "processes", "procs", "stacked-rectangle"]),
    (Outline::Process, true, &["flag", "paper-tape"]),
    (Outline::Process, true, &["person"]),
    (Outline::Process, true, &["bow-rect", "bow-tie-rectangle", "stored-data"]),
    (Outline::Process, true, &["tag-rect", "tag-proc", "tagged-process", "tagged-rectangle"]),
];

/// A row of the table: the outline, whether it stands in for a closer one, and its names.
type Row = (Outline, bool, &'static [&'static str]);

/// The outline called `name`. A name the drawing has no outline for is a box, counted by the name. The short name is kept where the drawing has no master of the shape or only stands in for it.
pub(crate) fn named(name: &str) -> Asked<'_> {
    let row = row(name);
    let (outline, is_stand_in) = row.map_or((Outline::Process, true), |(outline, is_stand_in, _)| (*outline, *is_stand_in));
    let kept = row.filter(|_| is_stand_in || is_own(outline)).and_then(|(_, _, names)| names.first().copied());
    Asked { outline, stands_for: is_stand_in.then_some(name), kept }
}

/// Whether `name` is one that a flowchart's shapes are documented to have.
pub(crate) fn is_documented(name: &str) -> bool {
    row(name).is_some()
}

fn row(name: &str) -> Option<&'static Row> {
    NAMES.iter().find(|(_, _, names)| names.contains(&name))
}
