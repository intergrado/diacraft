//! What the appliances, cabinets and coat bar that drew like a neighbor show now, each in the state it drops in, and what tells each from the neighbor.
//!
//! Places are shares of the box from its lower left corner.

use serde_json::json;

use super::shell_and_office::{Dropped, assert_mirrored};

const BOTH_APPLIANCES: [&str; 2] = ["appliances", "appliances-classic"];

/// The four places where a ring about `centre` with the radii `radii` reaches farthest.
fn round(shape: &Dropped, centre: (f64, f64), radii: (f64, f64)) {
    let ((x, y), (rx, ry)) = (centre, radii);
    for at in [(x - rx, y), (x + rx, y), (x, y + ry), (x, y - ry)] {
        shape.through(at);
    }
    shape.clear((x, y));
}

#[test]
fn a_built_in_refrigerator_has_two_doors_in_front_and_no_long_stroke_on_its_face() {
    let fridge = Dropped::new("appliances", "built-in-refrg");
    fridge.line((0.0, 0.2), (1.0, 0.2));
    fridge.line((0.5, 0.0), (0.5, 0.2));
    // The upright stroke of the Refrigerator is missing.
    fridge.clear((0.75, 0.65));
    fridge.clear((0.5, 0.6));
}

#[test]
fn a_classic_built_in_refrigerator_has_one_long_upright_stroke_and_no_door_line() {
    let fridge = Dropped::new("appliances-classic", "built-in-refrg");
    fridge.line((0.5, 0.12), (0.5, 0.88));
    fridge.clear((0.25, 0.12));
    fridge.clear((0.25, 0.2));
}

#[test]
fn a_built_in_oven_has_a_window_over_its_door_line() {
    let oven = Dropped::new("appliances", "built-in-oven");
    oven.line((0.0, 0.2), (1.0, 0.2));
    oven.block(0.18, 0.4, 0.82, 0.8);
}

#[test]
fn a_dishwasher_has_three_racks_over_its_door_line() {
    let washer = Dropped::new("appliances", "dishwasher");
    washer.line((0.0, 0.2), (1.0, 0.2));
    washer.block(0.1, 0.62, 0.9, 0.9);
    washer.block(0.1, 0.3, 0.45, 0.52);
    washer.block(0.55, 0.3, 0.9, 0.52);
}

#[test]
fn a_trash_compactor_has_a_ram_mark_over_its_door_line() {
    let compactor = Dropped::new("appliances", "trash-compactor");
    compactor.line((0.0, 0.2), (1.0, 0.2));
    compactor.line((0.25, 0.75), (0.5, 0.45));
    compactor.line((0.5, 0.45), (0.75, 0.75));
    // The mark is open: it closes no area.
    compactor.clear((0.5, 0.75));
}

#[test]
fn a_food_cooler_has_a_long_stroke_across_its_face_under_the_lid_line() {
    for stencil in BOTH_APPLIANCES {
        let cooler = Dropped::new(stencil, "food-cooler");
        cooler.line((0.0, 0.2), (1.0, 0.2));
        cooler.line((0.0, 0.6), (1.0, 0.6));
        Dropped::new(stencil, "chest-freezer").clear((0.5, 0.6));
    }
}

#[test]
fn a_vending_machine_has_a_long_stroke_across_its_face_beside_its_panel() {
    for stencil in BOTH_APPLIANCES {
        let machine = Dropped::new(stencil, "vending-machine");
        machine.line((0.75, 0.0), (0.75, 1.0));
        machine.line((0.0, 0.3), (0.75, 0.3));
        machine.clear((0.9, 0.3));
        Dropped::new(stencil, "microwave").clear((0.4, 0.3));
    }
}

#[test]
fn a_media_player_has_a_long_level_stroke_that_the_tower_speaker_lacks() {
    let player = Dropped::new("appliances", "media-player");
    player.line((0.2, 0.5), (0.8, 0.5));
    let speaker = Dropped::new("appliances", "tower-speaker");
    speaker.clear((0.5, 0.5));
}

#[test]
fn a_tower_speaker_has_a_large_cone_under_a_small_one() {
    let speaker = Dropped::new("appliances", "tower-speaker");
    round(&speaker, (0.5, 0.33), (0.32, 0.23));
    round(&speaker, (0.5, 0.78), (0.18, 0.13));
}

