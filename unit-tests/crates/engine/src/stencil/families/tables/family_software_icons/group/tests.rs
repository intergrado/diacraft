//! The parts of a grouped software master: no part is one dot alone, and the parts still draw the whole picture.

use super::is_dot;
use super::*;
use crate::stencil::MasterSpec;
use crate::stencil::families::tables::family_software_icons::art::Pic;
use crate::stencil::families::tables::family_software_icons::{HELD, STENCILS};
use crate::stencil::family_icons::build::{bounds, closes};

/// Every grouped master of the table with its art, in DiaCraft's order.
fn grouped() -> Vec<(&'static MasterSpec, &'static Pic)> {
    STENCILS
        .iter()
        .zip(HELD.iter())
        .filter(|(_, held)| held.grouped)
        .flat_map(|(stencil, held)| stencil.masters().iter().zip(held.art.iter()))
        .collect()
}

fn pic_of(id: &str) -> &'static Pic {
    grouped().into_iter().find(|(spec, _)| spec.id == id).map(|(_, pic)| pic).unwrap_or_else(|| panic!("{id}: no grouped master"))
}

/// A figure as a string, to compare two pictures as sets of figures.
fn figure(run: &Run) -> String {
    format!("{run:?}")
}

#[test]
fn no_part_of_a_grouped_master_is_one_dot_alone() {
    let mut bad = Vec::new();
    for (spec, pic) in grouped() {
        let glyph = pic.glyph();
        for part in parts(&glyph) {
            if part.runs.len() == 1 {
                let run = &part.runs[0];
                if bounds(std::slice::from_ref(run)).is_some_and(|b| b.width() <= glyph.stroke + SAME && b.height() <= glyph.stroke + SAME) {
                    bad.push(format!("{}: {}", spec.id, part.name));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} lone dots:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn more_is_one_detail_of_three_dots_and_tag_puts_its_dot_last_in_the_outline() {
    let more_glyph = pic_of("wireframe-common-icons.more").glyph();
    let more = parts(&more_glyph);
    assert_eq!(more.iter().map(|p| p.name).collect::<Vec<_>>(), ["Detail"], "More: no Outline");
    assert_eq!(more[0].runs.len(), 3, "More: three figures in one part");
    assert!(more[0].runs.iter().all(|run| is_dot(run, more_glyph.stroke)), "More: three dots");

    let tag_glyph = pic_of("wireframe-common-icons.tag").glyph();
    let tag = parts(&tag_glyph);
    assert_eq!(tag.iter().map(|p| p.name).collect::<Vec<_>>(), ["Body", "Outline"], "Tag: no Detail");
    let outline = tag.iter().find(|p| p.name == "Outline").unwrap();
    assert_eq!(outline.runs.len(), 2, "Tag: the strokes and the dot");
    assert!(outline.runs[..outline.runs.len() - 1].iter().all(closes), "Tag: the strokes stand first");
    assert!(is_dot(outline.runs.last().unwrap(), tag_glyph.stroke), "Tag: the dot stands last");
}

#[test]
fn the_parts_of_every_grouped_master_draw_the_whole_picture_as_a_set_of_figures() {
    for (spec, pic) in grouped() {
        let glyph = pic.glyph();
        let mut before: Vec<String> = glyph.runs.iter().map(figure).collect();
        before.sort();
        let mut after: Vec<String> = parts(&glyph).iter().filter(|p| !p.body).flat_map(|p| p.runs.iter()).map(figure).collect();
        after.sort();
        assert_eq!(after, before, "{}", spec.id);
    }
}
