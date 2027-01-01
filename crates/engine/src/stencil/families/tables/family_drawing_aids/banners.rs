//! The drawings of the Banners masters (M18 of each, our own): ribbons, banners and text blocks for posters and slides. A banner is one shape whose words stand in its band.

use diacraft_doc::round6;

use super::build::Figure;
use super::looks;
use super::spec::Extra;
use crate::stencil::dress::FieldText;
use crate::stencil::family_general::figure::{Facts, Member, Path};
use crate::stencil::maths::SameMaths;
use crate::stencil::{MASTER_SHAPE_ID, MasterSpec, Units};

/// A date block's field: today's date, or a part of it (M18).
/// The master holds an empty text, which a build without a clock can work out; the drop writes the date's formula (`hooks::fields`).
pub(super) const DATE: [FieldText; 1] = [FieldText { formula: "\"\"", shown: "", char_row: 0, line_after: false }];

/// The size of the letters of the day in Date Block 1, in points.
const DAY_PT: f64 = 36.0;

/// The figures, in drawing words (shares of the box, y up).
const WORDS: [(&str, &str); 22] = [
    (
        "banners.up-ribbon",
        "G 0 0.1 0.2 0.1 0.15 0.3 0.2 0.5 0 0.5 0.05 0.3; G 1 0.1 0.8 0.1 0.85 0.3 0.8 0.5 1 0.5 0.95 0.3; G 0.15 0.35 0.85 0.35 0.85 0.95 0.15 0.95",
    ),
    ("banners.circular-banner-1", "C 0.5 0.5 0.5; G 0 0.35 1 0.35 1 0.65 0 0.65"),
    ("banners.circular-banner-2", "C 0.5 0.5 0.5; ~C 0.5 0.5 0.4"),
    ("banners.vertical-banner", "M 0 0.97 L 1 0.97; G 0.1 0.95 0.9 0.95 0.9 0.05 0.5 0.18 0.1 0.05"),
    ("banners.rounded-rectangle-banner-1", "G 0.05 0 0.95 0 1 0.15 1 0.85 0.95 1 0.05 1 0 0.85 0 0.15; ~R 0.04 0.3 0.96 0.7"),
    ("banners.rounded-rectangle-banner-2", "G 0.05 0 0.9 0 0.94 0.15 0.94 0.85 0.9 1 0.05 1 0 0.85 0 0.15; ~R 0.94 0.35 1 0.65"),
    ("banners.company-name", "R 0 0 1 0.85; S 0 0.88 1 0.88 1 1 0 1"),
    ("banners.quoted-text", "R 0 0 1 1; ~M 0.03 0.6 L 0.05 0.85 M 0.07 0.6 L 0.09 0.85"),
    ("banners.paragraph-text-1", "^R 0 0 1 1; M 0 0.75 L 1 0.75; M 0.01 0 L 0.01 0.7"),
    ("banners.paragraph-text-2", "^R 0 0 1 1; ~R 0 0.55 0.22 1; M 0.25 0.6 L 1 0.6"),
    (
        "banners.bulleted-text",
        "^R 0 0 1 1; M 0 0.8 L 1 0.8; ~C 0.04 0.6 0.012; ~C 0.04 0.4 0.012; ~C 0.04 0.2 0.012; M 0.08 0.6 L 0.9 0.6; M 0.08 0.4 L 0.9 0.4; M 0.08 0.2 L 0.9 0.2",
    ),
    (
        "banners.numbered-text",
        "^R 0 0 1 1; M 0 0.8 L 1 0.8; M 0.03 0.55 L 0.03 0.65; M 0.03 0.35 L 0.03 0.45; M 0.03 0.15 L 0.03 0.25; M 0.08 0.6 L 0.9 0.6; M 0.08 0.4 L 0.9 0.4; M 0.08 0.2 L 0.9 0.2",
    ),
    ("banners.title-block", "~R 0 0 1 1; ~R 0.02 0.05 0.98 0.95"),
    ("banners.title-and-description-block", "S 0 0 0.03 0 0.03 1 0 1; ~R 0.03 0 1 1; M 0.06 0.45 L 0.97 0.45"),
    ("banners.title-and-sub-title-block-1", "^R 0 0 1 1; S 0 0.47 0.3 0.47 0.3 0.53 0 0.53"),
    ("banners.title-and-sub-title-block-2", "R 0 0.5 1 1; S 0 0 1 0 1 0.4 0 0.4"),
    ("banners.title-and-sub-title-block-3", "^R 0 0 1 1; ~R 0 0.8 0.3 1; M 0 0.35 L 1 0.35"),
    ("banners.title-and-sub-title-block-4", "S 0 0 0.12 0 0.12 1 0 1; ~R 0.12 0 1 1"),
    ("banners.title-and-sub-title-block-5", "~R 0 0 1 1; ~R 0.03 0.06 0.97 0.94"),
    ("banners.date-block-1", "R 0 0 0.35 1; ~R 0.35 0 1 1"),
    ("banners.date-block-2", "R 0 0 1 1; S 0 0 0.04 0 0.04 1 0 1"),
    ("banners.signature-block", "^R 0 0 1 1; M 0 0.5 L 1 0.5"),
];