#[test]
fn a_classic_dishwasher_has_an_upright_stroke_on_its_left_that_the_wall_oven_lacks() {
    let washer = Dropped::new("appliances-classic", "dishwasher");
    washer.line((0.0, 0.12), (1.0, 0.12));
    washer.line((0.2, 0.35), (0.2, 0.65));
    Dropped::new("appliances-classic", "wall-oven").clear((0.2, 0.5));
}

#[test]
fn a_classic_wall_oven_has_two_knobs_behind_its_door_line() {
    let oven = Dropped::new("appliances-classic", "wall-oven");
    oven.line((0.0, 0.2), (1.0, 0.2));
    round(&oven, (0.3, 0.74), (0.09, 0.1));
    round(&oven, (0.7, 0.74), (0.09, 0.1));
}

#[test]
fn a_classic_refuse_compactor_has_a_heavier_closed_outline() {
    let compactor = Dropped::new("appliances-classic", "refuse-compactor");
    compactor.block(0.18, 0.12, 0.82, 0.88);
    assert!(!Dropped::new("appliances-classic", "dishwasher").has_box(0.18, 0.12, 0.82, 0.88), "the Dishwasher has one outline");
}

#[test]
fn a_classic_stacked_washer_dryer_is_one_machine_over_another_each_with_a_round_door() {
    let stacked = Dropped::new("appliances-classic", "stacked-w-d");
    stacked.line((0.222, 0.5), (0.778, 0.5));
    for middle in [0.23, 0.711] {
        round(&stacked, (0.5, middle), (0.161, 0.161));
        round(&stacked, (0.5, middle), (0.125, 0.125));
    }
    // A bar for the controls over each door.
    stacked.line((0.285, 0.441), (0.374, 0.441));
    stacked.line((0.285, 0.922), (0.374, 0.922));
    Dropped::new("appliances-classic", "washing-machine").clear((0.44, 0.9));
}

#[test]
fn a_classic_tumble_dryer_has_one_drum_and_an_upright_stroke_on_its_right() {
    let dryer = Dropped::new("appliances-classic", "tumble-dryer");
    round(&dryer, (0.42, 0.5), (0.28, 0.33));
    dryer.line((0.86, 0.35), (0.86, 0.65));
    Dropped::new("appliances-classic", "washing-machine").clear((0.86, 0.5));
}

#[test]
fn a_utility_cabinet_has_a_heavier_closed_outline_than_a_base_cabinet() {
    let cabinet = Dropped::new("cabinets-classic", "utility-cabinet-1");
    cabinet.line((0.0, 0.1), (1.0, 0.1));
    cabinet.block(0.2, 0.2, 0.8, 0.9);
    assert!(!Dropped::new("cabinets-classic", "base-1").has_box(0.2, 0.2, 0.8, 0.9), "Base 1 has one outline");
}

#[test]
fn flip_depth_turns_the_new_utility_cabinet() {
    let mut cabinet = Dropped::new("cabinets-classic", "utility-cabinet-1");
    cabinet.block(0.2, 0.2, 0.8, 0.9);
    let (before, pin) = (cabinet.on_page(), cabinet.cell("PinY"));
    cabinet.run("shape.run_action", json!({"row": "FlipDepth"}));
    assert_eq!(cabinet.cell("FlipY"), 1.0, "Flip Depth");
    assert_mirrored(&before, &cabinet.on_page(), pin, false, &cabinet.name);
}

#[test]
fn a_classic_track_end_bevel_has_a_long_level_stroke_that_the_base_end_angle_lacks() {
    let track = Dropped::new("cabinets-classic", "track-end-bevel");
    track.line((0.1, 0.2), (0.9, 0.2));
    track.line((1.0, 1.0), (0.0, 0.4));
    Dropped::new("cabinets-classic", "base-end-angle").clear((0.5, 0.2));
}

#[test]
fn a_track_end_bevel_is_cut_into_three_areas() {
    let track = Dropped::new("cabinets", "track-end-bevel");
    track.line((1.0, 1.0), (0.0, 0.4));
    track.line((0.35, 0.0), (0.35, 0.61));
    track.line((0.65, 0.0), (0.65, 0.79));
}

#[test]
fn a_coat_bar_shelf_is_cut_into_four_areas_and_has_no_upright_stroke() {
    let shelf = Dropped::new("cubicles-classic", "susp-coat-bar-shelf");
    for height in [0.25, 0.5, 0.75] {
        shelf.line((0.0, height), (1.0, height));
    }
    shelf.clear((0.5, 0.125));
    Dropped::new("cubicles-classic", "work-surface").clear((0.5, 0.5));
}
