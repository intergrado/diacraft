//! What the shop floor machines and the access control symbols that drew like a neighbor show now, each in the state it drops in.
//!
//! Places are shares of the box from its lower left corner.

use super::shell_and_office::Dropped;

fn machine(master: &str) -> Dropped {
    Dropped::new("shop-floor-machines", master)
}

fn access(master: &str) -> Dropped {
    Dropped::new("alarm-access-control", master)
}

/// The letter C of the mount type, which a Keypad device and a Card reader with keypad keep in the upper right corner: its top runs from `right` to `left` of the box and its side stands
/// at `side`. The letter is as wide on both, so its shares differ with the box.
fn keeps_its_mount_letter(shape: &Dropped, right: f64, left: f64, side: f64) {
    shape.line((right, 0.93), (left, 0.93));
    shape.line((side, 0.894), (side, 0.786));
}

/// The bodies of a camera and its lens, in the upper half.
fn has_camera(shape: &Dropped) {
    shape.block(0.16, 0.62, 0.64, 0.88);
    shape.line((0.64, 0.75), (0.84, 0.86));
    shape.line((0.64, 0.75), (0.84, 0.64));
}

/// A slot and the half of a card that hangs out of it, the stripe of the card across.
fn has_card_in_a_slot(shape: &Dropped) {
    shape.block(0.15, 0.40, 0.85, 0.46);
    shape.line((0.3, 0.40), (0.3, 0.1));
    shape.line((0.3, 0.1), (0.7, 0.1));
    shape.line((0.7, 0.1), (0.7, 0.40));
    shape.line((0.3, 0.2), (0.7, 0.2));
}

#[test]
fn a_vertical_band_saw_is_a_column_a_wheel_housing_and_a_square_table_with_its_blade() {
    let saw = machine("vert-band-saw");
    saw.block(0.2, 0.66, 0.8, 0.96);
    saw.block(0.15, 0.44, 0.85, 0.66);
    saw.block(0.03, 0.04, 0.97, 0.34);
    // 0.94 of 10.6 mm across and 0.30 of 33.7 mm from front to back: the table is square.
    saw.line((0.5, 0.14), (0.5, 0.24));
    saw.line((0.48, 0.14), (0.48, 0.24));
    saw.line((0.52, 0.14), (0.52, 0.24));
}

#[test]
fn a_turret_milling_machine_has_a_level_table_a_round_turret_and_a_slanted_ram() {
    let mill = machine("turret-milling-machine");
    mill.block(0.04, 0.06, 0.96, 0.30);
    mill.block(0.353, 0.451, 0.647, 0.909);
    // Both long sides of the ram run 30 degrees from straight across the table.
    mill.line((0.613, 0.5324), (0.722, 0.2381));
    mill.line((0.526, 0.454), (0.635, 0.1597));
}

#[test]
fn a_vertical_milling_machine_has_a_column_a_square_head_and_a_spindle_and_no_bar_across() {
    let mill = machine("vert-milling-machine");
    mill.block(0.25, 0.67, 0.75, 0.97);
    mill.block(0.12, 0.07, 0.88, 0.67);
    mill.block(0.26, 0.18, 0.74, 0.56);
    mill.block(0.404, 0.294, 0.596, 0.446);
    assert!(!mill.has_box(0.1, 0.6, 0.9, 0.8), "{}: a bar across", mill.name);
}

#[test]
fn a_drilling_machine_has_a_column_in_a_corner_an_arm_a_drill_head_and_a_plate() {
    let drill = machine("drilling-machine");
    drill.block(0.04, 0.70, 0.30, 0.96);
    drill.block(0.25, 0.04, 0.96, 0.66);
    drill.line((0.2897, 0.7793), (0.5952, 0.44));
    drill.line((0.2079, 0.7057), (0.51, 0.37));
    drill.block(0.51, 0.22, 0.73, 0.44);
    drill.block(0.57, 0.28, 0.67, 0.38);
}

