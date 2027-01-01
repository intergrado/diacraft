//! A shape that is written as one of the outlines draw.io draws itself: by its name, with the values that drew it, while its outline
//! is still the one the open would build from them.

use diacraft_doc::{Shape, ShapeType, SheetRef};
use diacraft_geom::kurbo::Size;
use diacraft_mxfile::library::{self, DIRECTION_ROW, Figure, VALUES_ROW};
use diacraft_mxfile::write::number;

use super::super::super::PX;
use super::super::super::outline::{self, Section};
use super::{Mapper, Node, user_text};
use crate::draw::route::P;

/// The style key and value of a connector's end on the stem of a lifeline.
const ON_THE_STEM: (&str, &str) = ("perimeter", "lifelinePerimeter");

/// The key table's name of the rounded rectangle of draw.io's form mock-ups, whose corners are written as `rSize`.
const RRECT: &str = "mxgraph.mockup.forms.rrect";

/// A shape that is written by the name of an outline draw.io draws itself, and what is written with it.
pub(in crate::draw::copy::diagram_copy) struct NamedFigure {
    row: &'static library::Row,
    /// The values that drew it, as its `User` row holds them.
    kept: Option<String>,
    direction: Option<&'static str>,
    /// Whether it is a frame that shows a body.
    pub(super) body: bool,
    /// Its `Rounding` in drawing units, 0 where draw.io's own corners are rows.
    rounding: f64,
    /// How far in from the left, the right, the top and the bottom of the cell's box, in inches, draw.io lays out its label, mirrored by the flips the cell is written with. `None` for a label
    /// that has the whole box.
    pub(super) label: Option<[f64; 4]>,
    /// The ends of a lifeline's stem in the shape's own frame.
    stem: Option<[P; 2]>,
}

impl NamedFigure {
    /// What the shape of `node` is written as when it is one of draw.io's own outlines and still is: it has no master (a Replace Shape gives it one) and a box of some size, and the sections it
    /// shows, all read (`cut` says that some were not), are those the open builds for its name, its values, its direction and its size now, or none at all. A `Rounding` on a figure
    /// whose corners draw.io does not round by it is an edit of its outline.
    pub(in crate::draw::copy::diagram_copy) fn of(
        mapper: &Mapper<'_, '_>,
        node: &Node,
        sheet: &SheetRef,
        shape: &Shape,
        (sections, cut): (&[Section], bool),
    ) -> Option<NamedFigure> {
        if cut || shape.master.is_some() || shape.foreign.is_some() {
            return None;
        }
        let reader = mapper.reader;
        let row = own_outline(&user_text(reader, sheet, "drawio_shape")?)?;
        let size = Size::new(mapper.n(sheet, "Width"), mapper.n(sheet, "Height"));
        if !(size.width > 1.0e-9 && size.height > 1.0e-9) {
            return None;
        }
        let rounding = mapper.n(sheet, "Rounding").max(0.0);
        // A cloud has no corner to round.
        if rounding > 0.0 && !row.takes_rounding() && row.key != "cloud" {
            return None;
        }
        let kept = user_text(reader, sheet, VALUES_ROW);
        let direction = match user_text(reader, sheet, DIRECTION_ROW).as_deref() {
            Some("south") => Some("south"),
            Some("west") => Some("west"),
            Some("north") => Some("north"),
            _ => None,
        };
        // A frame that fills its body has a section for it, before its tab and the line of the rest.
        let body = row.key == "umlFrame" && sections.len() == 3;
        // The steps of stairs stay as they opened, whatever their size is now: the save compares with as many.
        let rows: Vec<usize> = sections.iter().map(|section| section.rows.len()).collect();
        let steps = Figure::steps_shown(row.key, &rows);
        let built = Figure { shape: row.key, kept: kept.as_deref(), direction, body, steps }.built(size.width, size.height)?;
        if !sections.is_empty() && !outline::is_figure(sections, &built.sections, size) {
            return None;
        }
        let (flip_x, flip_y) = node.flips(reader);
        let label = built.label.map(|[left, top, right, bottom]| {
            let (left, right) = if flip_x { (right, left) } else { (left, right) };
            let (top, bottom) = if flip_y { (bottom, top) } else { (top, bottom) };
            [left, right, top, bottom]
        });
        let on_stem =
            row.key == "umlLifeline" && kept.as_deref().is_some_and(|kept| library::values_of(row.key, kept).any(|pair| pair == ON_THE_STEM));
        let stem = on_stem.then(|| built.sections.last().and_then(|section| ends_of(section))).flatten();
        Some(NamedFigure { row, kept, direction, body, rounding: if row.takes_rounding() { rounding } else { 0.0 }, label, stem })
    }

