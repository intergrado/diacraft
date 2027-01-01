//! The five per-stencil checks (`stencils2_support.rs`), for the Embellishments (`embellishments`): each loops over the masters of `builtin_stencil("embellishments")`.
//! None is a connector, so the glue check has nothing to glue.

use diacraft_testkit_base::parts::Part;

use crate::stencil::families::stencils2_support as support;

#[test]
fn every_master_of_embellishments_is_dropped_labelled_resized_turned_copied_undone_and_redone() {
    support::drop_edit_undo("embellishments");
}

#[test]
fn every_master_of_embellishments_draws_with_nothing_skipped_and_its_ink_inside_its_box() {
    support::render_inside_its_box_with_label("embellishments", crate::stencil::families::embellishments::fitting_label);
}

fn every_master_of_embellishments_round_trips_through_vsdx_odg_and_diacraft_and_saves_again_as_no_edit(part: Part) {
    // Nacre Clasp and Paper Burr, whose group is turned, are written as any other.
    let approximated = support::round_trips_in_part("embellishments", part);
    assert_eq!(support::masters_of("embellishments").len(), 41);
    eprintln!("embellishments: written as a rectangle for other programs in an .odg: {approximated:?}");
}

diacraft_testkit_base::in_parts!(
    every_master_of_embellishments_round_trips_through_vsdx_odg_and_diacraft_and_saves_again_as_no_edit: part_1, part_2, part_3, part_4
);

#[test]
fn the_masters_of_embellishments_keep_their_literal_inks_under_three_themes() {
    support::theme("embellishments");
}
