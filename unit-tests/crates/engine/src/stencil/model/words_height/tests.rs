use diacraft_doc::{CellAddr, Lookup};

use super::*;
use crate::stencil::meta::Units;
use crate::stencil::{build_master_in, find_master};

/// The formula of the height of the master `id` on a page of `units`.
fn height(id: &str, units: Units) -> String {
    let master = build_master_in(find_master(id).unwrap(), 1, units);
    let Lookup::Found(cell) = master.shapes.get(0).unwrap().sheet.lookup(&CellAddr::direct("Height")) else { panic!("{id} holds no height") };
    cell.formula.text().unwrap_or_default().to_owned()
}

#[test]
fn the_masters_that_hold_words_in_their_box_are_never_lower_than_them() {
    for units in [Units::Metric, Units::Us] {
        for (id, _) in &MASTERS {
            let held = height(id, units);
            assert!(held.starts_with("BOUND(") && held.contains("TEXTHEIGHT(") && held.ends_with(&format!(",{MOST})")), "{id}: {held}");
        }
    }
}

/// The name of an Activity box stands in a member whose block takes seven tenths of the height. It is a field, so it is measured without asking `SHAPETEXT`, which says nothing of one.
#[test]
fn an_activity_box_reads_the_words_of_its_name_member() {
    let held = height("idef0.activity-box", Units::Us);
    assert!(held.contains("TEXTHEIGHT(Sheet.7!TheText,Sheet.7!Width)/0.7") && !held.contains("SHAPETEXT"), "{held}");
}

/// A box whose height is one in the drawing holds a `LockHeight`, so a drop beyond the range keeps its formula: the formula reads the factor of the drop.
#[test]
fn a_height_in_the_drawing_is_written_times_the_factor_of_a_drop() {
    for (id, held) in [("idef0.activity-box", "0.75 in"), ("space-plan-resources.asset", "0.166666667 in")] {
        let formula = height(id, Units::Us);
        assert!(formula.starts_with(&format!("BOUND({held}*IF(DropOnPageScale>0,DropOnPageScale,1),0,FALSE,")), "{id}: {formula}");
    }
}

/// The height of a Note of UML is a length on paper, so the least the bound lets through is the height of its words and what a resize writes over is that formula.
#[test]
fn a_note_of_uml_holds_its_height_on_paper_within_the_bound() {
    for (units, held) in [(Units::Metric, "9 mm"), (Units::Us, "0.3125 in")] {
        let formula = height("uml-class.note", units);
        assert!(formula.starts_with(&format!("BOUND({held}*ThePage!DrawingScale/ThePage!PageScale,0,FALSE,")), "{}: {formula}", units.word());
    }
}

#[test]
fn any_other_master_is_left_as_it_is() {
    assert_eq!(height("space-plan-resources.space", Units::Us), "");
}
