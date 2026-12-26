//! A line with a gradient and the transform that lays it over a box: the area the line covers is bands of
//! solid colour, each a disc about the centre the transform puts it at.

use std::collections::BTreeSet;

use diacraft_color::Rgba;
use diacraft_metafile::{Drawn, Paint as MPaint, Picture, Seg};
use diacraft_render::{Gradient, GradientKind, GradientStop, Paint, Target};
use kurbo::{Affine, Cap, Join, Point};

use crate::support::{line, poly, read, target};

/// The box of each filled path painted with one colour, in the reader's pixels (96 to the inch, y down), and its colour.
fn discs(picture: &Picture) -> Vec<([f32; 4], [u8; 4])> {
    let mut out = Vec::new();
    for item in &picture.items {
        let Drawn::Path(p) = &item.drawn else { continue };
        let Some(MPaint::Solid(colour)) = p.fill.as_ref().map(|f| &f.paint) else { continue };
        let ends = p.path.segs.iter().filter_map(|s| match s {
            Seg::Move(q) | Seg::Line(q) | Seg::Cubic(_, _, q) => Some(*q),
            Seg::Close => None,
        });
        let bbox = ends.fold([f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY], |b, q| {
            [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])]
        });
        out.push((bbox, *colour));
    }
    out
}

#[test]
fn a_radial_line_gradient_is_discs_about_the_centre_the_transform_puts_it_at() {
    let mut t = target(4.0, 4.0);
    let square = poly(&[(1.0, 1.0), (3.0, 1.0), (3.0, 3.0), (1.0, 3.0)], true);
    let radial = Gradient {
        kind: GradientKind::Radial { center: Point::new(0.0, 0.0), radius: std::f64::consts::SQRT_2 },
        stops: vec![GradientStop { offset: 0.0, color: Rgba::rgb(255, 0, 0) }, GradientStop { offset: 1.0, color: Rgba::rgb(0, 0, 255) }],
    };
    // The unit square onto the 2 by 2 inch box at (1, 1): the centre is the box's lower left corner.
    let onto_box = Affine::translate((1.0, 1.0)) * Affine::scale(2.0);
    t.stroke_with_paint_transform(&square, &line(14.4, Cap::Round, Join::Round), &Paint::Gradient(radial), onto_box);
    let picture = read(&t.finish().unwrap());
    // Paper (1, 1) is at (96, 288) of the reader's pixels.
    let about: Vec<[u8; 4]> = discs(&picture)
        .into_iter()
        .filter(|(b, _)| (f32::midpoint(b[0], b[2]) - 96.0).abs() < 1.0 && (f32::midpoint(b[1], b[3]) - 288.0).abs() < 1.0)
        .map(|(_, colour)| colour)
        .collect();
    let colours: BTreeSet<[u8; 4]> = about.iter().copied().collect();
    assert!(colours.len() > 10, "discs of many colours about the box's corner: {} items, {colours:?}", about.len());
}
