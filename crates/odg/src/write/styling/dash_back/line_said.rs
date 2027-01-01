//! What a style says of a line, of its dash and of its line ends, or a chain of styles does.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, RawNode, Style};

use super::dash_said::DashSaid;
use super::marker::Marker;
use crate::read::styling::props::is_capped;
use crate::read::styling::styles::Dash;
use crate::read::values::names::Ns;
use crate::read::values::units;
use crate::read::{HeldEnd, HeldValue};
use crate::write::styling::dash::DashKey;
use crate::write::styling::stylemap::{GRAPHIC, Op, Val};

/// The attributes that name the markers, and those that say how wide they are, without their prefix.
const MARKERS: [&str; 2] = ["marker-start", "marker-end"];
const WIDTHS: [&str; 2] = ["marker-start-width", "marker-end-width"];

/// What a style says of a line, `None` for each thing that it does not say.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct LineSaid {
    /// Whether the line is drawn with a dash.
    pub dashed: Option<bool>,
    /// Its dash.
    pub dash: Option<DashSaid>,
    /// Its weight, in inches.
    pub weight: Option<f64>,
    /// Whether its cap adds to each mark, as a round and a square one do.
    pub capped: Option<bool>,
    /// The marker at its begin and the one at its end.
    pub markers: [Option<Marker>; 2],
    /// How wide those are, in inches.
    pub ends: [Option<f64>; 2],
}

impl LineSaid {
    /// What this style says, and `above` where it says nothing.
    pub(super) fn over(self, above: LineSaid) -> LineSaid {
        LineSaid {
            dashed: self.dashed.or(above.dashed),
            dash: self.dash.or(above.dash),
            weight: self.weight.or(above.weight),
            capped: self.capped.or(above.capped),
            markers: [self.markers[0].or(above.markers[0]), self.markers[1].or(above.markers[1])],
            ends: [self.ends[0].or(above.ends[0]), self.ends[1].or(above.ends[1])],
        }
    }

    /// What the attributes `ops` of a style say, where the file defines `dashes`. (The last one of a name is the one the file has.)
    pub(super) fn of_ops(ops: &[Op], dashes: &HashMap<Arc<str>, Dash>) -> LineSaid {
        let last = |ns: Ns, local: &str| ops.iter().rev().find(|op| op.prop == GRAPHIC && op.ns == ns && op.local == local).map(|op| &op.val);
        let text = |ns: Ns, local: &str| last(ns, local).and_then(|val| if let Val::Text(text) = val { Some(text.as_str()) } else { None });
        let length = |ns: Ns, local: &str| match last(ns, local) {
            Some(Val::Length(inches)) => Some(*inches),
            Some(Val::Text(text)) => units::length(text).map(|length| length.inches),
            _ => None,
        };
        let weight = length(Ns::Svg, "stroke-width");
        let dash = text(Ns::Draw, "stroke-dash").map(|name| DashSaid::named(name, dashes));
        let dashed = text(Ns::Draw, "stroke").map(|stroke| stroke == "dash");
        let markers = MARKERS.map(|local| text(Ns::Draw, local).map(Marker::named));
        let ends = WIDTHS.map(|local| length(Ns::Draw, local));
        LineSaid { dashed, dash, weight, capped: text(Ns::Svg, "stroke-linecap").map(is_capped), markers, ends }
    }

    /// What the style sheet `style` says in the file. One that no file gave is an empty common style there, and says nothing.
    pub(super) fn of_sheet(style: &Style, dashes: &HashMap<Arc<str>, Dash>) -> LineSaid {
        let Some(slot) = style.ext.get() else { return LineSaid::default() };
        let (sheet, held) = (&*style.sheet, &slot.odf.held);
        let number = |name: &str| sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number());
        let said = |name: &str| held.iter().find_map(|value| value.attrs.get(name));
        // (A cap held empty is one that the file names nowhere.)
        let cap = number("LineCap").filter(|_| said("svg:stroke-linecap") != Some(""));
        let stroke = held.iter().find(|value| value.attrs.get("draw:stroke") == Some("dash"));
        let named = said("draw:stroke-dash");
        // The dash of the file is the style's until its pattern is set, and a dash of DiaCraft's own is said by the pattern alone.
        let is_set = stroke.is_some_and(|value| value.stamp != HeldValue::DashStroke.stamp(sheet));
        let own = || DashKey::of_pattern(number("LinePattern")?, false).map(|key| DashSaid::Own(key.pattern));
        let dash = if is_set || (stroke.is_none() && named.is_none()) { own() } else { named.map(|name| DashSaid::named(name, dashes)) };
        // (0 is no line, and 1 one with no dash.)
        let dashed = number("LinePattern").map(|pattern| pattern >= 2.0);
        // (The marker of another program is held, and the cell says one of DiaCraft's own, or none.)
        let marker = |end: HeldEnd, name: &str, arrow: &str| {
            let is_held = held.iter().any(|value| value.attrs.get(name).is_some() && value.stamp == HeldValue::ForeignMarker(end).stamp(sheet));
            let of_cell = || number(arrow).map(|arrow| if arrow > 0.0 { Marker::Own } else { Marker::None });
            if is_held { Some(Marker::OfAnotherProgram) } else { of_cell() }
        };
        let markers = [marker(HeldEnd::Begin, "draw:marker-start", "BeginArrow"), marker(HeldEnd::End, "draw:marker-end", "EndArrow")];
        let ends = ["draw:marker-start-width", "draw:marker-end-width"].map(|name| Some(units::length(said(name)?)?.inches));
        LineSaid { dashed, dash, weight: number("LineWeight"), capped: cap.map(|cap| cap != 1.0), markers, ends }
    }

    /// What the default graphic style of the file says, as the drawing holds it.
    pub(super) fn of_default(doc: &Document, dashes: &HashMap<Arc<str>, Dash>, steps: &mut u64) -> LineSaid {
        let held = doc.ext.get().and_then(|slot| slot.odf.styles.iter().find(|style| &*style.family == "common:graphic" && style.name.is_empty()));
        let mut said = LineSaid::default();
        for node in held.into_iter().flat_map(|style| style.element.children.iter()) {
            let RawNode::Element(properties) = node else { continue };
            for (name, value) in properties.attrs.iter() {
                *steps = steps.saturating_add(1);
                match name.rsplit(':').next() {
                    Some("stroke") => said.dashed = Some(value == "dash"),
                    Some("stroke-dash") => said.dash = Some(DashSaid::named(value, dashes)),
                    Some("stroke-width") => said.weight = units::length(value).map(|length| length.inches),
                    Some("stroke-linecap") => said.capped = Some(is_capped(value)),
                    Some(local) => {
                        if let Some(marker) = MARKERS.iter().position(|marker| *marker == local).and_then(|at| said.markers.get_mut(at)) {
                            *marker = Some(Marker::named(value));
                        }
                        if let Some(end) = WIDTHS.iter().position(|width| *width == local).and_then(|at| said.ends.get_mut(at)) {
                            *end = units::length(value).map(|length| length.inches);
                        }
                    }
                    None => {}
                }
            }
        }
        said
    }
}
