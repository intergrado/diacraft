//! **A view box of the frame that a resize gives a size** (item 1). A side of 0 in the view box of a shape that came from DrawingML is the frame's side in
//! hundredths of a millimetre, and what the geometry names by the size of the frame (`logwidth`, `logheight`) is that side too. A frame of another size stretches all of it, so the box is written with
//! the size it had, and the geometry names it by its own words, `width` and `height`. Without a resize the element stays as the file has it.

use diacraft_container::Work;
use diacraft_container::xml_scan::{TagKind, scan_tags};
use diacraft_doc::Sheet;

use super::super::super::super::WriteError;
use super::super::super::super::elements::frame::Editor;
use super::super::super::super::elements::own::cell_number;
use super::super::super::super::markup::lengths::same;
use super::super::super::super::markup::scan::{Kid, ScanShape};
use super::super::super::attrs::TagEdit;
use crate::read::elements::geometry::{BoxFault, ViewBox, box_numbers, view_box};
use crate::read::values::names::Ns;
use crate::read::values::units::length;
use crate::read::{box_of_path, frame_read, has_box_of_the_frame, named_by_the_box, sides_of_the_frame};

/// The paths of a geometry, which an edit of the outline writes itself.
const PATHS: [(Ns, &str); 2] = [(Ns::Draw, "enhanced-path"), (Ns::Drawooo, "enhanced-path")];

/// The other lists of places on the tag of a geometry.
const PLACES: [(Ns, &str); 2] = [(Ns::Draw, "text-areas"), (Ns::Draw, "glue-points")];

/// What an equation's formula is named, and how the names of the places of a handle begin, on the children of a geometry.
const FORMULA: &str = "formula";
const HANDLE: &str = "handle-";

/// The switches of a handle, which name no place.
const SWITCHES: [&str; 3] = ["handle-switched", "handle-mirror-horizontal", "handle-mirror-vertical"];

/// The geometry element of a custom shape.
#[derive(Clone, Copy)]
pub(super) struct Element {
    /// Its start tag.
    pub(super) open: (usize, usize),
    /// Where the element ends.
    pub(super) end: usize,
    pub(super) scope: u32,
}

/// The view box of a geometry as an edit leaves it, or why it reads as none.
pub(super) type Stated = Option<Result<ViewBox, BoxFault>>;

impl Editor<'_, '_> {
    /// The geometry element of `shape`.
    pub(super) fn geometry_of(&self, shape: &ScanShape) -> Option<Element> {
        let kids = self.kids.get(shape.kids.0 as usize..shape.kids.1 as usize).unwrap_or_default();
        kids.iter()
            .find_map(|k| if let Kid::Geometry { open, end, scope, .. } = k { Some(Element { open: *open, end: *end, scope: *scope }) } else { None })
    }

    /// The view box of the geometry `element` of `shape`, whose tag is `tag`, as an edit that leaves the shape with `sheet` has it, and whether it was written now: one that counts in the frame is
    /// given the size that the frame has in the file, where the shape has another size now. `is_drawn_anew` says that the edit writes the path itself.
    pub(super) fn box_of_geometry(
        &mut self,
        (shape, element): (&ScanShape, Element),
        tag: &mut TagEdit<'_>,
        (sheet, is_drawn_anew): (&Sheet, bool),
    ) -> Result<(Stated, bool), WriteError> {
        let Some(text) = tag.find(&mut self.scopes, Ns::Svg, "viewBox", self.work).map(|at| tag.text(at)) else { return Ok((None, false)) };
        let ty = tag.find(&mut self.scopes, Ns::Draw, "type", self.work).map(|at| tag.text(at));
        if !has_box_of_the_frame(&text, ty.as_deref()) {
            return Ok((view_box(&text), false));
        }
        let had = self.size_in_the_file(shape)?;
        let sub_view = tag.find(&mut self.scopes, Ns::Drawooo, "sub-view-size", self.work).map(|at| tag.text(at));
        let is = |name: &str, was: f64| cell_number(sheet, name).is_none_or(|now| same(now, was));
        let made = box_of_path(&text, ty.as_deref(), had, sub_view.as_deref());
        let Some(Ok(vb)) = made.filter(|_| !(is("Width", had.0) && is("Height", had.1))) else { return Ok((made, false)) };
        // The sides that are the frame's for all of the geometry, and those where the path has a size of its own (`drawooo:sub-view-size`).
        let sides = sides_of_the_frame(&text, ty.as_deref(), sub_view.as_deref());
        let places = sides_of_the_frame(&text, ty.as_deref(), None);
        let stated = (places.0 && !sides.0, places.1 && !sides.1);
        let ratio = |is_stated: bool, name: &str, was: f64| match cell_number(sheet, name) {
            Some(now) if is_stated && now.is_finite() && was.is_finite() && now > 0.0 && was > 0.0 => now / was,
            _ => 1.0,
        };
        let ratios = (ratio(stated.0, "Width", had.0), ratio(stated.1, "Height", had.1));
        for (ns, local) in &PLACES {
            if let Some(at) = tag.find(&mut self.scopes, *ns, local, self.work) {
                self.places_for_the_frame(tag, at, ratios, sides)?;
            }
        }
        if !(sides.0 || sides.1) {
            return Ok((made, false));
        }
        // A side with a size of its own keeps the 0 of the file: a size there would be the one the path is read by.
        let [_, _, width, height] = box_numbers(&text).unwrap_or_default();
        let (width, height) = (if sides.0 { vb.width } else { width }, if sides.1 { vb.height } else { height });
        self.write(tag, Ns::Svg, "viewBox", &format!("{} {} {width} {height}", vb.left, vb.top))?;
        let paths = if is_drawn_anew { &[][..] } else { &PATHS[..] };
        for (ns, local) in paths {
            if let Some(at) = tag.find(&mut self.scopes, *ns, local, self.work) {
                self.name_by_the_box(tag, at, sides)?;
            }
        }
        self.name_children_by_the_box(element, sides)?;
        Ok((made, true))
    }

