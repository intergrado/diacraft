//! What the shapes of a master draw, at the size that the figure has on a page with no drawing scale, and where a rounding of one opens a gap at another.

use diacraft_doc::{CellAddr, Document, MAX_SHAPE_DEPTH, Owner, SectionKey, Shape, ShapeRef, ShapeType, SheetRef, Value};
use kurbo::{Affine, Size};

use super::run::{Run, TOUCH};
use super::work_left::WorkLeft;
use crate::draw::{Reader, drop_scale};
use crate::formatting::{is_filled_as_a_line, same_cell_of};
use crate::theme::figure_groups::{GroupReads, families_reached, is_reached};

/// The most shapes that a master may hold to be measured. The largest master of the stencils holds a few hundred.
const MAX_SHAPES: usize = 10_000;

/// The most `Geometry` sections that a shape may hold to be measured (a frame draws as many).
const MAX_SECTIONS: usize = 1_024;

/// The most rows that a section may hold to be measured.
const MAX_ROWS: usize = 20_000;

/// What a figure draws: its parts, and each run with the place of its part.
#[derive(Default)]
pub(super) struct Drawn {
    pub(super) parts: Vec<Part>,
    runs: Vec<(usize, Run)>,
}

/// A shape of the master.
pub(super) struct Part {
    pub(super) path: Vec<u32>,
    /// It is a group that a theme leaves alone: a Quick Style has the figure of its own follow the theme by a link of the instance.
    pub(super) group: bool,
    /// Whether a theme rounds it through the master.
    pub(super) follows: bool,
    /// Whether a theme rounds an instance of it that links the style itself.
    pub(super) may_follow: bool,
    /// Whether its fill is a shade of the fill of a group above it that a theme reaches for its fill.
    pub(super) shade: bool,
}

/// Where a rounding of the part `cut` opens a gap at the part `beside`: both are places in the list of the parts.
pub(super) struct Gap {
    pub(super) cut: usize,
    pub(super) beside: usize,
    /// The two paths are one outline drawn twice: rounded alike they leave no gap.
    pub(super) twins: bool,
}

/// A group whose fill a theme gives: its `ID`, and whether it draws a figure with it.
#[derive(Clone, Copy)]
struct Filled {
    id: u32,
    draws: bool,
}

impl Drawn {
    /// What the shapes of master `master` draw; `None` for a figure that is past what is measured.
    pub(super) fn of(doc: &Document, master: u32, theme: u32, hidden_too: bool, left: &mut WorkLeft) -> Option<Drawn> {
        let reader = Reader::new(doc);
        let factor = drop_scale::factor_on_plain_page(doc, master);
        let mut drawn = Drawn::default();
        let mut reads = GroupReads::default();
        // The shapes to look at: the place of each, its frame, and the groups above it whose fill a theme gives.
        let mut stack: Vec<(Vec<u32>, &Shape, Affine, Vec<Filled>)> = Vec::new();
        for (at, top) in doc.master(master)?.shapes.iter().enumerate() {
            stack.push((vec![u32::try_from(at).ok()?], top, Affine::scale(factor), Vec::new()));
        }
        let mut seen = 0_usize;
        while let Some((path, shape, frame, above)) = stack.pop() {
            seen = seen.saturating_add(1);
            if seen > MAX_SHAPES {
                return None;
            }
            if shape.del {
                continue;
            }
            let at = ShapeRef { owner: Owner::Master(master), path: path.clone() };
            // Whether a theme gives the shape its look: not to a group, but for the figure of its own that some draw.
            let reached = matches!(shape.kind, ShapeType::Shape | ShapeType::Unspecified) || is_reached(reader.worked(), &at, shape);
            let [_, filled, _] = families_reached(reader.worked(), &mut reads, &at, shape, None);
            let sheet = SheetRef::Shape(at);
            let place = frame * reader.pose(&sheet).to_affine();
            if path.len() < MAX_SHAPE_DEPTH {
                let mut groups = above.clone();
                groups.extend(filled.then_some(Filled { id: shape.id, draws: reached }));
                for (at, child) in shape.children.iter().enumerate() {
                    let mut inside = path.clone();
                    inside.push(u32::try_from(at).ok()?);
                    stack.push((inside, child, place, groups.clone()));
                }
            }
            let runs = runs_of(&reader, &sheet, place, (hidden_too, is_filled_as_a_line(shape)), left)?;
            let part = drawn.parts.len();
            drawn.runs.extend(runs.into_iter().map(|run| (part, run)));
            let group = shape.kind == ShapeType::Group && !reached;
            let shade = is_shade(shape, &above);
            drawn.parts.push(Part { path, group, follows: reached && follows(shape, theme), may_follow: may_follow(shape), shade });
        }
        Some(drawn)
    }

