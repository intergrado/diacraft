//! The masters that a theme leaves alone say so themselves: signs and map marks on each of their shapes, the markings of a car park for the cells their row names.

use diacraft_doc::Value;

use super::*;
use crate::stencil::meta::Units;
use crate::stencil::{all_masters, build_master_in, find_any};

/// The fill of a curb.
const CURB: &str = "THEMEVAL(\"FillColor\",RGB(191,191,191))";

fn built(id: &str) -> Shape {
    let master = build_master_in(find_any(id).unwrap_or_else(|| panic!("no master {id}")), 1, Units::Us);
    Shape::clone(master.shapes.get(0).unwrap())
}

fn number(shape: &Shape, name: &str) -> Option<f64> {
    shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number)
}

fn formula<'a>(shape: &'a Shape, name: &str) -> Option<&'a str> {
    shape.sheet.cell(name).and_then(|cell| cell.formula.text())
}

/// Whether `shape` and every member of it hold the locks and select no theme.
fn holds_all(shape: &Shape) -> bool {
    LOCKS.iter().all(|name| number(shape, name) == Some(1.0))
        && SELECTORS.iter().all(|name| number(shape, name) == Some(0.0))
        && shape.children.iter().all(|member| holds_all(member))
}

#[test]
fn every_sign_and_map_mark_and_each_of_its_members_selects_no_theme_and_locks_it() {
    for (stencil, count) in STENCILS.into_iter().zip([39, 8, 14, 34, 28]) {
        let marks: Vec<_> = all_masters().filter(|spec| spec.id.split_once('.').is_some_and(|(of, _)| of == stencil)).map(|spec| spec.id).collect();
        assert_eq!(marks.len(), count, "{stencil}");
        for id in marks {
            assert!(holds_all(&built(id)), "{id}");
        }
    }
    for id in MASTERS {
        assert!(holds_all(&built(id)), "{id}");
    }
}

#[test]
fn a_marking_of_a_car_park_holds_the_colours_that_its_row_keeps_and_no_lock() {
    let mut looked = 0;
    for stencil in PARKING {
        for (names, fill) in [(&LINES_AND_FILL[..], true), (&LINES[..], false)] {
            // The older file has two corner curbs.
            for spec in names.iter().filter_map(|name| find_any(&format!("{stencil}.{name}"))) {
                let shape = built(spec.id);
                assert_eq!(formula(&shape, "LineColor"), Some("RGB(0,0,0)"), "{}", spec.id);
                // A curb names the gray it takes where the page has no theme and a hatched island the black of its lines; the other markings of `LINES` name no fill.
                let current = stencil == "parking-roads";
                let gray = (current
                    && ["corner-curb-1", "corner-curb-3", "curb-with-ramp", "intersection"].iter().any(|name| spec.id.ends_with(name)))
                .then_some(CURB);
                let hatched = current && (spec.id.ends_with("end-island-1") || spec.id.ends_with("end-island-2"));
                let own = if hatched { Some("RGB(0,0,0)") } else { gray };
                let white = fill && !hatched;
                assert_eq!(formula(&shape, "FillForegnd"), if white { Some("RGB(255,255,255)") } else { own }, "{}", spec.id);
                assert_eq!(number(&shape, "LockThemeColors"), None, "{}: its words follow the theme", spec.id);
                looked += 1;
            }
        }
    }
    assert_eq!(looked, 27);
}

#[test]
fn a_master_of_another_stencil_follows_the_theme() {
    for id in ["landmark-shapes.bus", "servers-3d.web-server", "parking-roads.zebra-crossing"] {
        let mut shape = built(id);
        let before = shape.clone();
        keep(id, &mut shape);
        assert_eq!(shape, before, "{id}");
        assert_eq!(number(&shape, "LockThemeColors"), None, "{id}");
        assert_eq!(formula(&shape, "LineColor"), None, "{id}");
    }
}
