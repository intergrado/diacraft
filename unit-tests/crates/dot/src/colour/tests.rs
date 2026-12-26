use diacraft_color::Rgba;

use super::{Paint, Scheme, hex, hsv_to_rgb, read};

fn x11(text: &str) -> Option<(Paint, bool)> {
    read(text, Scheme::X11)
}

fn colour(r: u8, g: u8, b: u8) -> Option<(Paint, bool)> {
    Some((Paint::Colour(Rgba::rgb(r, g, b)), false))
}

/// The forms.
#[test]
fn every_form_of_a_colour_is_read() {
    assert_eq!(x11("#ff000080"), Some((Paint::Colour(Rgba::rgba(255, 0, 0, 128)), false)));
    assert_eq!(x11("#F00"), colour(255, 0, 0));
    assert_eq!(x11("#ff 00 00"), colour(255, 0, 0));
    assert_eq!(x11("0.000 1.000 1.000"), colour(255, 0, 0));
    assert_eq!(x11("0.5,1,0.5"), colour(0, 128, 128));
    assert_eq!(x11("0.5, 1 , 0.5, 0"), Some((Paint::Colour(Rgba::rgba(0, 128, 128, 0)), false)));
    assert_eq!(x11("gray"), colour(0xc0, 0xc0, 0xc0));
    assert_eq!(x11("green"), colour(0, 255, 0));
    assert_eq!(x11("/svg/green"), colour(0, 128, 0));
    assert_eq!(x11("/green"), colour(0, 255, 0));
    assert_eq!(x11("/x11/Green"), colour(0, 255, 0));
    for nothing in ["transparent", "none", "INVIS"] {
        assert_eq!(x11(nothing), Some((Paint::Nothing, false)), "{nothing}");
    }
}

#[test]
fn a_name_is_looked_up_in_the_scheme_the_file_names() {
    let svg = Scheme::of(Some("SVG"));
    assert_eq!(read("green", svg), colour(0, 128, 0));
    assert_eq!(read("//green", svg), colour(0, 128, 0));
    assert_eq!(read("/green", svg), colour(0, 255, 0));
    assert_eq!(read("rebeccapurple", svg), None);
    let other = Scheme::of(Some("oranges9"));
    assert_eq!(read("7", other), None);
    assert_eq!(read("#102030", other), colour(16, 32, 48), "a colour in digits is in no scheme");
    assert_eq!(read("transparent", other), Some((Paint::Nothing, false)));
    assert_eq!(x11("/blues9/3"), None);
    assert_eq!(Scheme::of(Some("")), Scheme::X11);
}

#[test]
fn the_first_colour_of_a_list_is_used_and_the_list_is_told() {
    let red = Some((Paint::Colour(Rgba::rgb(255, 0, 0)), true));
    for list in ["red:blue", "red;0.5:blue", "red;0.3", "#f00:x"] {
        assert_eq!(x11(list), red, "{list}");
    }
    assert_eq!(x11(":blue"), None);
}

#[test]
fn what_is_no_colour_is_none() {
    for none in [
        "",
        "#",
        "#ff",
        "#ffff",
        "#fffff",
        "#ff00f",
        "#gg0000",
        "#f f f",
        "#ff0000000",
        "#ff00000000",
        "nosuchcolour",
        "light grey",
        "1",
        "1 1",
        "2 1 1",
        "-0.1 1 1",
        "0.1 0.2 0.3 0.4 0.5",
        "0.1x0.2 0.3",
        "/",
        "//",
        "/svg",
        "\u{e9}",
        "#\u{e9}00",
    ] {
        assert_eq!(x11(none), None, "{none}");
    }
    assert_eq!(x11(&"#".repeat(1 << 20)), None);
}

#[test]
fn hexadecimal_pairs_are_channels() {
    assert_eq!(hex(b"0a1B2c"), Some(Rgba::rgb(10, 27, 44)));
    assert_eq!(hex(b" 0a 1B\t2c 03 "), Some(Rgba::rgba(10, 27, 44, 3)));
    assert_eq!(hex(b"0 a1B2c"), None);
}

#[test]
fn the_six_sectors_of_the_hue_give_the_primaries_and_the_mixes() {
    let sixths = [[255, 0, 0], [255, 255, 0], [0, 255, 0], [0, 255, 255], [0, 0, 255], [255, 0, 255], [255, 0, 0]];
    for (place, wanted) in sixths.into_iter().enumerate() {
        let share = f64::from(u32::try_from(place).unwrap_or(u32::MAX)) / 6.0;
        assert_eq!(hsv_to_rgb(share, 1.0, 1.0), wanted, "{place} sixths");
    }
    assert_eq!(hsv_to_rgb(0.3, 0.0, 0.5), [128, 128, 128]);
}

#[test]
fn transparency_has_three_places() {
    assert_eq!([255, 128, 0].map(|a| Rgba::rgba(1, 2, 3, a).transparency()), [0.0, 0.498, 1.0]);
}
