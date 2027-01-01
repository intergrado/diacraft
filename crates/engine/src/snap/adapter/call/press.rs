//! One press of an arrow key: it goes to the next place where a side or the middle of the shape comes to a tick of the ruler or a line of the grid,
//! whichever is snapped to, or to a guide before that. With neither ahead it moves one tick. Lines and places of other shapes and of the page do not stop it.

use super::super::super::{Anchor, Axis, DEFAULT_ZOOM, Hit, Nudge, Query, Rect, SnapMark, Snapped, Subject, Target};
use super::super::same_place::NUDGE_SAME_PLACE;
use super::super::{Opts, Part};
use super::Call;

/// A tick of the ruler or a line of the grid that a side or the middle of the box comes to, and how far off it is.
#[derive(Clone, Copy)]
struct Stop {
    travel: f64,
    line: f64,
    anchor: Anchor,
    target: Target,
}

impl Call<'_> {
    /// The press `nudge` of the box of `query`. The library is asked for the guides alone, and told to go as far as the stop of the box when no guide is nearer.
    pub(super) fn press(&mut self, query: &Query<'_>, nudge: Option<Nudge>) -> Snapped {
        let (Some(press), Subject::Box(rect), true) = (nudge, query.subject, self.policy.press_takes_steps) else {
            return self.run(query, Opts { nudge, ..Opts::new() });
        };
        let stop = self.tick_stop(query.zoom, rect, press);
        let told = Nudge { tick: stop.map_or(press.tick, |s| s.travel), ..press };
        let mut out = self.run(query, Opts { nudge: Some(told), part: Part::Steps, reach: stop.map(|s| s.travel), ..Opts::new() });
        if let Some(stop) = stop.filter(|_| out.hits.is_empty()) {
            tell(&mut out, rect, press.axis, stop);
        }
        out
    }

    /// The nearest place ahead where the low side, the high side or the middle of `rect` comes to a line of the grid or a tick of the ruler, whichever is snapped to; at a
    /// tie the grid's, and a side before the middle.
    fn tick_stop(&self, zoom: f64, rect: Rect, press: Nudge) -> Option<Stop> {
        if !self.settings.snap {
            return None;
        }
        let page = self.page;
        let zoom = if super::super::super::takes_zoom(zoom) { zoom } else { DEFAULT_ZOOM };
        let scaling = self.extras.scaling.unwrap_or(1.0);
        let grid = self.settings.grid.then(|| page.grid.grid(press.axis, page.k, zoom, scaling)).flatten();
        let ruler = self.settings.ruler.then(|| page.grid.ruler(press.axis, page.k, zoom, scaling)).flatten();
        let (low, high) = if press.axis == Axis::X { (rect.x0, rect.x1) } else { (rect.y0, rect.y1) };
        [(Target::Grid, grid), (Target::Ruler, ruler)]
            .into_iter()
            .filter_map(|(target, marks)| marks.map(|marks| (target, marks)))
            .flat_map(|(target, marks)| {
                [(Anchor::Low, low), (Anchor::High, high), (Anchor::Middle, f64::midpoint(low, high))].into_iter().filter_map(
                    move |(anchor, place)| {
                        let line = marks.next_line(place, press.forward, NUDGE_SAME_PLACE)?;
                        Some(Stop { travel: (line - place).abs(), line, anchor, target })
                    },
                )
            })
            .min_by(|a, b| if (a.travel - b.travel).abs() <= NUDGE_SAME_PLACE { std::cmp::Ordering::Equal } else { a.travel.total_cmp(&b.travel) })
    }
}

/// Writes into `out` that the press stopped at `stop`: the hit, and the line drawn across the box where it lands.
fn tell(out: &mut Snapped, rect: Rect, axis: Axis, stop: Stop) {
    let (from, to) = match axis {
        Axis::X => ((stop.line, rect.y0), (stop.line, rect.y1)),
        Axis::Y => ((rect.x0, stop.line), (rect.x1, stop.line)),
    };
    out.hits.push(Hit {
        target: stop.target,
        axis: Some(axis),
        normal: None,
        line: stop.line,
        at: None,
        anchor: stop.anchor,
        shape: None,
        point: None,
        span: None,
        gap: None,
        extension: None,
    });
    out.marks.push(SnapMark::Line { axis, normal: None, at: stop.line, from, to, targets: vec![stop.target], shape: None, count: 1, hit: true });
}