    /// Where a rounding opens a gap. With `wide`, at every path with a corner that another path touches, and at every open path with a corner.
    pub(super) fn gaps(&self, wide: bool, left: &mut WorkLeft) -> Option<Vec<Gap>> {
        let mut gaps = Vec::new();
        for (at, (cut, run)) in self.runs.iter().enumerate() {
            if wide && run.is_open_corner() {
                gaps.push(Gap { cut: *cut, beside: *cut, twins: false });
            }
            // A path with no corner opens no gap: a file may hold any number of plain strokes, and they are not compared with each other.
            if !(if wide { run.has_corner() } else { run.has_cut() }) {
                continue;
            }
            for (other_at, (beside, other)) in self.runs.iter().enumerate() {
                left.charge(1)?;
                if other_at == at {
                    continue;
                }
                let within = if cut == beside { run.reach_in_a_shape(other) } else { TOUCH };
                let opens = if wide { run.touches(other, left)? } else { run.is_cut_at(other, within, left)? };
                if opens {
                    gaps.push(Gap { cut: *cut, beside: *beside, twins: run.is_outline_of(other, left)? });
                }
            }
        }
        Some(gaps)
    }
}

/// Whether a theme rounds the shape of a master, one that it reaches, through the master: the shape holds no `Rounding`, and links no other style for its line.
fn follows(shape: &Shape, theme: u32) -> bool {
    shape.sheet.cell("Rounding").is_none() && shape.sheet.links.line.is_none_or(|link| link == 0 || link == theme)
}

/// Whether the fill of the shape is a shade of the fill of one of the `groups` above it. A member that has the very fill of a group which draws nothing is no shade: it is the figure, and has the
/// gradient of a shape.
fn is_shade(shape: &Shape, groups: &[Filled]) -> bool {
    const FILL: &str = "FillForegnd";
    if groups.is_empty() {
        return false;
    }
    let formula = shape.sheet.cell(FILL).and_then(|cell| cell.formula.text());
    formula.is_some_and(|text| {
        let read = same_cell_of(text, FILL);
        groups.iter().any(|group| read.contains(&group.id) && (group.draws || !text.eq_ignore_ascii_case(&format!("Sheet.{}!{FILL}", group.id))))
    })
}

/// Whether an instance of the shape of a master may be rounded by a link of its own: the shape holds no `Rounding`, or a 0.
fn may_follow(shape: &Shape) -> bool {
    shape.sheet.cell("Rounding").is_none_or(|cell| cell.value.as_ref().and_then(Value::number) == Some(0.0))
}

/// The runs that the shown `Geometry` sections of `sheet` paint, or with `hidden_too` the hidden ones as well; `None` for a shape that is past what is measured. In a shape that is filled with its
/// `ink`, a filled path with no line is a band.
fn runs_of(reader: &Reader<'_>, sheet: &SheetRef, place: Affine, (hidden_too, ink): (bool, bool), left: &mut WorkLeft) -> Option<Vec<Run>> {
    let size = Size::new(reader.number(sheet, "Width"), reader.number(sheet, "Height"));
    let sections = reader.resolver().effective_sections_within(sheet, "Geometry", MAX_SECTIONS)?.ok()?;
    let mut runs = Vec::new();
    for key in &sections {
        left.charge(1)?;
        let flag = |name: &str| reader.addr_number(sheet, &CellAddr::in_section("Geometry", key.ix, name)) != 0.0;
        let bare = flag("NoLine");
        if (flag("NoFill") && bare) || (!hidden_too && flag("NoShow")) {
            continue;
        }
        let drawn = section_runs(reader, sheet, key, size, place, left)?;
        runs.extend(drawn.into_iter().map(|run| if ink && bare { run.into_band() } else { run }));
    }
    Some(runs)
}

/// The runs of one section.
fn section_runs(reader: &Reader<'_>, sheet: &SheetRef, key: &SectionKey, size: Size, place: Affine, left: &mut WorkLeft) -> Option<Vec<Run>> {
    let rows = reader.resolver().effective_rows_within(sheet, key, MAX_ROWS)?.ok()?;
    let (rows, _) = reader.worked().geom_rows(sheet, key, &rows);
    Run::of_rows(&rows, size, place, left)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/theme/masters/drawn/tests.rs"]
mod tests;
