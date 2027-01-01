//! The gradients and hatches of `office:styles`, each read into the cells that stand in for it: the first of a name wins.

use diacraft_container::xml::El;

use super::StyleSet;
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::styling::angle_units;
use crate::read::values::names::{Names, Ns};
use crate::read::values::units;
use crate::write::styling::fx::HatchKey;

impl StyleSet {
    /// Reads a `draw:gradient`, and makes its stand-in (`gradient.rs`).
    pub(super) fn add_gradient<'t>(&mut self, r: &mut Reader, names: &mut Names<'t>, el: &'t El) -> Result<(), OdgError> {
        use super::super::super::gradient::{Definition, Layout};
        let attrs = names.attrs(el);
        r.saw_attrs(attrs.len());
        let Some(name) = attrs.peek(Ns::Draw, "name") else { return Ok(()) };
        r.take_items(1)?;
        r.take_bytes(name.len())?;
        let layout = Layout::of(attrs.peek(Ns::Draw, "style")).unwrap_or_else(|| {
            // A layout the standard does not have is drawn as the one it is when absent.
            r.keep("property_value");
            Layout::Linear
        });
        let percent = |local: &str, absent: f64| attrs.peek(Ns::Draw, local).and_then(units::percent).unwrap_or(absent);
        let mut definition = Definition {
            layout,
            start: attrs.peek(Ns::Draw, "start-color").and_then(units::rgb),
            end: attrs.peek(Ns::Draw, "end-color").and_then(units::rgb),
            start_intensity: percent("start-intensity", 100.0),
            end_intensity: percent("end-intensity", 100.0),
            border: percent("border", 0.0),
            angle: attrs.peek(Ns::Draw, "angle").and_then(|text| angle_units::degrees(text, self.doc.bare_angles_are_tenths)).unwrap_or(0.0),
            cx: percent("cx", 0.0),
            cy: percent("cy", 0.0),
            stops: Vec::new(),
        };
        definition.stops = super::super::super::gradient::read_stops(r, names, el)?;
        let mut gradient = super::super::super::gradient::stand_in(&definition);
        gradient.ours = name.starts_with(diacraft_doc::OWN_GRADIENT_PREFIX);
        if let std::collections::hash_map::Entry::Vacant(slot) = self.gradients.entry(name.to_owned()) {
            // The rows it stands in with, each charged as the sheets that show it will be.
            r.take_items(gradient.stops.len())?;
            self.most_stop_rows = self.most_stop_rows.max(gradient.stops.len());
            slot.insert(self.gradient_list.len());
            self.gradient_list.push(gradient);
        }
        Ok(())
    }

    /// Reads a `draw:hatch` of another program, and makes its stand-in (`hatch.rs`). A hatch of DiaCraft's own name is read back as it was written.
    pub(super) fn add_hatch<'t>(&mut self, r: &mut Reader, names: &mut Names<'t>, el: &'t El) -> Result<(), OdgError> {
        let attrs = names.attrs(el);
        r.saw_attrs(attrs.len());
        let Some(name) = attrs.peek(Ns::Draw, "name") else { return Ok(()) };
        r.take_items(1)?;
        r.take_bytes(name.len())?;
        if HatchKey::of_name(name).is_some() {
            return Ok(());
        }
        let at = |local: &str| attrs.peek(Ns::Draw, local);
        let hatch = super::super::super::hatch::stand_in(at("style"), at("rotation"), at("distance"), at("color"));
        if let std::collections::hash_map::Entry::Vacant(slot) = self.hatches.entry(name.to_owned()) {
            slot.insert(self.hatch_list.len());
            self.hatch_list.push(hatch);
        }
        Ok(())
    }
}