    /// The list of places at `at`, for a frame of another size: the plain numbers along a side where the path has a size of its own are stretched by `ratios`, and the frame's size is named by the box's own words along
    /// the sides `sides`.
    fn places_for_the_frame(&mut self, tag: &mut TagEdit<'_>, at: usize, ratios: (f64, f64), sides: (bool, bool)) -> Result<(), WriteError> {
        let was = tag.text(at);
        let sized = stretch_places(&was, ratios).unwrap_or_else(|| was.clone());
        let text = named_by_the_box(&sized, sides).unwrap_or(sized);
        if text == was {
            return Ok(());
        }
        self.work.charge_attribute(self.limits)?;
        self.work.charge_copy(text.len(), self.limits)?;
        tag.set(&mut self.splicer, at, &text)
    }

    /// The width and the height of the frame that the element of `shape` states, in inches, as the reader reads them.
    fn size_in_the_file(&mut self, shape: &ScanShape) -> Result<(f64, f64), WriteError> {
        let own = TagEdit::untracked(self.bytes, shape.open, shape.scope, self.work)?;
        let mut text = |ns, local| own.find(&mut self.scopes, ns, local, self.work).map(|at| own.text(at));
        let mut side = |local| text(Ns::Svg, local).and_then(|text| length(&text)).map_or(0.0, |l| l.inches);
        let (w, h) = (side("width"), side("height"));
        Ok(frame_read(0.0, 0.0, w, h, text(Ns::Draw, "transform").as_deref()).map_or((w, h), |read| read.size))
    }

    /// The formulas of the equations of the geometry `element` and the places of its handles, named by the box.
    fn name_children_by_the_box(&mut self, element: Element, sides: (bool, bool)) -> Result<(), WriteError> {
        let Element { open, end, scope } = element;
        let bytes = self.bytes;
        let inside = bytes.get(open.0..end).unwrap_or_default();
        self.work.charge_scan(inside.len(), self.limits)?;
        let mut children: Vec<(usize, usize)> = Vec::new();
        let mut seen = Work::default();
        let scanned = scan_tags::<()>(inside, &self.limits.container.xml, &mut seen, |tag| {
            if tag.depth == 1 && tag.kind != TagKind::Close {
                children.push((open.0.saturating_add(tag.start), open.0.saturating_add(tag.end)));
            }
            Ok(())
        });
        self.work.elements_walked = self.work.elements_walked.saturating_add(seen.xml_events);
        scanned.map_err(|_| WriteError::Mismatch("a geometry whose equations the writer cannot read"))?;
        for child in children {
            let tag = TagEdit::untracked(bytes, child, scope, self.work)?;
            for (at, local) in tag.in_namespace(&mut self.scopes, Ns::Draw, self.work) {
                if local == FORMULA || (local.starts_with(HANDLE) && !SWITCHES.contains(&local.as_str())) {
                    self.name_by_the_box(&tag, at, sides)?;
                }
            }
        }
        Ok(())
    }

    /// Writes the attribute at `at` of `tag` with the size of the frame named by the box, where it names it.
    fn name_by_the_box(&mut self, tag: &TagEdit<'_>, at: usize, sides: (bool, bool)) -> Result<(), WriteError> {
        let Some(text) = named_by_the_box(&tag.text(at), sides) else { return Ok(()) };
        self.work.charge_attribute(self.limits)?;
        self.work.charge_copy(text.len(), self.limits)?;
        tag.set(&mut self.splicer, at, &text)
    }
}

/// `text`, a list of places of the frame in hundredths of a millimetre, with each plain number stretched by `(width, height)` into the frame's new hundredths. `None` when no number changes.
fn stretch_places(text: &str, (width, height): (f64, f64)) -> Option<String> {
    if width == 1.0 && height == 1.0 {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    let mut changed = false;
    let mut at = 0usize;
    for piece in text.split_inclusive(|c: char| c.is_whitespace()) {
        let word = piece.trim_end_matches(|c: char| c.is_whitespace());
        if word.is_empty() {
            out.push_str(piece);
            continue;
        }
        let made = word.parse::<f64>().ok().filter(|value| value.is_finite()).and_then(|value| {
            let scale = if at.is_multiple_of(2) { width } else { height };
            let scaled = value * scale;
            (scaled != value && scaled.is_finite()).then(|| crate::read::values::cells::number(scaled).text().to_owned())
        });
        changed |= made.is_some();
        out.push_str(made.as_deref().unwrap_or(word));
        out.push_str(&piece[word.len()..]);
        at = at.saturating_add(1);
    }
    changed.then_some(out)
}
