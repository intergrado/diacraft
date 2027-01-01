//! A transparency as an opacity in percent, and as the alpha of a colour.
use super::*;

/// For **every** transparency from 0 to 1: the opacity is from 0 to 100 and within half a percent of what is left, and the alpha from 0 to 255 and within half a step of it.
#[kani::proof]
fn an_opacity_and_an_alpha_are_the_nearest() {
    let transparency: f64 = kani::any();
    kani::assume((0. ..=1.).contains(&transparency));
    let left = 1. - transparency;
    let percent = opacity(transparency);
    assert!(percent <= 100);
    assert!((f64::from(percent) - 100. * left).abs() <= 0.5);
    let step = alpha(transparency);
    assert!((f64::from(step) - 255. * left).abs() <= 0.5);
    kani::cover!((percent == 60) & (step == 153), "two fifths see-through");
    kani::cover!((percent == 100) & (step == 254), "nearly opaque");
}

/// For **every** number, one that is none among them: the transparency held is from 0 to 1.
#[kani::proof]
fn a_transparency_is_held_within_its_range() {
    let held = held(kani::any());
    assert!((0. ..=1.).contains(&held));
    kani::cover!((held > 0.25) & (held < 0.5), "a transparency is kept");
}

/// For **every** three numbers: the roughness is 0, 1 or 2; 0 just for a sketch that moves neither its line nor its fill, and 2 just from the middle of the two changes of its
/// amount up.
#[kani::proof]
fn a_sketch_has_one_of_three_strengths() {
    let amount: f64 = kani::any();
    let line: f64 = kani::any();
    let fill: f64 = kani::any();
    let rough = roughness(amount, line, fill);
    let of_a_scene = (amount - f64::from(tables::SKETCH_AMOUNT)).abs() < 0.5;
    assert!(rough <= 2);
    assert!((rough == 0) == ((held(line) <= 0.) & (held(fill) <= 0.)));
    assert!((rough == 2) == (held(line) >= if of_a_scene { SCENE_ROUGH_FROM } else { ROUGH_FROM }));
    kani::cover!(rough == 1, "a light sketch");
    kani::cover!(of_a_scene & (rough == 2), "a rough sketch of a scene");
    kani::cover!(!of_a_scene & (rough == 2), "a rough one of another amount");
}

/// For **every** number: a pattern is a hatch or none; a hatch is no solid fill, and one that is only near is a `hachure`.
#[kani::proof]
fn a_pattern_is_a_hatch_or_none() {
    let pattern: f64 = kani::any();
    let found = hatch(pattern);
    if let Some((style, near)) = found {
        assert!(style != FillStyle::Solid);
        assert!(!near | (style == FillStyle::Hachure));
        assert!((2. ..=16.).contains(&pattern));
        kani::cover!((style == FillStyle::CrossHatch) & !near, "a grid");
        kani::cover!((style == FillStyle::Hachure) & near, "a level line");
    }
}
