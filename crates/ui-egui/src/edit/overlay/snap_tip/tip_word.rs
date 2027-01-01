//! The words of the snap tip and which of them a place held takes: "Glue" only where letting go makes a glue, "Snap" where it only takes the place.

use diacraft_i18n::n_;

use crate::edit::geom::P;

/// How near a place of a box is to a corner or a side's middle to be it, in paper inches.
const SAME_PLACE: f64 = 1.0e-4;

/// What kind of place is held: what the snap named, or where a glued end stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    ConnectionPoint,
    Vertex,
    /// A handle of a shape's box: a corner, the middle of a side, or any other.
    Corner,
    SideMiddle,
    Handle,
    /// A shape's outline elsewhere.
    Edge,
    Guide,
    /// The edge or the middle of another shape's alignment box, with the option Alignment box ticked.
    AlignmentBox,
    /// An end or the middle of a segment, and the center of an ellipse, as the extension lines' places name them.
    SegmentEnd,
    SegmentMiddle,
    Centre,
}

/// The tips, in the order in which they win where two hold at once: a glue first, then the places, the outline and the alignment box.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum TipWord {
    GlueConnectionPoint,
    GlueVertex,
    GlueHandle,
    GlueGuide,
    GlueGeometry,
    SnapVertex,
    SnapEndpoint,
    SnapMidpoint,
    SnapCenter,
    SnapGeometry,
    SnapAlignmentBox,
}

impl TipWord {
    /// The tip of `place`, where letting go `glues` there or only takes the place; `None` where the table has no word: a handle at which the end would be left
    /// free, a guide with no glue, and a connection point with none.
    pub(super) fn of(place: Place, glues: bool) -> Option<TipWord> {
        Some(match (place, glues) {
            (Place::ConnectionPoint, true) => TipWord::GlueConnectionPoint,
            (Place::Vertex | Place::Corner | Place::SegmentEnd, true) => TipWord::GlueVertex,
            (Place::SideMiddle | Place::SegmentMiddle | Place::Handle | Place::Centre, true) => TipWord::GlueHandle,
            (Place::Guide, true) => TipWord::GlueGuide,
            // Ours: no word was read for a glue to an edge elsewhere, so it is the twin of "Snap to Geometry".
            (Place::Edge, true) => TipWord::GlueGeometry,
            (Place::Vertex, false) => TipWord::SnapVertex,
            (Place::SegmentEnd, false) => TipWord::SnapEndpoint,
            (Place::SegmentMiddle, false) => TipWord::SnapMidpoint,
            (Place::Centre, false) => TipWord::SnapCenter,
            (Place::Edge, false) => TipWord::SnapGeometry,
            (Place::AlignmentBox, false) => TipWord::SnapAlignmentBox,
            (Place::AlignmentBox, true) | (Place::ConnectionPoint | Place::Corner | Place::SideMiddle | Place::Handle | Place::Guide, false) => {
                return None;
            }
        })
    }

    /// The words, in English: the window shows them in its language.
    pub(super) fn words(self) -> &'static str {
        match self {
            TipWord::GlueConnectionPoint => n_!("Glue to Connection Point"),
            TipWord::GlueVertex => n_!("Glue to Vertex"),
            TipWord::GlueHandle => n_!("Glue to Handle"),
            TipWord::GlueGuide => n_!("Glue to Guide"),
            TipWord::GlueGeometry => n_!("Glue to Geometry"),
            TipWord::SnapVertex => n_!("Snap to Vertex"),
            TipWord::SnapEndpoint => n_!("Snap to Endpoint"),
            TipWord::SnapMidpoint => n_!("Snap to Midpoint"),
            TipWord::SnapCenter => n_!("Snap to Center"),
            TipWord::SnapGeometry => n_!("Snap to Geometry"),
            TipWord::SnapAlignmentBox => n_!("Snap to Alignment Box"),
        }
    }
}

/// Which handle of a box with the corners `corners`, in order round it, the place `at` is: a corner, the middle of a side, or another.
pub(super) fn handle_at(corners: &[P; 4], at: P) -> Place {
    let near = |p: P| (p.0 - at.0).abs() <= SAME_PLACE && (p.1 - at.1).abs() <= SAME_PLACE;
    if corners.iter().any(|corner| near(*corner)) {
        return Place::Corner;
    }
    let sides = corners.iter().zip(corners.iter().cycle().skip(1));
    if sides.map(|(a, b)| (a.0.midpoint(b.0), a.1.midpoint(b.1))).any(near) { Place::SideMiddle } else { Place::Handle }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/overlay/snap_tip/tip_word/tests.rs"]
mod tests;
