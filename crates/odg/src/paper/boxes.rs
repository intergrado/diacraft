//! **A view box of no size counts on paper**: one unit of the outline is a hundredth of a millimetre of the frame there. A save that puts a drawing on paper of another scale than
//! the file it was read from changes the frame there, and not the numbers of the outline. So each such box that the file still holds is given the numbers it counted by, and the geometry names them by
//! the box's own words, as after a resize (item 1).

use diacraft_container::xml::scan::{Tag, TagKind};
use diacraft_container::{Work, XmlError};

use super::attributes::Attributes;
use super::edits::Edits;
use super::part::scanned;
use super::scopes::{Scopes, text};
use super::{SETTINGS, remade};
use crate::read::values::names::Ns;
use crate::read::values::units::length;
use crate::read::{box_of_shape, frame_read, named_by_the_box, sides_of_the_frame};
use crate::{Limits, OdgError};

/// The paths and the lists of places on the tag of a geometry.
const PLACES: [(Ns, &str); 4] = [(Ns::Draw, "enhanced-path"), (Ns::Drawooo, "enhanced-path"), (Ns::Draw, "text-areas"), (Ns::Draw, "glue-points")];

/// The switches of a handle, which name no place.
const SWITCHES: [&str; 3] = ["handle-switched", "handle-mirror-horizontal", "handle-mirror-vertical"];

/// A walk over the tags of a part that gives the view boxes of no size their numbers.
struct Sweep<'p> {
    part: &'p [u8],
    scopes: Scopes,
    edits: Edits,
    attrs: Attributes<'p>,
    /// The depth of an element whose content is none of the drawing's, and so is on paper as it was.
    apart: Option<usize>,
    /// The width and the height, inches of the drawing, of the custom shape the walk is in, with its depth.
    frame: Option<(usize, (f64, f64))>,
    /// The sides of the view box that had no size of the geometry the walk is in, with its depth.
    named: Option<(usize, (bool, bool))>,
}

impl Sweep<'_> {
    fn tag(&mut self, tag: &Tag<'_>) -> Result<(), XmlError> {
        if tag.kind == TagKind::Close {
            return Ok(());
        }
        self.apart = self.apart.filter(|depth| tag.depth > *depth);
        self.frame = self.frame.filter(|(depth, _)| tag.depth > *depth);
        self.named = self.named.filter(|(depth, _)| tag.depth > *depth);
        if self.apart.is_some() || !self.attrs.enter(self.part, tag)? {
            return Ok(());
        }
        self.scopes.enter(self.part, tag.depth, &self.attrs.of_tag);
        match self.scopes.element(tag.name) {
            (_, "notes") => self.apart = Some(tag.depth),
            (Ns::Office, local) if tag.depth > 0 && local.starts_with("document") => self.apart = Some(tag.depth),
            (Ns::Draw, "custom-shape") => self.frame = Some((tag.depth, self.size())),
            (Ns::Draw, "enhanced-geometry") => self.state(tag.depth),
            _ => {
                if let Some((_, sides)) = self.named.filter(|(depth, _)| tag.depth == depth.saturating_add(1)) {
                    self.name_in_the_child(sides);
                }
            }
        }
        Ok(())
    }

    /// The width and the height of the frame that the element looked at states, as the reader reads them.
    fn size(&self) -> (f64, f64) {
        let of = |wanted| self.scopes.value(self.part, &self.attrs.of_tag, wanted);
        let side = |local| of((Ns::Svg, local)).and_then(length).map_or(0.0, |l| l.inches);
        let (w, h) = (side("width"), side("height"));
        frame_read(0.0, 0.0, w, h, of((Ns::Draw, "transform"))).map_or((w, h), |read| read.size)
    }

    /// Gives the view box of the geometry looked at its numbers, where it has a side of no size, and names them in its paths and places.
    fn state(&mut self, depth: usize) {
        let Some((_, frame)) = self.frame else { return };
        let of = |wanted| self.scopes.value(self.part, &self.attrs.of_tag, wanted);
        let Some(view_box) = of((Ns::Svg, "viewBox")) else { return };
        let ty = of((Ns::Draw, "type"));
        let sub_view = of((Ns::Drawooo, "sub-view-size"));
        let sides = sides_of_the_frame(view_box, ty, sub_view);
        let Some(Ok(made)) = box_of_shape(view_box, ty, frame).filter(|_| sides.0 || sides.1) else { return };
        for attr in &self.attrs.of_tag {
            let name = self.scopes.attribute(text(self.part, attr.name));
            let said = if name == (Ns::Svg, "viewBox") {
                Some(format!("{} {} {} {}", made.left, made.top, made.width, made.height))
            } else {
                PLACES.contains(&name).then(|| named_by_the_box(text(self.part, attr.value), sides)).flatten()
            };
            if let Some(said) = said {
                self.edits.put(attr.value, said);
            }
        }
        self.named = Some((depth, sides));
    }

    /// Names the box in the formula of an equation and in the places of a handle.
    fn name_in_the_child(&mut self, sides: (bool, bool)) {
        for attr in &self.attrs.of_tag {
            let (ns, local) = self.scopes.attribute(text(self.part, attr.name));
            let is_place = ns == Ns::Draw && (local == "formula" || local.starts_with("handle-") && !SWITCHES.contains(&local));
            if is_place && let Some(said) = named_by_the_box(text(self.part, attr.value), sides) {
                self.edits.put(attr.value, said);
            }
        }
    }
}

/// The part `name` of a file, or a flat drawing, with its view boxes of no size given their numbers. `None` when it has none.
fn stated_in(name: &str, part: &[u8], limits: &Limits, work: &mut Work) -> Result<Option<Vec<u8>>, OdgError> {
    let mut sweep = Sweep {
        part,
        scopes: Scopes::default(),
        edits: Edits::of(part, limits),
        attrs: Attributes::new(&limits.container.xml),
        apart: None,
        frame: None,
        named: None,
    };
    scanned(name, part, limits, work, |tag| sweep.tag(tag))?;
    sweep.edits.apply(part)
}

/// The file in `made`, in the lengths of the drawing, with each view box of no size given the numbers it counts by on the paper of the file read. `None` when it has none.
pub(super) fn stated(made: &[u8], limits: &Limits, work: &mut Work) -> Result<Option<Vec<u8>>, OdgError> {
    let mut is_stated = false;
    let file = remade(made, limits, work, |name, part, work| {
        let said = if name == SETTINGS { None } else { stated_in(name, part, limits, work)? };
        is_stated |= said.is_some();
        Ok(said)
    })?;
    Ok(is_stated.then_some(file))
}
