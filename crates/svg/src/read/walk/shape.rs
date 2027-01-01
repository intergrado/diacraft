//! A basic shape or a path of the drawing as one shape, grouped with the marks of its line.

use kurbo::{Affine, Point};

use crate::read::error::{NoteKind, ReadError};
use crate::read::geometry::{self, Outline};
use crate::read::scene::{Alt, GroupItem, Item, Paint, ShapeItem};
use crate::read::walk::{ARC_TOLERANCE_PX, Placed, Walker};

impl<'t> Walker<'t> {
    /// The `rect`, `circle`, `ellipse`, `line`, `polyline`, `polygon` or `path` element `placed`.
    pub(super) fn shape(&mut self, placed: &Placed<'t>, name: &'t str, out: &mut Vec<Item>) -> Result<(), ReadError> {
        for child in placed.el.elements() {
            if child.local().starts_with("animate") || child.local() == "set" {
                self.note(NoteKind::AnimationIgnored);
            }
        }
        let map = placed.context.map;
        let [ua, ub, uc, ud, ..] = self.unstretched(map).as_coeffs();
        let reach = ((ua * ua + ub * ub + uc * uc + ud * ud).sqrt() * self.stretch.fine).max(1.0e-9);
        let outline = geometry::outline(placed.el, name, placed.context.frame, ARC_TOLERANCE_PX / reach, &mut self.segments)?;
        let Some(outline) = outline else { return Ok(()) };
        if !placed.context.style.visible {
            return Ok(());
        }
        let paint = self.paint(placed, name, &outline.path)?;
        // Markers are of paths, lines, polylines and polygons alone, and stand whether the line itself shows.
        let marks = match name {
            "path" | "line" | "polyline" | "polygon" => self.marks(placed, &outline, &paint)?,
            _ => Vec::new(),
        };
        let line = if paint.fill.is_some() || paint.line.is_some() { Some(self.outlined(placed, name, outline, paint)?) } else { None };
        self.marked(placed, line, marks, out)
    }

    /// The shape of `outline`, painted.
    fn outlined(&mut self, placed: &Placed<'t>, name: &str, outline: Outline, paint: Paint) -> Result<ShapeItem, ReadError> {
        let map = placed.context.map;
        if paint.fill.is_some()
            && !placed.context.style.even_odd
            && matches!(name, "path" | "polygon" | "polyline")
            && geometry::rules_differ(&outline.path) != Some(false)
        {
            self.note(NoteKind::FillRule);
        }
        let path = map * outline.path;
        let covered = path.control_box();
        Self::within_reach(&[Point::new(covered.x0, covered.y0), Point::new(covered.x1, covered.y1)], "path")?;
        let [a, b, c, d, ..] = map.as_coeffs();
        let linear = Affine::new([a, b, c, d, 0.0, 0.0]);
        let ellipse = outline.ellipse.map(|(centre, rx, ry)| {
            let u = (linear * Point::new(rx, 0.0)).to_vec2();
            let v = (linear * Point::new(0.0, ry)).to_vec2();
            (map * centre, u, v)
        });
        self.made()?;
        Ok(ShapeItem { path, ellipse, axes: Self::axes(map), paint, alt: Alt::default() })
    }

    /// Puts the shape of a line and the marks of it in `out`: one thing as it is, more as a group, named as the element is.
    fn marked(&mut self, placed: &Placed<'t>, line: Option<ShapeItem>, mut marks: Vec<Item>, out: &mut Vec<Item>) -> Result<(), ReadError> {
        let mut items: Vec<Item> = line.map(|line| Item::Shape(Box::new(line))).into_iter().collect();
        items.append(&mut marks);
        if items.is_empty() {
            return Ok(());
        }
        let alt = self.alt(placed.el);
        if let [only] = items.as_mut_slice() {
            if *only.alt_mut() == Alt::default() {
                *only.alt_mut() = alt;
            }
            out.append(&mut items);
            return Ok(());
        }
        if placed.own.opacity < 1.0 {
            self.note(NoteKind::GroupOpacity);
        }
        self.made()?;
        out.push(Item::Group(Box::new(GroupItem { items, alt })));
        Ok(())
    }
}
