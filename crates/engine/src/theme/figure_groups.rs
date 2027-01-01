//! Which groups a theme reaches as it reaches a shape (`docs/commands/themes.md`): this file is the one place that says it.
//!
//! **A group that draws a figure of its own** follows the theme for that figure, by the link a shape follows it by: the front of a cube, the front of a ribbon. Its members follow it by shades of
//! its fill.
//!
//! **A group that draws nothing itself** follows it for the families, line, fill and words, that a member reads of it ([`group_reads`]): the members of an electrical symbol have the line colour of
//! their group. For a family that no member reads it is left alone, and its members take the theme each for itself.
//!
//! **A part of a structure is left alone, whatever it draws**, for its look is the structure's, and so is a group in one, as the band of the portrait on a card. [`structure_of`] says which kind of
//! structure a group is a part of.

mod group_reads;

pub(super) use group_reads::{GroupReads, Reached};

use diacraft_doc::{CellAddr, Owner, RowKey, Shape, ShapeRef, ShapeType, SheetRef};

use super::apply::asks_for_itself;
use super::masters::MasterShape;
use crate::draw::data_graphic;
use crate::draw::ties::{LIST_MEMBERS, MEMBERS, TARGET, Ties};
use crate::draw::worked::Worked;
use crate::formatting::draws_own_figure;
use crate::stencil::orgchart;

/// The `User` row that says what a shape is to a structure.
const STRUCTURE_ROW: &str = "msvStructureType";
/// The `User` row of the categories of a shape, which tell the parts of a flowchart with lanes from other containers and lists.
const CATEGORIES_ROW: &str = "msvShapeCategories";

/// The kinds of structure whose groups draw a figure that a theme leaves alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Structure {
    DataGraphic,
    /// A card of an organization chart.
    Card,
    /// The frame of a pool.
    Pool,
    /// The frame of a flowchart with lanes.
    Frame,
    /// A lane, of a flowchart or of a pool.
    Lane,
    /// A phase of a flowchart.
    Phase,
    /// The list that holds the lanes or the phases of a frame.
    LaneList,
    Callout,
    /// A group whose master asks the theme for itself, as a UML classifier, which may be a container or a list too.
    AsksForItself,
    Container,
    List,
    /// The heading of a structure, or a part of a type that no rule names.
    Other,
}

/// Whether a theme reaches the shape at `at`, a group, as it reaches a shape: it draws a figure of its own that shows, and is no part of a structure. `at` is a shape of a page or of a master.
pub(super) fn is_reached(worked: &Worked<'_>, at: &ShapeRef, shape: &Shape) -> bool {
    shape.kind == ShapeType::Group && !shape.del && draws_own_figure(worked, at) && structure_of(worked, at).is_none()
}

/// The families for which a theme reaches the shape at `at`, a group: all three where it draws a figure of its own, and else those that its members read of it. None for a part of a structure, but one that
/// asks the theme for its words alone and draws nothing. `stands` is the shape of a master that the group stands for.
pub(super) fn families_reached(worked: &Worked<'_>, reads: &mut GroupReads, at: &ShapeRef, shape: &Shape, stands: Option<&MasterShape>) -> Reached {
    if shape.kind != ShapeType::Group || shape.del {
        return Reached::default();
    }
    let draws = draws_own_figure(worked, at);
    let read = if draws { [true; 3] } else { reads.of(worked.document(), at, stands) };
    if !read.contains(&true) {
        return Reached::default();
    }
    // (Which structure it is a part of is asked last: it costs the most.)
    match structure_of(worked, at) {
        None => read,
        // It asks the theme for its words alone: what its members read of its line and its fill has no other answer.
        Some(Structure::AsksForItself) if !draws => read,
        Some(_) => Reached::default(),
    }
}

/// The structure that the group at `at` is a part of: its own, or that of the nearest group round it that is a part of one. `None` for a group of no structure.
pub(super) fn structure_of(worked: &Worked<'_>, at: &ShapeRef) -> Option<Structure> {
    (1..=at.path.len()).rev().filter_map(|depth| at.path.get(..depth)).find_map(|path| {
        let group = ShapeRef { owner: at.owner, path: path.to_vec() };
        own_structure(worked, &group, worked.document().shape(&group)?)
    })
}

/// The structure that the group at `at` is a part of by what it, its master or its ties say, whatever is round it. The narrower kind is told first: a lane is a container too.
fn own_structure(worked: &Worked<'_>, at: &ShapeRef, shape: &Shape) -> Option<Structure> {
    if data_graphic::is_graphic(shape) {
        return Some(Structure::DataGraphic);
    }
    if user_text(worked, at, orgchart::MARKER_ROW).is_some() {
        return Some(Structure::Card);
    }
    // A row that holds 0 or nothing says that the shape is no structure.
    let kind = user_text(worked, at, STRUCTURE_ROW).filter(|kind| !kind.trim().is_empty() && kind.trim().parse::<f64>().is_err());
    let ties = Ties::of_shape(shape);
    let tied = |code: u32| ties.as_ref().is_some_and(|ties| ties.has_code(code));
    let is = |word: &str| kind.as_deref().is_some_and(|kind| kind.trim().eq_ignore_ascii_case(word));
    let lanes = kind.as_ref().and_then(|_| part_of_lanes(&user_text(worked, at, CATEGORIES_ROW)?));
    if lanes.is_some() {
        return lanes;
    }
    if is("Callout") || tied(TARGET) {
        return Some(Structure::Callout);
    }
    if asks_by_its_master(worked, at, shape) {
        return Some(Structure::AsksForItself);
    }
    if is("Container") || tied(MEMBERS) {
        return Some(Structure::Container);
    }
    if is("List") || tied(LIST_MEMBERS) {
        return Some(Structure::List);
    }
    kind.map(|_| Structure::Other)
}

/// The part of a flowchart with lanes, or of a pool, that the categories of a container or a list name.
fn part_of_lanes(categories: &str) -> Option<Structure> {
    let has = |word: &str| categories.split(';').any(|category| category.trim().eq_ignore_ascii_case(word));
    [
        ("Pool", Structure::Pool),
        ("CFF Container", Structure::Frame),
        ("Swimlane", Structure::Lane),
        ("Phase", Structure::Phase),
        ("CFF List", Structure::LaneList),
    ]
    .into_iter()
    .find_map(|(word, part)| has(word).then_some(part))
}

/// The text of the `User` row `row` of the shape at `at`, its own or its master's.
fn user_text(worked: &Worked<'_>, at: &ShapeRef, row: &str) -> Option<String> {
    let (sheet, addr) = (SheetRef::Shape(at.clone()), CellAddr::in_row("User", None, RowKey::name(row), "Value"));
    worked.text_of(&sheet, &addr, &worked.resolver().resolve(&sheet, &addr)?)
}

/// Whether the group at `at` asks the theme for itself ([`asks_for_itself`]) by the shape of a master it stands for, or is itself that shape. One that follows a style reads its page by the same
/// numbers (`masters/page_numbers.rs`), and is no structure by them.
fn asks_by_its_master(worked: &Worked<'_>, at: &ShapeRef, shape: &Shape) -> bool {
    let asks = |shape: &Shape| {
        let links = shape.sheet.links;
        asks_for_itself(shape) && ![links.line, links.fill, links.text].iter().any(|link| link.is_some_and(|style| style != 0))
    };
    match worked.resolver().master_step(at) {
        Ok(Some(step)) => worked.document().shape(&step.shape).is_some_and(|theirs| asks(theirs)),
        _ => matches!(at.owner, Owner::Master(_)) && asks(shape),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/theme/figure_groups/tests.rs"]
mod tests;
