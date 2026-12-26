//! The tab stops a style holds, and whether the tab cells say all of them.

use diacraft_container::xml::El;

use super::MOST_TABS;
use crate::error::OdgError;
use crate::read::values::names::{Names, Ns};
use crate::read::values::units;
use crate::read::{Reader, Tab};

/// Whether the tab cells say everything a `style:tab-stops` holds: its stops are `style:tab-stop` elements that name a position that reads and a type of the four, and
/// nothing else is on them or in it.
pub(super) fn tab_stops_exact<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El) -> bool {
    if names.attrs(el).iter().next().is_some() {
        return false;
    }
    for stop in el.elements() {
        r.saw_element();
        let mark = names.enter(stop);
        let exact = names.is(stop, Ns::Style, "tab-stop") && {
            let attrs = names.attrs(stop);
            r.saw_attrs(attrs.len());
            r.value_parses(1);
            attrs.iter().all(|a| a.ns == Ns::Style && matches!(a.local, "position" | "type"))
                && attrs.peek(Ns::Style, "position").and_then(units::length).is_some()
                && matches!(attrs.peek(Ns::Style, "type").unwrap_or("left"), "left" | "center" | "right" | "char")
                && stop.elements().next().is_none()
        };
        names.leave(mark);
        if !exact {
            return false;
        }
    }
    true
}

pub(super) fn tabs_of<'t>(r: &mut Reader, names: &mut Names<'t>, el: &'t El) -> Result<Vec<Tab>, OdgError> {
    let mut out = Vec::new();
    for stop in el.elements() {
        r.saw_element();
        if !names.is(stop, Ns::Style, "tab-stop") {
            r.keep("style_element");
            continue;
        }
        let attrs = names.attrs(stop);
        r.saw_attrs(attrs.len());
        r.value_parses(1);
        let Some(position) = attrs.peek(Ns::Style, "position").and_then(units::length) else {
            r.keep("tab_stop");
            continue;
        };
        let alignment = match attrs.peek(Ns::Style, "type").unwrap_or("left") {
            "center" => 1,
            "right" => 2,
            "char" => 3,
            _ => 0,
        };
        if out.len() >= MOST_TABS {
            return Err(OdgError::TooComplex { what: "tab stops in one style", max: MOST_TABS as u64 });
        }
        out.push(Tab { position, alignment });
    }
    Ok(out)
}