/// Draws a master of the stencil.
pub(super) fn draw(spec: &MasterSpec, facts: &'static Facts, _extra: &'static Extra, _units: Units, fig: &mut Figure) {
    match spec.id {
        "banners.rolled-ribbon" => rolled_ribbon(fig),
        "banners.double-folded-ribbon" => double_folded(fig),
        "banners.single-folded-ribbon" => single_folded(fig),
        "banners.badge-ribbon" => badge_ribbon(fig),
        _ => match looks::find(&WORDS, spec.id) {
            Some(text) => looks::words(fig, text),
            None => looks::plain(facts, fig),
        },
    }
    // A date block shows today's date on members of its own (the clock is read where they land); typing reaches the last one.
    match spec.id {
        "banners.date-block-1" => {
            // The day stands large in the field left of the divider, and the month and the year beside it in the right one (M18).
            fig.field_member_beside(in_field("Day", "0.175", "0.35").text_size(DAY_PT), &DATE);
            fig.field_member(in_field("Date", "0.675", "0.65"), &DATE);
        }
        "banners.date-block-2" => {
            fig.pen.members_over();
            fig.field_member(in_field("Date", "0.52", "0.96"), &DATE);
        }
        _ => {}
    }
}

/// A rolled ribbon: a band across the whole width, with a shaded fold above and another below behind it.
fn rolled_ribbon(fig: &mut Figure) {
    let group = format!("Sheet.{MASTER_SHAPE_ID}");
    let frame = |middle_x: f64, middle_y: f64, wide: f64, high: f64| {
        [format!("{group}!Width*{middle_x}"), format!("{group}!Height*{middle_y}"), format!("{group}!Width*{wide}"), format!("{group}!Height*{high}")]
    };
    let mut upper = Member::new("Upper Fold", vec![Path::shares(&[(0.0, 0.0), (1.0, 1.0), (1.0, 0.0)])]).shaded(-25);
    upper.frame = Some(frame(0.4465, 0.925, 0.893, 0.15));
    let mut lower = Member::new("Lower Fold", vec![Path::shares(&[(1.0, 1.0), (0.0, 0.0), (0.0, 1.0)])]).shaded(-25);
    lower.frame = Some(frame(0.5535, 0.075, 0.893, 0.15));
    let mut front = Member::new("Front", vec![Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])]);
    front.frame = Some(frame(0.5, 0.5, 1.0, 0.7));
    fig.pen.member(upper);
    fig.pen.member(lower);
    fig.text_member(front);
}

/// A member for words in a field of the block: `wide` of its width, with its middle at `middle` of it, over the whole height.
fn in_field(name: &'static str, middle: &str, wide: &str) -> Member {
    let mut member = super::build::words_member(name);
    let group = format!("Sheet.{MASTER_SHAPE_ID}");
    member.frame =
        Some([format!("{group}!Width*{middle}"), format!("{group}!Height*0.5"), format!("{group}!Width*{wide}"), format!("{group}!Height")]);
    member
}

