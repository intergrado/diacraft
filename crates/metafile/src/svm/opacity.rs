//! The opacity of a transparent nested metafile, laid on the items it drew: black is opaque, white is transparent.

use std::sync::Arc;

use crate::canvas::Canvas;
use crate::clip::{self, Clip, Mode, RPart};
use crate::model::{ClipPart, Detail, Drawn, Image, Item, LinearPaint, Paint, RadialPaint, Seg};
use crate::nest;

use super::gradient::Gradient;

/// The most shapes of a transparent picture that are cut out of each other, so that none shows through another.
const MOST_CUT: usize = 16;

/// Makes the items from `first` on as transparent as `gradient` over the box says.
pub(super) fn lay(cv: &mut Canvas, first: usize, gradient: &Gradient, boxed: [f64; 4]) {
    let [start, end] = gradient.colors().map(opacity_of);
    if start == end {
        if start < 255 {
            if overlap(cv, first) && !cut_out(cv, first) {
                cv.note(Detail::RecordSkipped, || "shapes of a transparent picture that show through each other".to_owned());
            }
            fade(cv, first, start);
        }
        return;
    }
    if let Some(color) = one_colour(cv.items.get(first..).unwrap_or_default()) {
        let paint = gradient.paint(boxed, with_alpha(color, start), with_alpha(color, end));
        repaint(cv, first, &paint);
        return;
    }
    cv.note(Detail::RecordSkipped, || "a sliding opacity over more than one shape, drawn with its middle".to_owned());
    let middle = u8::midpoint(start, end);
    fade(cv, first, middle);
}

/// The opacity a colour of the gradient stands for.
fn opacity_of([r, g, b, _]: [u8; 4]) -> u8 {
    let gray = (u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114) / 1000;
    u8::try_from(255 - gray.min(255)).unwrap_or(0)
}

fn with_alpha([r, g, b, a]: [u8; 4], opacity: u8) -> [u8; 4] {
    [r, g, b, scaled(a, opacity)]
}

fn scaled(alpha: u8, opacity: u8) -> u8 {
    u8::try_from(u16::from(alpha) * u16::from(opacity) / 255).unwrap_or(alpha)
}

/// The colour of the items when they are one filled path of one colour.
fn one_colour(items: &[Item]) -> Option<[u8; 4]> {
    let [Item { drawn: Drawn::Path(path), .. }] = items else { return None };
    let Paint::Solid(color) = path.fill.as_ref()?.paint else { return None };
    path.stroke.as_ref().is_none_or(|s| s.paint == Paint::Solid(color)).then_some(color)
}

fn repaint(cv: &mut Canvas, first: usize, paint: &Paint) {
    for item in cv.items.get_mut(first..).unwrap_or_default() {
        if let Drawn::Path(path) = &mut item.drawn {
            if let Some(fill) = &mut path.fill {
                fill.paint = paint.clone();
            }
            if let Some(stroke) = &mut path.stroke {
                stroke.paint = paint.clone();
            }
        }
    }
}

/// Multiplies the opacity into every colour of the items from `first` on.
fn fade(cv: &mut Canvas, first: usize, opacity: u8) {
    let fade = |c: [u8; 4]| with_alpha(c, opacity);
    for item in cv.items.get_mut(first..).unwrap_or_default() {
        match &mut item.drawn {
            Drawn::Path(path) => {
                if let Some(fill) = &mut path.fill {
                    fill.paint = faded(&fill.paint, fade);
                }
                if let Some(stroke) = &mut path.stroke {
                    stroke.paint = faded(&stroke.paint, fade);
                }
            }
            Drawn::Text(text) => {
                text.color = fade(text.color);
                text.background = text.background.map(fade);
                text.underline_color = text.underline_color.map(fade);
            }
            Drawn::Bitmap(bitmap) => {
                if let Image::Rgba { data, .. } = &mut bitmap.image {
                    let pixels = Arc::make_mut(data).as_chunks_mut::<4>().0;
                    pixels.iter_mut().for_each(|p| p[3] = scaled(p[3], opacity));
                }
            }
        }
    }
}

fn faded(paint: &Paint, fade: impl Fn([u8; 4]) -> [u8; 4]) -> Paint {
    let stops = |stops: &[(f64, [u8; 4])]| stops.iter().map(|&(t, c)| (t, fade(c))).collect();
    match paint {
        Paint::Solid(c) => Paint::Solid(fade(*c)),
        Paint::Linear(l) => Paint::Linear(Arc::new(LinearPaint { stops: stops(&l.stops), ..**l })),
        Paint::Radial(r) => Paint::Radial(Arc::new(RadialPaint { stops: stops(&r.stops), ..**r })),
        Paint::Boundary(b) => {
            let mut paint = (**b).clone();
            let boundary = Arc::make_mut(&mut paint.boundary);
            boundary.center_color = fade(boundary.center_color);
            boundary.colors.iter_mut().for_each(|c| *c = fade(*c));
            boundary.nearest.stops = stops(&boundary.nearest.stops);
            Paint::Boundary(Arc::new(paint))
        }
    }
}

