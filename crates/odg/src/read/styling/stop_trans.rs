//! The see-through of the stops of a gradient: one `draw:opacity` says it for the whole fill, so every stop of a gradient that the
//! fill draws has the transparency `1 - p`, wherever the opacity stands: on the style itself, on a parent or on a default style. A drawing with no opacity, or with one of
//! 100%, gains no cell, except to take back what a style above says.

use std::rc::Rc;

use super::props::{Out, Own, Serves, View};
use super::sheets::Sheets;
use super::styles::{Kind, P, Resolved, Resolver, StyleSet};
use super::typed::{Name, Typed};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::values::cells;

/// The drawing's styles, with the default styles as the last layers of every view.
pub(crate) struct Styles<'s, 'a> {
    pub set: &'a StyleSet,
    pub res: &'s mut Resolver,
    pub defaults: &'s [(Rc<Resolved>, Serves)],
}

impl Styles<'_, '_> {
    /// The transparency of the stops that the style sheets above give: that of the nearest common style from `first` up whose fill is a gradient, else that of the
    /// default styles; 0 where no gradient stands above.
    fn above(&mut self, r: &mut Reader, first: Option<usize>) -> Result<f64, OdgError> {
        let mut next = first;
        // The parent chain that the resolver follows is bounded, and so is this walk.
        for _ in 0..Sheets::MOST_LINKS {
            let Some(at) = next else { break };
            if self.set.get(at).is_some_and(|style| style.common) {
                let mut layers = vec![(self.res.resolved(r, self.set, at)?, Serves::All)];
                layers.extend(self.defaults.iter().cloned());
                if let Some((trans, _)) = of_view(r, &View { set: self.set, layers }) {
                    return Ok(trans);
                }
            }
            next = self.res.parent_of(at);
        }
        Ok(of_view(r, &View { set: self.set, layers: self.defaults.to_vec() }).map_or(0.0, |(trans, _)| trans))
    }

    /// Gives `out` the transparency of the stops, where the style that `view` reads says the opacity or the gradient itself (`own`), or gets rows of its own, and the rows
    /// above do not hold that transparency already. `parent` is the style that the walk up starts from.
    ///
    /// (A style that says neither and gets no rows is not looked into: each look is a step of the read, and a plain fill has many of them.)
    pub(crate) fn put(&mut self, r: &mut Reader, view: &View<'_>, own: Own<'_>, parent: Option<usize>, out: &mut Out) -> Result<(), OdgError> {
        let says = out.stops.is_some() || [P::FillGradientName, P::Opacity].iter().any(|p| own(Kind::Graphic, *p));
        if !says {
            return Ok(());
        }
        let Some((trans, rows)) = of_view(r, view) else { return Ok(()) };
        // New rows hold nothing above them past the rows that a parent has, so a see-through is said on each.
        let new_rows = out.stops.is_some();
        if (new_rows && trans > 0.0) || trans != self.above(r, parent)? {
            out.stop_trans = Some((trans, rows));
        }
        Ok(())
    }
}

/// The transparency of each stop and the number of stops of the gradient that `view` fills with: `None` where the fill is no gradient that the drawing holds.
fn of_view(r: &mut Reader, view: &View<'_>) -> Option<(f64, usize)> {
    let g = Kind::Graphic;
    if view.value(r, g, P::Fill) != Some("gradient") {
        return None;
    }
    let rows = match view.typed(r, g, P::FillGradientName) {
        Some((Typed::Gradient(Name::Found(index)), _)) => view.set.gradient(*index)?.stops.len(),
        _ => return None,
    };
    // To nine places, as a share is written.
    let trans = view.percent(r, g, P::Opacity).map_or(0.0, |p| cells::round9((1.0 - p / 100.0).clamp(0.0, 1.0)));
    Some((trans, rows))
}