#[test]
fn a_hand_roller_press_has_two_rollers_and_a_crank_with_a_round_grip() {
    let press = machine("hand-roller-press");
    press.block(0.03, 0.64, 0.80, 0.95);
    press.block(0.03, 0.05, 0.80, 0.36);
    press.line((0.80, 0.80), (0.90, 0.80));
    press.line((0.90, 0.80), (0.90, 0.415));
    press.block(0.837, 0.065, 0.963, 0.415);
}

#[test]
fn a_shearing_machine_has_a_bold_blade_over_a_sheet_three_stops_and_two_feet() {
    let shear = machine("shearing-machine");
    for y in [0.50, 0.52, 0.54] {
        shear.line((0.02, y), (0.98, y));
    }
    shear.block(0.28, 0.2, 0.72, 0.70);
    for x in [0.14, 0.45, 0.76] {
        shear.block(x, 0.84, x + 0.1, 0.97);
    }
    shear.block(0.05, 0.03, 0.17, 0.2);
    shear.block(0.83, 0.03, 0.95, 0.2);
}

#[test]
fn a_tig_welder_has_one_bottle_behind_the_box_and_a_torch_lead_that_curls_in_front() {
    let welder = machine("tig-welder");
    welder.block(0.25, 0.66, 0.75, 0.98);
    welder.block(0.1, 0.36, 0.9, 0.66);
    welder.through((0.48, 0.08));
    welder.line((0.2, 0.2), (0.36, 0.27));
    // A MIG welder has two wheels in front; this box has none.
    welder.clear((0.7, 0.32));
    machine("mig-welder").through((0.7, 0.32));
}

#[test]
fn a_keypad_device_is_twelve_keys_and_keeps_its_mount_letter() {
    let keypad = access("keypad-device");
    for y in [0.07, 0.31, 0.55, 0.79] {
        for x in [0.08, 0.33, 0.58] {
            keypad.block(x, y, x + 0.15, y + 0.14);
        }
    }
    keeps_its_mount_letter(&keypad, 0.867, 0.813, 0.786);
}

#[test]
fn a_card_reader_with_keypad_has_a_keypad_and_a_card_half_in_a_slot() {
    let reader = access("card-reader-with-keypad");
    reader.block(0.27, 0.52, 0.73, 0.93);
    reader.line((0.423, 0.52), (0.423, 0.93));
    reader.line((0.27, 0.657), (0.73, 0.657));
    reader.block(0.18, 0.34, 0.82, 0.40);
    reader.line((0.3, 0.34), (0.3, 0.08));
    reader.line((0.3, 0.08), (0.7, 0.08));
    reader.line((0.3, 0.17), (0.7, 0.17));
    keeps_its_mount_letter(&reader, 0.8724, 0.8076, 0.7752);
}

#[test]
fn a_camera_with_card_reader_has_a_card_half_in_a_slot_below_the_camera() {
    let camera = access("camera-with-card-reader");
    has_camera(&camera);
    has_card_in_a_slot(&camera);
}

#[test]
fn a_camera_with_intercom_has_a_round_speaker_and_three_sound_lines_below_the_camera() {
    let camera = access("camera-with-intercom");
    has_camera(&camera);
    camera.block(0.19, 0.108, 0.53, 0.392);
    camera.block(0.30, 0.20, 0.42, 0.30);
    camera.line((0.6, 0.25), (0.82, 0.25));
    camera.line((0.57, 0.34), (0.75, 0.42));
    camera.line((0.57, 0.16), (0.75, 0.08));
}

#[test]
fn a_camera_with_keypad_has_six_keys_below_the_camera() {
    let camera = access("camera-with-keypad");
    has_camera(&camera);
    for y in [0.08, 0.32] {
        for x in [0.15, 0.42, 0.69] {
            camera.block(x, y, x + 0.16, y + 0.14);
        }
    }
}
