//! A dash that a drawing defines (`draw:stroke-dash`).

use crate::read::values::units;

/// A length or a share of the stroke width: a run of a dash.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Run {
    Percent(f64),
    Inches(f64),
}

/// A `draw:stroke-dash`. Each field is `None` when the attribute is absent or unreadable.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Dash {
    /// The pattern and cap form its name says, when its name is one DiaCraft writes (`props::own_dash`), worked out once when it is read.
    pub own: Option<(u8, bool)>,
    pub dots1: Option<u32>,
    pub dots1_length: Option<Run>,
    pub dots2: Option<u32>,
    pub dots2_length: Option<Run>,
    pub distance: Option<Run>,
}

impl Dash {
    /// The dash called `name`; `said` gives the text of its attribute with a local name in ODF's drawing namespace.
    pub(crate) fn of<'t>(name: &str, said: impl Fn(&'static str) -> Option<&'t str>) -> Dash {
        let run = |local| said(local).and_then(|t| units::percent(t).map(Run::Percent).or_else(|| units::length(t).map(|l| Run::Inches(l.inches))));
        let count = |local| said(local).and_then(units::integer).and_then(|n| u32::try_from(n).ok());
        Dash {
            own: crate::read::styling::props::own_dash(name),
            dots1: count("dots1"),
            dots1_length: run("dots1-length"),
            dots2: count("dots2"),
            dots2_length: run("dots2-length"),
            distance: run("distance"),
        }
    }
}
