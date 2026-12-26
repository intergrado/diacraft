use super::*;

fn hex(text: &str) -> Rgba {
    Rgba::from_hex(text).unwrap()
}

/// The colours of `list` that the letters on them are not `expected` on.
fn wrong(list: &[&str], expected: Rgba) -> Vec<String> {
    list.iter().filter(|ground| letters_on(hex(ground)) != expected).map(|ground| (*ground).to_owned()).collect()
}

#[test]
fn letters_are_white_on_a_ground_of_little_light_and_black_on_the_others() {
    let dark = ["#000000", "#000080", "#ff0000", "#0000ff", "#008080", "#808080", "#9e9e9e", "#00b800", "#729fce"];
    let light = ["#9f9f9f", "#00b900", "#ff8000", "#ffcc99", "#ffffff"];
    assert_eq!(wrong(&dark, Rgba::WHITE), Vec::<String>::new());
    assert_eq!(wrong(&light, Rgba::BLACK), Vec::<String>::new());
}

#[test]
fn the_default_fill_of_libreoffice_alone_has_black_letters_among_its_neighbours() {
    assert_eq!(letters_on(hex("#729fcf")), Rgba::BLACK);
    assert_eq!(wrong(&["#719fcf", "#739fcf", "#729ecf", "#729fce", "#729fd0"], Rgba::WHITE), Vec::<String>::new());
}

#[test]
fn how_see_through_a_ground_is_does_not_change_the_letters_on_it() {
    assert_eq!(letters_on(hex("#000080").with_alpha(0)), Rgba::WHITE);
    assert_eq!(letters_on(hex("#729fcf").with_alpha(10)), Rgba::BLACK);
}

#[test]
fn the_middle_of_two_colours_is_rounded_half_up() {
    assert_eq!(middle_of(hex("#646464"), hex("#d8d8d8")), hex("#9e9e9e"));
    assert_eq!(middle_of(hex("#646464"), hex("#d9d9d9")), hex("#9f9f9f"));
    assert_eq!(middle_of(hex("#3d3d3d"), Rgba::WHITE), hex("#9e9e9e"));
    assert_eq!(middle_of(Rgba::WHITE, Rgba::WHITE), Rgba::WHITE);
}

#[test]
fn a_see_through_ground_is_mixed_with_white_and_the_fraction_is_dropped() {
    assert_eq!(over_white(Rgba::BLACK, 0.38), hex("#9e9e9e"));
    assert_eq!(over_white(Rgba::BLACK, 0.37), hex("#a0a0a0"));
    assert_eq!(over_white(hex("#123456"), 1.0), hex("#123456"));
    assert_eq!(over_white(hex("#123456"), 0.0), Rgba::WHITE);
    assert_eq!(over_white(Rgba::WHITE, 0.38), Rgba::WHITE);
}

#[test]
fn an_opacity_that_is_no_share_is_the_nearest_one() {
    assert_eq!(over_white(hex("#123456"), 7.0), hex("#123456"));
    assert_eq!(over_white(hex("#123456"), -1.0), Rgba::WHITE);
    assert_eq!(over_white(hex("#123456"), f64::NAN), hex("#123456"));
}
