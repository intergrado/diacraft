//! A shape that a `figure` row draws, by what a drawing keeps of it: what the open would build for it at any size, which a save compares the shape with (of

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Section;

use super::{Kind, find, values_of};
use crate::limits::Limits;
use crate::model::figures::outlines::{self, Box2, Ctx, Family, Floor, Marks};
use crate::model::passes::cost::Tally;
use crate::model::passes::kit::Forms;
use crate::read::geom::PX_PER_IN;
use crate::report::Reading;
use crate::style::{CellKind, StyleCache};

/// A shape that a `figure` row draws, by what a drawing keeps of it. A drawing's file holds these texts, so only the name's keys with values [`values_of`] allows, and one of the
/// four directions, reach the outline.
#[derive(Clone, Copy, Debug, Default)]
pub struct Figure<'a> {
    /// Its draw.io name, `User.drawio_shape`.
    pub shape: &'a str,
    /// The values that drew it, the text of its [`VALUES_ROW`](super::VALUES_ROW).
    pub kept: Option<&'a str>,
    /// The direction that turns it in its box, the text of its [`DIRECTION_ROW`](super::DIRECTION_ROW).
    pub direction: Option<&'a str>,
    /// Whether it fills its body: a `umlFrame` whose body has the colour of its tab.
    pub body: bool,
    /// The lines across that the stairs of a floor plan show ([`Figure::steps_shown`]): a resize keeps them, so a save compares with as many. `None` by the width, and for every
    /// other shape.
    pub steps: Option<usize>,
}

/// What the open builds of a figure in a box of one size.
#[derive(Clone, Debug)]
pub struct Built {
    /// Its `Geometry` sections, with no mark of fill, line or hiding.
    pub sections: Vec<Arc<Section>>,
    /// How far in from the left, the top, the right and the bottom of the box, in inches, draw.io lays out its label, before any flip: the front of a `cube`, the body or the tab of a
    /// `folder`, the tab of a `umlFrame`, the body of a `callout`, the head of a `umlLifeline`. `None` for a label that has the whole box.
    pub label: Option<[f64; 4]>,
}

impl Figure<'_> {
    /// The lines across that the stairs named `shape` show in sections of `rows` rows each: their second section holds two rows to a line, and a stair with no line has one
    /// section fewer. `None` for a shape that is no stairs.
    pub fn steps_shown(shape: &str, rows: &[usize]) -> Option<usize> {
        (Floor::of(shape) == Some(Floor::Stairs)).then(|| if rows.len() == 4 { rows.get(1).map_or(0, |n| n / 2) } else { 0 })
    }

    /// What the open builds of it in a box of `width` by `height` inches; `None` for a name with no `figure` row of an outline the reader draws, and for a box that is not finite.
    pub fn built(&self, width: f64, height: f64) -> Option<Built> {
        let row = find(self.shape, None).filter(|row| row.kind == Kind::Figure)?;
        let family = Family::of(Some(row.target));
        if family == Family::Stand || !(width.is_finite() && height.is_finite()) {
            return None;
        }
        // The shape is said too: some keys are read on their own shapes alone.
        let mut text = format!("shape={}", row.target);
        let direction = self.direction.filter(|word| matches!(*word, "south" | "west" | "north")).map(|word| ("direction", word));
        for (key, value) in self.kept.into_iter().flat_map(|kept| values_of(self.shape, kept)).chain(direction) {
            text.push_str(&format!(";{key}={value}"));
        }
        let limits = Limits::default();
        let mut reading = Reading::new(&limits);
        let style = StyleCache::new().resolve(Some(&text), CellKind::Shape, &mut reading).ok()?;
        let cx = Ctx {
            style: &style,
            w: width * PX_PER_IN,
            h: height * PX_PER_IN,
            direction: style.direction(),
            body_filled: self.body,
            steps: self.steps,
        };
        let paths = outlines::paths(family, &cx, (false, false));
        let (mut parsed, mut tally) = (HashMap::new(), Tally::new(limits.max_model_bytes));
        let size = Box2 { w: width, h: height, quarter: cx.quarter() };
        let sections = outlines::sections(&mut Forms::new(&mut parsed, &mut tally), &paths, size, Marks::default()).ok()?;
        let label = outlines::label_inset(family, &cx, (false, false)).map(|inset| inset.values(width, height));
        Some(Built { sections, label })
    }
}
