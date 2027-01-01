//! The shapes of a diagram, each with its box, its attributes, its label and its colors.

use diacraft_bpmn::write::model::{Gateway, Shape};

use super::labels::{self, Usual};
use super::wanted::{Kind, PageWanted, Wanted};
use super::{Sheet, bounds, colours};
use crate::bpmnfile::written::{Class, Told};
use crate::draw::name_in_summary;

/// A shape for each that the page asks, in the order given.
pub(super) fn made(sheet: &Sheet<'_, '_>, page: &PageWanted, told: &mut Told) -> Vec<Shape> {
    page.shapes.iter().filter_map(|wanted| one(sheet, wanted, told)).collect()
}

fn one(sheet: &Sheet<'_, '_>, wanted: &Wanted, told: &mut Told) -> Option<Shape> {
    let at = sheet.drawn.at(wanted.shape)?;
    let (reader, kind) = (sheet.reader, wanted.kind);
    let (bounds, turned) = bounds::of_shape(reader, &sheet.units, at);
    if turned {
        told.add(Class::Turned, &name_in_summary(reader, at));
    }
    let is_expanded = (kind == Kind::Expandable).then(|| bounds::is_expanded(reader, at));
    let usual = match kind {
        Kind::Event(_) | Kind::Gateway(_) | Kind::Data | Kind::Message => Usual::Beside,
        Kind::Group => Usual::AtTheTop,
        _ if is_expanded == Some(true) => Usual::AtTheTop,
        Kind::Pool | Kind::Lane => Usual::Heading { at_the_side: bounds::lies_across(reader, at) },
        _ => Usual::Inside,
    };
    Some(Shape {
        of: wanted.key,
        bounds,
        is_horizontal: matches!(kind, Kind::Pool | Kind::Lane).then(|| bounds::lies_across(reader, at)),
        is_expanded,
        has_marker: (kind == Kind::Gateway(Gateway::Exclusive)).then(|| bounds::says_yes(reader, at, "BpmnMarkerVisible")),
        label: labels::of_shape(reader, &sheet.units, at, &bounds, usual),
        look: colours::of_shape(reader, at, false),
    })
}
