//! The chains a conversion reads through, nearest first.

use super::super::styles::{Kind, P, Resolved, StyleSet, Tab};
use super::super::typed::{Prop, Typed};
use crate::read::Reader;
use crate::read::styling::props::Hit;
use crate::read::values::units::{self, Length};
use std::rc::Rc;

/// Which kinds of property a layer of a view serves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Serves {
    All,
    /// A default graphic style: graphic properties, and text properties after the default paragraph style (the root holds both).
    GraphicDefault,
    /// A default paragraph style: paragraph and text properties.
    ParagraphDefault,
}

/// The chains a conversion reads through, nearest first.
pub(crate) struct View<'a> {
    pub set: &'a StyleSet,
    pub layers: Vec<(Rc<Resolved>, Serves)>,
}

impl<'a> View<'a> {
    /// The nearest answer for `p` on `kind`.
    pub(crate) fn hit(&self, r: &mut Reader, kind: Kind, p: P) -> Option<Hit> {
        for (layer, (resolved, serves)) in self.layers.iter().enumerate() {
            let applies = match serves {
                Serves::All | Serves::GraphicDefault => true,
                Serves::ParagraphDefault => kind != Kind::Graphic,
            };
            r.style_step();
            if applies && let Some(found) = resolved.get(kind, p) {
                return Some(Hit { found, layer });
            }
        }
        None
    }

    /// The value of `p` on `kind`, and where it was found.
    pub(crate) fn get(&self, r: &mut Reader, kind: Kind, p: P) -> Option<(&'a str, Hit)> {
        let hit = self.hit(r, kind, p)?;
        let value = self.set.get(hit.found.style)?.own(kind, p)?;
        Some((value, hit))
    }

    /// The value of `p` on `kind`.
    pub(crate) fn value(&self, r: &mut Reader, kind: Kind, p: P) -> Option<&'a str> {
        self.get(r, kind, p).map(|(v, _)| v)
    }

    /// What the nearest answer for `p` on `kind` reads as, and where it was found: read once, when its style was read (`typed.rs`).
    pub(crate) fn typed(&self, r: &mut Reader, kind: Kind, p: P) -> Option<(&'a Typed, Hit)> {
        self.prop(r, kind, p).map(|(prop, hit)| (&prop.typed, hit))
    }

    /// The nearest answer for `p` on `kind` as the style that gives it holds it: its text and what it reads as.
    pub(crate) fn prop(&self, r: &mut Reader, kind: Kind, p: P) -> Option<(&'a Prop, Hit)> {
        let hit = self.hit(r, kind, p)?;
        let prop = self.set.get(hit.found.style)?.own_prop(kind, p)?;
        Some((prop, hit))
    }

    /// `p` on `kind` as a length, when it is one.
    pub(crate) fn length(&self, r: &mut Reader, kind: Kind, p: P) -> Option<Length> {
        match self.typed(r, kind, p)?.0 {
            Typed::Length(l) => *l,
            _ => None,
        }
    }

    /// `p` on `kind` as a percentage, when it is one.
    pub(crate) fn percent(&self, r: &mut Reader, kind: Kind, p: P) -> Option<f64> {
        match self.typed(r, kind, p)?.0 {
            Typed::Percent(n) => *n,
            _ => None,
        }
    }

    /// `p` on `kind` as a colour, in the form a cell holds one (`#RRGGBB`), when it is one.
    pub(crate) fn colour(&self, r: &mut Reader, kind: Kind, p: P) -> Option<String> {
        match self.typed(r, kind, p)?.0 {
            Typed::Colour(c) => c.map(units::hex),
            _ => None,
        }
    }

    /// The level that gives the words their colour, and whether the colour it gives is the automatic one: the nearest that says `fo:color` or
    /// `style:use-window-font-color="true"`, which makes its colour automatic even beside an `fo:color` of its own. `None` where no level says either.
    pub(crate) fn colour_level(&self, r: &mut Reader) -> Option<(Hit, bool)> {
        let chosen = self.hit(r, Kind::Text, P::Color);
        // Only `true` is a property (`props_read::mapped`).
        match (self.hit(r, Kind::Text, P::WindowFontColor), chosen) {
            (Some(automatic), Some(colour)) if colour.rank() < automatic.rank() => Some((colour, false)),
            (Some(automatic), _) => Some((automatic, true)),
            (None, colour) => colour.map(|colour| (colour, false)),
        }
    }

    /// Whether the colour comes from a black default graphic style.
    pub(crate) fn has_graphic_default_black(&self, r: &mut Reader) -> bool {
        self.colour_level(r).is_some_and(|(hit, automatic)| {
            !automatic
                && self.layers.get(hit.layer).is_some_and(|(_, serves)| *serves == Serves::GraphicDefault)
                && self.colour(r, Kind::Text, P::Color).as_deref() == Some("#000000")
        })
    }

    /// The nearest tab stops.
    pub(crate) fn tabs(&self) -> Option<&'a Rc<[Tab]>> {
        for (resolved, serves) in &self.layers {
            if *serves == Serves::GraphicDefault {
                continue;
            }
            if let Some(found) = resolved.tabs() {
                return self.set.get(found.style).and_then(|s| s.tabs.as_ref());
            }
        }
        None
    }
}