/// A member whose paths are in shares of `frame`, pinned over that part of the group's box.
fn boxed(name: &'static str, (x0, y0, x1, y1): (f64, f64, f64, f64), paths: Vec<Path>) -> Member {
    let group = format!("Sheet.{MASTER_SHAPE_ID}");
    let mut member = Member::new(name, paths);
    member.frame = Some([
        format!("{group}!Width*{}", round6((x0 + x1) / 2.0)),
        format!("{group}!Height*{}", round6((y0 + y1) / 2.0)),
        format!("{group}!Width*{}", round6(x1 - x0)),
        format!("{group}!Height*{}", round6(y1 - y0)),
    ]);
    member
}

/// The places `points` of the group's box, as shares of `frame`.
fn local((x0, y0, x1, y1): (f64, f64, f64, f64), points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    points.iter().map(|&(x, y)| (round6((x - x0) / (x1 - x0)), round6((y - y0) / (y1 - y0)))).collect()
}

/// The double folded ribbon: the fold below the right end, the flap above the left end, and the band over them.
fn double_folded(fig: &mut Figure) {
    let fold_frame = (0.782, 0.0, 1.0, 0.2);
    let fold = boxed("Fold", fold_frame, vec![Path::shares(&local(fold_frame, &[(0.782, 0.2), (1.0, 0.2), (0.782, 0.0)]))]).shaded(-25);
    let flap_frame = (0.0, 0.2, 0.161, 1.0);
    let flap = boxed("Flap", flap_frame, vec![Path::shares(&local(flap_frame, &[(0.0, 0.2), (0.0, 0.83), (0.161, 1.0), (0.161, 0.37)]))]).shaded(-25);
    let band = boxed("Band", (0.0, 0.2, 1.0, 0.83), vec![Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])]);
    for member in [fold, flap, band] {
        fig.pen.member(member);
    }
    fig.words_on_shape = true;
}

/// The single folded ribbon: the fold above the right end and the band under it.
fn single_folded(fig: &mut Figure) {
    let fold_frame = (0.695, 0.8, 1.0, 1.0);
    let fold = boxed("Fold", fold_frame, vec![Path::shares(&local(fold_frame, &[(0.695, 0.8), (0.695, 1.0), (1.0, 0.8)]))]).shaded(-25);
    let band = boxed("Band", (0.0, 0.0, 1.0, 0.8), vec![Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])]);
    for member in [fold, band] {
        fig.pen.member(member);
    }
    fig.words_on_shape = true;
}

/// The badge ribbon: the notched ribbon behind the star, the star and its round middle.
fn badge_ribbon(fig: &mut Figure) {
    let left = 0.1958;
    let ribbon_frame = (left, 0.19, 1.0, 0.81);
    let ribbon = boxed(
        "Ribbon",
        ribbon_frame,
        vec![Path::shares(&local(ribbon_frame, &[(left, 0.81), (1.0, 0.81), (0.924, 0.5), (1.0, 0.19), (left, 0.19)]))],
    )
    .shaded(-25);
    let (cx, cy) = (0.2015, 0.5);
    let mut star = Vec::new();
    for k in 0..14_u8 {
        let tip = (90.0 + 360.0 * f64::from(k) / 14.0).to_radians();
        star.push((cx + 10.4 / 50.0 * tip.same_cos(), cy + 10.4 / 21.0 * tip.same_sin()));
        let dent = (90.0 + 360.0 * (f64::from(k) + 0.5) / 14.0).to_radians();
        star.push((cx + 8.3 / 50.0 * dent.same_cos(), cy + 8.3 / 21.0 * dent.same_sin()));
    }
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for &(x, y) in &star {
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    let star_frame = (min_x, min_y, max_x, max_y);
    let star_member = boxed("Star", star_frame, vec![Path::shares(&local(star_frame, &star))]);
    let (rx, ry) = (7.0 / 50.0, 7.0 / 21.0);
    let circle = boxed("Circle", (cx - rx, cy - ry, cx + rx, cy + ry), vec![Path::full_ellipse()]);
    for member in [ribbon, star_member, circle] {
        fig.pen.member(member);
    }
    fig.words_on_shape = true;
}
