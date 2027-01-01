//! The plan shapes whose figures the pages give in numbers: the US forms that differ from the metric ones, and the
//! mirroring some are dropped with. The metric figures are the stencils' looks; every number is one of the master's own frame, before the mirroring.

use std::sync::Arc;

use diacraft_doc::{Section, SectionKey, Shape, Sheet};

use super::looks;
use crate::stencil::group_master::Factor;
use crate::stencil::{MasterSpec, PathSpec, Point, Units, connection_section, path_sections, plain, pt, put, spec_paths};

/// The older Base corner wears the figure of the current one on a US page, so its points stand where the current one has them there.
const US_CORNER_POINTS: [Point; 2] = [pt(0.333, 1.0, 0.0, 0.0), pt(1.0, 0.333, 0.0, 0.0)];

/// The points of the outdoor crime scene's Intersection on a US page, where its places are whole feet: the crossing street's right edge and the middle, below and at the top of the main road.
const US_INTERSECTION_POINTS: [Point; 14] = {
    let (edge, edge_top) = (pt(0.667, 0.0, 0.0, 0.0), pt(0.667, 0.667, 0.0, 0.0));
    [edge, edge_top, edge, edge_top, edge, edge_top, edge, edge_top, edge, edge_top, edge, edge_top, pt(0.5, 0.0, 0.0, 0.0), pt(0.5, 0.667, 0.0, 0.0)]
};

/// The points the master `id` has on a US page where they differ from the metric ones.
fn us_points(id: &str) -> Option<&'static [Point]> {
    Some(match id {
        "cabinets-classic.base-corner" => &US_CORNER_POINTS,
        "crime-scene-outdoor.intersection" => &US_INTERSECTION_POINTS,
        _ => return None,
    })
}

/// The figure the master `id` wears on a US page where it differs from the metric one.
fn us_figure(id: &str) -> Option<&'static [PathSpec]> {
    Some(match id {
        "cabinets.track-45-deg" | "cabinets-classic.track-45-deg" => &looks::L_CAB_TRACK_45_US,
        "cabinets-classic.base-corner" => &looks::L_CAB_CORNER_CUT,
        "cubicles.corner-surface" => &looks::L_SURFACE_CUBICLES_US,
        "cubicles-classic.corner-surface" | "office-furniture-classic.corner-surface" => &looks::L_SURFACE_CLASSIC_US,
        "cubicles-classic.curved-panel" => &looks::L_CURVED_PANEL,
        _ => return None,
    })
}

/// Puts `sections` where the sections named `name` stand.
fn replace(sheet: &mut Sheet, name: &str, sections: Vec<Section>) {
    let at = sheet.sections.iter().position(|section| section.name.as_str() == name).unwrap_or(sheet.sections.len());
    sheet.remove_sections(|section| section.name.as_str() == name);
    for (number, section) in sections.into_iter().enumerate() {
        sheet.insert_section(at.saturating_add(number), Arc::new(section));
    }
}

/// Gives the master's shape its US figure and points and, for the Track 45 deg., the mirroring it is dropped with. The older Track loses the handle of its words.
pub(super) fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    let mirrored = matches!(spec.id, "cabinets.track-45-deg" | "cabinets-classic.track-45-deg");
    let us = units == Units::Us;
    let (figure, points) = (us_figure(spec.id).filter(|_| us), us_points(spec.id).filter(|_| us));
    if !mirrored && figure.is_none() && points.is_none() {
        return;
    }
    let size = spec.size_in(units);
    let sheet = Arc::make_mut(&mut shape.sheet);
    if mirrored {
        put(&mut sheet.cells, "FlipX", plain(1.0));
    }
    if let Some(paths) = figure {
        replace(sheet, "Geometry", path_sections(&spec_paths(paths), size, Factor::Shape));
    }
    if let Some(points) = points {
        // The points are shares of the box, which the ratios of a US box to a metric one leave as they are.
        replace(sheet, "Connection", vec![connection_section(points, size, Factor::Shape, (1.0, 1.0))]);
    }
    // The older Track 45 deg. has the width handle alone. Its words stay where the handle of the words placed them, so the handle goes after the words are placed.
    if spec.id == "cabinets-classic.track-45-deg"
        && let Ok(controls) = sheet.section_mut(&SectionKey::new("Control", None))
    {
        controls.retain_rows(|row| row.name.as_deref() != Some("Row_2"));
    }
}
