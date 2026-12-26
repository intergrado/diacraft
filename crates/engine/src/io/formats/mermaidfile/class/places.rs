//! Where the classes stand: the layered layout of Re-Layout Page's Flowchart style in the diagram's direction, from the order the classes were made in, with each
//! relation's pair in the order that puts a general class above a special one.

use diacraft_layout::{Graph, Node, Settings, Style};
use diacraft_mermaid::{ClassDiagram, ClassMark, Direction, Relation};

use crate::graphpage::arrange::{Drawn, MARGIN};
use crate::graphpage::node::grid;

/// The space between two classes of a rank, and the least between two ranks, and the least when a relation has a multiplicity, in inches.
const SPACE: f64 = 50.0 / 96.0;
const COUNTED_SPACE: f64 = 1.0;

/// The classes' places.
pub(super) struct Places {
    /// The lower left corner of each class.
    pub(super) corners: Vec<(f64, f64)>,
    /// Why the classes were not laid out, in the layout's words: they stand in the grid.
    pub(super) refused: Option<String>,
}

/// Lays out classes of `sizes`, each the class at its place of `diagram`, with the space the labels of `drawn` need between the ranks.
///
/// The layout begins with the classes of a rank as they stand across the page. **Each class starts to the right of the one before it and below it**, so those of a rank begin in the order they
/// were made, whichever way the ranks run. A grid would not do: the third of three classes stands under the first there, and so left of the second.
pub(super) fn of(diagram: &ClassDiagram, sizes: &[(f64, f64)], drawn: &Drawn) -> Places {
    let nodes = sizes.iter().zip(0_u32..).map(|(size, at)| Node { width: size.0, height: size.1, x: f64::from(at), y: -f64::from(at) }).collect();
    let level = matches!(diagram.direction, Direction::LeftToRight | Direction::RightToLeft);
    let between = between_ranks(diagram, drawn, level);
    let (gap_x, gap_y) = if level { (between, SPACE) } else { (SPACE, between) };
    let settings = Settings { style: Style::Flowchart(super::super::flow(diagram.direction)), gap_x, gap_y };
    let (centres, refused) = match diacraft_layout::layout(&Graph { nodes, edges: pairs(diagram) }, &settings) {
        Ok(centres) => (centres, None),
        Err(error) => (grid(sizes, (SPACE, SPACE)), Some(error.to_string())),
    };
    Places { corners: at_margins(&centres, sizes), refused }
}

/// Each relation as the pair of classes whose first stands in the rank before the second.
pub(super) fn pairs(diagram: &ClassDiagram) -> Vec<(u32, u32)> {
    let pair = |relation: &Relation| {
        let (from, to) = if is_turned(diagram.direction, relation) { (&relation.right, &relation.left) } else { (&relation.left, &relation.right) };
        u32::try_from(from.class).ok().zip(u32::try_from(to.class).ok())
    };
    diagram.relations.iter().filter_map(pair).collect()
}

/// Whether the right class of `relation` comes before its left one: a triangle at one end puts that class above the other in a diagram that runs up or down.
fn is_turned(direction: Direction, relation: &Relation) -> bool {
    let triangle = |mark: Option<ClassMark>| mark == Some(ClassMark::Triangle);
    let (left, right) = (triangle(relation.left.mark), triangle(relation.right.mark));
    match direction {
        _ if left == right => false,
        // The first rank is at the top, so the class at the triangle comes first.
        Direction::TopToBottom => right,
        Direction::BottomToTop => left,
        Direction::LeftToRight | Direction::RightToLeft => false,
    }
}

/// The least space between two ranks, `level` where they follow each other across the page.
pub(super) fn between_ranks(diagram: &ClassDiagram, drawn: &Drawn, level: bool) -> f64 {
    let has_counts = diagram.relations.iter().any(|relation| !relation.left.count.is_empty() || !relation.right.count.is_empty());
    let least = if has_counts { COUNTED_SPACE } else { SPACE };
    least.max(drawn.way(level))
}

/// The lower left corners of the boxes of `sizes` round `centres`, moved so that the drawing starts at the margins of a page.
fn at_margins(centres: &[(f64, f64)], sizes: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let corners: Vec<(f64, f64)> = centres.iter().zip(sizes).map(|(centre, size)| (centre.0 - size.0 / 2.0, centre.1 - size.1 / 2.0)).collect();
    let low = corners.iter().fold((f64::INFINITY, f64::INFINITY), |low, corner| (low.0.min(corner.0), low.1.min(corner.1)));
    corners.iter().map(|corner| (corner.0 - low.0 + MARGIN, corner.1 - low.1 + MARGIN)).collect()
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/class/places/tests.rs"]
mod tests;
