//! A pool of the page before it is placed.

use super::{Shown, place};
use crate::geometry::{Extent, OWN_STRIP, Scale, strip, thicknesses};
use crate::model::{Label, Lane, Place, Pool};
use crate::raw::{Bounds, RawShape};
use crate::resolve::Model;

/// A pool of the page before it is placed.
pub(super) struct Enclosure<'d, 'a> {
    pub(super) label: Label,
    /// The participant it shows. `None` for a pool made round lanes.
    pub(super) participant: Option<usize>,
    /// The process it stands for.
    pub(super) process: Option<usize>,
    pub(super) many: bool,
    pub(super) is_vertical: bool,
    /// The participant's shape. `None` for a pool made round lanes that have none.
    pub(super) shape: Option<&'d RawShape<'a>>,
    pub(super) lanes: Vec<(usize, &'d RawShape<'a>)>,
}

impl Enclosure<'_, '_> {
    /// The box of the pool in a diagram with `units` in an inch: that of the participant, and for want of one a box round the lanes with a strip before them, so that the lanes stay where the file has
    /// them.
    pub(super) fn whole(&self, units: f64) -> Option<Bounds> {
        if let Some(bounds) = self.shape.and_then(|shape| shape.bounds.valid()) {
            return Some(bounds);
        }
        let lanes = self.round_lanes()?;
        let strip = OWN_STRIP * units;
        Some(if self.is_vertical {
            Bounds { y: lanes.y - strip, height: lanes.height + strip, ..lanes }
        } else {
            Bounds { x: lanes.x - strip, width: lanes.width + strip, ..lanes }
        })
    }

    /// The box round the lanes that have one.
    fn round_lanes(&self) -> Option<Bounds> {
        let mut round = Extent::default();
        self.lanes.iter().filter_map(|(_, lane)| lane.bounds.valid()).for_each(|bounds| round.take_box(&bounds));
        round.bounds()
    }

    /// The pool on the page. A diagram has `units` in an inch.
    pub(super) fn placed(self, model: &mut Model<'_>, (scale, units): (&Scale, f64), shown: &Shown) -> Pool {
        let (whole, round) = (self.whole(units), self.round_lanes());
        let Enclosure { label, participant, process, many, is_vertical, shape, lanes } = self;
        let boxes: Vec<Option<Bounds>> = lanes.iter().map(|(_, lane)| lane.bounds.valid()).collect();
        let place = match (whole, shape) {
            (Some(whole), _) => Place::At(scale.frame(&whole)),
            (None, Some(shape)) => place(shape, scale),
            (None, None) => Place::Corner(scale.corner()),
        };
        // Along the pool: how much of it lies before the lanes. Across it: how thick it is and each lane is.
        let (before, thick) = match (whole, round) {
            (Some(whole), Some(lanes)) if is_vertical => (lanes.y - whole.y, whole.width),
            (Some(whole), Some(lanes)) => (lanes.x - whole.x, whole.height),
            (Some(whole), None) => (0.0, if is_vertical { whole.width } else { whole.height }),
            (None, _) => (0.0, 0.0),
        };
        let wanted: Vec<Option<f64>> =
            boxes.iter().map(|bounds| bounds.map(|bounds| scale.length(if is_vertical { bounds.width } else { bounds.height }))).collect();
        let thicknesses = thicknesses(scale.length(thick), &wanted);
        let mut lanes: Vec<_> = lanes
            .iter()
            .zip(&thicknesses)
            .filter_map(|((at, shape), thickness)| {
                let lane = model.lane(*at, *thickness)?;
                let text_size = scale.text_size(shape.text_size);
                Some(Lane { look: shape.look, text_size, settings: model.lane_settings(*at, Some(*shape)), ..lane })
            })
            .collect();
        if lanes.is_empty() {
            lanes.push(Lane { thickness: scale.length(thick), ..Lane::default() });
        }
        let look = shape.map(|shape| shape.look).unwrap_or_default();
        let text_size = scale.text_size(shape.and_then(|shape| shape.text_size));
        let (process_name, is_public) = model.process_said(process);
        let settings = model.pool_settings(participant, process, shape, shown);
        let (number, process, strip) = (process, model.process_id(process), strip(scale.length(before)));
        Pool { label, process, number, many, is_vertical, place, strip, lanes, look, text_size, process_name, is_public, settings }
    }
}