    /// The keys that name the figure, in place of those of an outline: its name, its direction, its values and, for one whose corners draw.io rounds, its corners. A box's `arcSize` is a
    /// share of its shorter side unless `absoluteArcSize=1` stands beside it, so a length is written with that key.
    pub(super) fn keys(&self, style: &mut Vec<(&'static str, String)>) {
        style.push(("shape", self.row.key.to_owned()));
        style.extend(self.direction.map(|word| ("direction", word.to_owned())));
        if let Some(kept) = &self.kept {
            // The line's weight is written from the shape's own: what is kept of it is for building the outline alone. The rounded rectangle writes its `rSize` from `Rounding`.
            let values =
                library::values_of(self.row.key, kept).filter(|(key, _)| *key != "strokeWidth" && !(self.row.key == RRECT && *key == "rSize"));
            style.extend(values.map(|(key, value)| (key, value.to_owned())));
        }
        if self.row.key == RRECT {
            style.push(("rSize", number(self.rounding * PX)));
        } else if self.rounding > 0.0 {
            style.push(("rounded", "1".to_owned()));
            if self.row.rounds_as_box() {
                style.push(("absoluteArcSize", "1".to_owned()));
            }
            style.push(("arcSize", number(self.rounding * 2.0 * PX)));
        }
    }

    /// The ends of the stem on which draw.io puts the ends of connectors, in the shape's own frame: that of a lifeline that names it as its perimeter and is not turned, since draw.io's
    /// line stays upright.
    pub(in crate::draw::copy::diagram_copy) fn upright_stem(&self) -> Option<[P; 2]> {
        self.stem.filter(|_| self.direction.is_none())
    }
}

/// Whether the shape is a library shape of draw.io's that a `figure` row drew and still is (S-R52): it has no master (a Replace Shape gives it one), and `named`, the keys of
/// the one outline it shows, name the figure the key table gives its draw.io name.
pub(super) fn drawn_as_figure(shape: &Shape, name: &str, icon: Option<&str>, named: Option<&[(&'static str, String)]>) -> bool {
    let Some(row) = figure_row(name, icon) else { return false };
    shape.master.is_none() && named.is_some_and(|keys| keys.iter().any(|(key, _)| *key == row.target))
}

/// Whether the open draws the library shape named `name` as a figure: a `figure` row has its name, and it holds no member. A group of the name is drawn as the box.
pub(super) fn is_drawn_as_one(shape: &Shape, name: &str, icon: Option<&(&'static str, String)>) -> bool {
    shape.kind != ShapeType::Group && figure_row(name, icon.map(|(_, value)| value.as_str())).is_some()
}

fn figure_row(name: &str, icon: Option<&str>) -> Option<&'static library::Row> {
    library::find(name, icon).filter(|row| row.kind == library::Kind::Figure)
}

/// The row of the key table for `name` when it is one of the outlines draw.io draws itself.
pub(super) fn own_outline(name: &str) -> Option<&'static library::Row> {
    library::find(name, None).filter(|row| row.is_own_outline())
}

/// The two places a section of one line runs between.
fn ends_of(section: &diacraft_doc::Section) -> Option<[P; 2]> {
    let at = |row: usize| {
        let row = section.rows.get(row)?;
        let number = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number);
        Some((number("X")?, number("Y")?))
    };
    Some([at(0)?, at(1)?])
}
