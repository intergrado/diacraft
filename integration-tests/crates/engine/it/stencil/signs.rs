//! Signs and map marks stay as they are drawn under every theme and variant, the markings of a car park keep the colours their row names, and a colour that a person gives one is kept
//! (`stencil/master_parts/own_look.rs`).

use diacraft_engine::Session;
use diacraft_engine::formatting::{Rgb, look_of};
use serde_json::json;

use crate::draw::group::group::render;
use crate::draw::shapes::edit::id_of;
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, run};

/// Signs and marks of each make, two or more of every stencil that stays as it is drawn: one shape with a filled body, a drawing on members, a drawing in several inks, a ring that is open, a mark with no
/// frame, a sign with words, a shape along a line.
const SIGNS: [&str; 16] = [
    "directional-map-3d.block-1",
    "directional-map-3d.car-1",
    "landmark-shapes.scale",
    "metro-shapes.station",
    "metro-shapes.transfer-station",
    "recreation-shapes.hiking",
    "recreation-shapes.kayaking",
    "road-shapes.corner",
    "road-shapes.roundabout",
    "symbols.airport",
    "symbols.coffee",
    "symbols.no-sign",
    "transportation-shapes.motorway",
    "transportation-shapes.route-number-1",
    "transportation-shapes.stop",
    "ui-cursors.background",
];

/// The variants of a theme: the second lays gradients over the fills, the fourth shadows.
const VARIANTS: std::ops::Range<u32> = 0..4;

fn drop_sign(s: &mut Session, sign: &str) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": sign, "page": 1, "x": 4.0, "y": 4.0})))
}

fn take_theme(s: &mut Session, theme: &str, variant: u32) {
    run(s, "theme.apply", json!({"theme": theme}));
    run(s, "theme.variant", json!({"variant": variant}));
}

fn picture(s: &Session) -> Vec<u8> {
    render(s).rgba_premul
}

/// The picture of `sign` alone on a page with no theme.
fn plain(sign: &str) -> Vec<u8> {
    let mut s = blank_session();
    drop_sign(&mut s, sign);
    picture(&s)
}

#[test]
fn a_sign_looks_the_same_under_every_theme_and_variant() {
    let mut changed = Vec::new();
    for sign in SIGNS {
        let before = plain(sign);
        for theme in ["tidepool", "cinderglow"] {
            for variant in VARIANTS {
                let mut s = blank_session();
                take_theme(&mut s, theme, variant);
                drop_sign(&mut s, sign);
                if picture(&s) != before {
                    changed.push(format!("{sign} dropped under {theme} {variant}"));
                }
                let mut s = blank_session();
                drop_sign(&mut s, sign);
                take_theme(&mut s, theme, variant);
                if picture(&s) != before {
                    changed.push(format!("{sign} before {theme} {variant} came"));
                }
            }
        }
    }
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

/// A shape of another stencil on the same page does take the theme: the page has one.
#[test]
fn a_shape_beside_the_signs_follows_the_theme() {
    let of = |theme: bool| {
        let mut s = blank_session();
        if theme {
            take_theme(&mut s, "tidepool", 0);
        }
        run(&mut s, "shape.drop", json!({"master": "landmark-shapes.bus", "page": 1, "x": 4.0, "y": 4.0}));
        picture(&s)
    };
    assert_ne!(of(false), of(true));
}

#[test]
fn a_colour_that_a_person_gives_a_sign_is_kept_when_a_theme_comes() {
    for sign in SIGNS {
        let mut s = blank_session();
        let id = drop_sign(&mut s, sign);
        run(&mut s, "shape.format", json!({"ids": [id], "fill": "#ff8080", "line": "#004080"}));
        let coloured = picture(&s);
        assert_ne!(coloured, plain(sign), "{sign} takes the colours");
        for variant in VARIANTS {
            take_theme(&mut s, "tidepool", variant);
            assert_eq!(picture(&s), coloured, "{sign} under the variant {variant}");
        }
    }
}

/// The curbs and islands of a car park have black lines under a theme. The older second island stays white, the two current islands keep their hatch, black on white, and the fill of a curb or a
/// crossing follows the theme, as their rows say.
#[test]
fn a_marking_of_a_car_park_keeps_its_lines_and_its_fill_where_its_row_does() {
    let looks = |theme: Option<&str>, marking: &str| {
        let mut s = blank_session();
        if let Some(theme) = theme {
            take_theme(&mut s, theme, 1);
        }
        let id = drop_sign(&mut s, marking);
        let look = look_of(s.document().unwrap(), 1, &[id]).unwrap().remove(0);
        (look.line, look.fill, look.fx.fill_pattern, look.fx.fill_background)
    };
    let (black, white) = (Some(Rgb(0, 0, 0)), Some(Rgb(255, 255, 255)));
    for theme in ["tidepool", "cinderglow"] {
        let (line, fill, ..) = looks(Some(theme), "parking-roads-classic.end-island-2");
        assert_eq!((line, fill), (black, white), "the older second end island under {theme}");
        // Of a hatch the fill is the colour of its marks, and the white lies between them.
        for marking in ["parking-roads.end-island-1", "parking-roads.end-island-2"] {
            assert_eq!(looks(Some(theme), marking), (black, black, 2, white), "{marking} under {theme}");
        }
        for marking in ["parking-roads.curb-with-ramp", "parking-roads.intersection", "parking-roads.corner-curb-1"] {
            let (line, fill, ..) = looks(Some(theme), marking);
            assert_eq!(line, black, "{marking} under {theme}");
            assert_ne!(fill, white, "{marking} under {theme} takes its fill");
        }
    }
}

#[test]
fn a_sign_in_a_file_opened_again_still_takes_no_theme() {
    let dir = Dir::new();
    for sign in SIGNS {
        for ending in ["vsdx", "odg", "diacraft"] {
            let mut s = blank_session();
            drop_sign(&mut s, sign);
            let path = dir.path(&format!("{sign}.{ending}"));
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut s = opened(&path);
            let before = picture(&s);
            take_theme(&mut s, "tidepool", 1);
            assert_eq!(picture(&s), before, "{sign} from .{ending}");
        }
    }
}
