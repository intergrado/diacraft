//! Which paths share a layer.

use super::super::file::read;
use super::*;

const BODY: &str = "M 10 10 H 90 V 90 H 10 Z";
const DOOR: &str = "M 30 30 H 60 V 60 H 30 Z";

/// The layers of a drawing of `paths` in a box of 100 by 100, as the places of their paths, and the fills found to show nothing.
fn layered(paths: &str) -> (Vec<Vec<usize>>, Vec<usize>) {
    let drawing = read(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">{paths}</svg>"#).as_bytes()).unwrap();
    let layers = of(&drawing).iter().map(|layer| layer.parts.iter().map(|part| part.at).collect()).collect();
    (layers, drawing.parts.iter().filter(|part| part.unseen_fill).map(|part| part.at).collect())
}

fn outline(d: &str) -> String {
    format!(r#"<path class="outline" d="{d}" fill="white" stroke="black"/>"#)
}

fn line(d: &str, width: f64) -> String {
    format!(r#"<path class="line" d="{d}" fill="none" stroke="black" stroke-width="{width}"/>"#)
}

fn solid(d: &str) -> String {
    format!(r#"<path class="solid" d="{d}" fill="black" stroke="none"/>"#)
}

#[test]
fn a_detail_on_the_body_is_drawn_as_a_line_in_the_layer_of_the_body() {
    assert_eq!(layered(&(outline(BODY) + &outline(DOOR))), (vec![vec![0, 1]], vec![1]));
}

#[test]
fn a_part_that_hangs_over_the_edge_of_the_body_is_a_layer_over_it() {
    assert_eq!(layered(&(outline(BODY) + &outline("M 70 70 H 98 V 98 H 70 Z"))), (vec![vec![0], vec![1]], vec![]));
}

#[test]
fn a_part_that_hides_a_line_of_the_body_is_a_layer_over_it() {
    let hiding = outline(BODY) + &line("M 20 45 H 80", 1.0) + &outline(DOOR);
    assert_eq!(layered(&hiding), (vec![vec![0, 1], vec![2]], vec![]));
}

#[test]
fn two_parts_side_by_side_share_a_layer_and_so_do_faces_that_share_an_edge() {
    let faces = outline("M 10 10 H 50 V 90 H 10 Z") + &outline("M 50 10 H 90 V 90 H 50 Z");
    assert_eq!(layered(&faces), (vec![vec![0, 1]], vec![]));
}

#[test]
fn a_solid_part_and_a_heavier_line_are_layers_of_their_own() {
    let drawing = outline(BODY) + &line("M 20 80 H 80", 3.0) + &solid(DOOR) + &line("M 20 20 H 80", 1.0);
    // The solid part takes the line's colour, and the thin line at the back goes with the body.
    assert_eq!(layered(&drawing).0, vec![vec![0, 3], vec![1, 2]]);
}

#[test]
fn a_path_does_not_slip_under_what_it_covers() {
    let drawing = outline(BODY) + &solid(DOOR) + &line("M 20 45 H 80", 1.0);
    assert_eq!(layered(&drawing).0, vec![vec![0], vec![1, 2]], "the line crosses the solid part and is drawn over it");
}

#[test]
fn a_width_nobody_can_tell_apart_is_the_shapes_own_line() {
    assert_eq!(layered(&(outline(BODY) + &line("M 20 45 H 80", 1.1))).0, vec![vec![0, 1]]);
}