/// Cuts from each of the items from `first` on the areas that the filled ones after it cover, so that the picture fades as one. Said `false`,
/// with nothing changed, when they are not few opaque paths under one clip, or a cut passes the caps.
fn cut_out(cv: &mut Canvas, first: usize) -> bool {
    let items = cv.items.get(first..).unwrap_or_default();
    let Some(shared) = items.first().map(|item| item.clip) else { return false };
    if items.len() > MOST_CUT || !items.iter().all(|item| item.clip == shared && opaque_path(item)) {
        return false;
    }
    let areas: Vec<Option<ClipPart>> = items.iter().map(area).collect();
    let Some(base) = cv.named_clip(shared) else { return false };
    let mut covered: Vec<ClipPart> = Vec::new();
    let mut clips = Vec::with_capacity(areas.len());
    for area in areas.into_iter().rev() {
        let Some(clip) = without(cv, &base, &covered) else { return false };
        clips.push(clip);
        covered.extend(area);
    }
    let mut indices = Vec::with_capacity(clips.len());
    for clip in clips.iter().rev() {
        let Some(index) = cv.clip_index(clip) else { return false };
        indices.push(index);
    }
    cv.items.get_mut(first..).unwrap_or_default().iter_mut().zip(indices).for_each(|(item, index)| item.clip = index);
    true
}

/// `base` less each of `covered`.
fn without(cv: &mut Canvas, base: &Clip, covered: &[ClipPart]) -> Option<Clip> {
    let mut clip = base.clone();
    for part in covered {
        let cut = clip::single(RPart { part: part.clone(), rect: None });
        let answer = clip::combine(cv.budget, &clip, &cut, Mode::Exclude);
        clip = clip::capped(cv, answer).ok()?;
    }
    Some(clip)
}

/// Whether the item is a path whose colours let nothing through.
fn opaque_path(item: &Item) -> bool {
    let Drawn::Path(path) = &item.drawn else { return false };
    let opaque = |paint: &Paint| matches!(paint, Paint::Solid([.., 255]));
    path.fill.as_ref().is_none_or(|fill| opaque(&fill.paint)) && path.stroke.as_ref().is_none_or(|stroke| opaque(&stroke.paint))
}

/// The area the item's fill covers.
fn area(item: &Item) -> Option<ClipPart> {
    let Drawn::Path(path) = &item.drawn else { return None };
    path.fill.as_ref().map(|fill| ClipPart { path: path.path.clone(), even_odd: fill.even_odd })
}

/// Whether the boxes of two of the items from `first` on share area. When the budget does not reach to look, they are taken to.
fn overlap(cv: &mut Canvas, first: usize) -> bool {
    let mut boxes: Vec<[f64; 4]> = cv.items.get(first..).unwrap_or_default().iter().filter_map(box_of).collect();
    boxes.sort_by(|a, b| a[0].total_cmp(&b[0]));
    for (i, a) in boxes.iter().enumerate() {
        for b in boxes.iter().skip(i + 1).take_while(|b| b[0] < a[2]) {
            if !cv.budget.work(1) || (b[1] < a[3] && a[1] < b[3]) {
                return true;
            }
        }
    }
    false
}

fn box_of(item: &Item) -> Option<[f64; 4]> {
    let mut found: Option<[f64; 4]> = None;
    let mut grow = |[x, y]: [f64; 2]| {
        found = Some(found.map_or([x, y, x, y], |[l, t, r, b]| [l.min(x), t.min(y), r.max(x), b.max(y)]));
    };
    match &item.drawn {
        Drawn::Path(path) => {
            for seg in &path.path.segs {
                let mut at = |p: [f32; 2]| grow([f64::from(p[0]), f64::from(p[1])]);
                match *seg {
                    Seg::Move(a) | Seg::Line(a) => at(a),
                    Seg::Cubic(a, b, c) => [a, b, c].into_iter().for_each(at),
                    Seg::Close => {}
                }
            }
        }
        Drawn::Bitmap(bitmap) => bitmap.quad.into_iter().for_each(grow),
        Drawn::Text(text) => nest::box_of_text(text, &mut grow),
    }
    found
}
