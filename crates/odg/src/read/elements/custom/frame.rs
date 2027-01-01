//! The frame, child equations and path phases of reading a custom shape's geometry.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::Row;

use super::box_of_frame::{PER_INCH, box_of_path, sides_of_the_frame};
use super::faces::read_faces;
use super::path_fault::PathFault;
use super::path_sections::path_sections;
use super::the_box::is_the_box;
use super::{Ctx, Custom, Parts, Space, Tok, box_of_shape, preset_name, preset_sections, sections_of, tokens};
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::elements::equations::{self, FrameSize};
use crate::read::elements::geometry::{Budget, ViewBox};
use crate::read::elements::shapes::Units;
use crate::read::elements::stretch::{Stretch, is_box_type};
use crate::read::values::names::{Attrs, Names, Ns};
use crate::read::values::units;

/// The type of a shape that names none (ODF 1.4 part 3 section 19.144).
const NO_TYPE: &str = "non-primitive";

pub(super) struct Frame<'t> {
    /// The `draw:type` as the file has it.
    pub(super) ty: Option<&'t str>,
    /// The path's box, the frame's hundredths where `drawooo:sub-view-size` states none.
    pub(super) vb: ViewBox,
    pub(super) space: Space,
    /// What `logwidth` and `logheight` stand for in the path.
    pub(super) log: FrameSize,
    /// The box of the text areas, glue points and handles: the frame's hundredths along a side of 0.
    pub(super) place_vb: ViewBox,
    pub(super) place_space: Space,
    /// What `logwidth` and `logheight` stand for in the text areas, glue points and handles.
    pub(super) place_log: FrameSize,
}

pub(super) fn custom_frame<'t>(r: &mut Reader, attrs: &mut Attrs<'t>, space_of: (f64, f64, Units), out: &mut Custom) -> Option<Frame<'t>> {
    let (w, h, u) = space_of;
    let flag = |attrs: &mut Attrs<'_>, local: &str| attrs.peek(Ns::Draw, local).and_then(units::boolean).unwrap_or(false);
    (out.mirror_x, out.mirror_y) = (flag(attrs, "mirror-horizontal"), flag(attrs, "mirror-vertical"));
    if flag(attrs, "text-path") {
        out.object = Some("fontwork");
        return None;
    }
    // An extrusion is read as the ordinary custom shape it is on: its attributes stay with the geometry as held, and are counted as what the model has no slot for.
    if flag(attrs, "extrusion") {
        r.keep("extrusion");
    }
    let ty = attrs.peek(Ns::Draw, "type");
    let stated = attrs.peek(Ns::Svg, "viewBox");
    let sub_view = attrs.peek(Ns::Drawooo, "sub-view-size");
    let place_vb = match stated.map(|text| box_of_shape(text, ty, (w, h))) {
        Some(Some(Ok(vb))) => vb,
        Some(Some(Err(_))) => {
            r.warn("view_box_empty", || "a custom shape's view box has a width or height of 0; it is drawn as its frame".to_owned());
            return None;
        }
        _ => {
            r.warn("view_box_unreadable", || "a custom shape's view box is missing or cannot be read; 0 0 21600 21600 is used".to_owned());
            ViewBox { left: 0.0, top: 0.0, width: 21600.0, height: 21600.0 }
        }
    };
    let vb = match stated.map(|text| box_of_path(text, ty, (w, h), sub_view)) {
        Some(Some(Ok(vb))) => vb,
        Some(Some(Err(_))) => {
            r.warn("view_box_empty", || "a custom shape's view box has a width or height of 0; it is drawn as its frame".to_owned());
            return None;
        }
        _ => place_vb,
    };
    let of_the_frame = stated.map_or((false, false), |text| sides_of_the_frame(text, ty, sub_view));
    let of_the_places = stated.map_or((false, false), |text| sides_of_the_frame(text, ty, None));
    let size = |inches: f64, is_the_box: bool| (!is_the_box).then_some(inches * PER_INCH);
    let point = |local: &str| attrs.peek(Ns::Draw, local);
    let mut stretch = Stretch::of(point("path-stretchpoint-x"), point("path-stretchpoint-y"), ty, (w, h));
    if vb != place_vb {
        // The two rows of a box that stretches hold one box, so a path with a box of its own beside that of its places does not stretch.
        stretch.factor = (None, None);
    }
    Some(Frame {
        ty,
        vb,
        space: Space { w, h, u, vb, stretch },
        log: (size(w, of_the_frame.0), size(h, of_the_frame.1)),
        place_vb,
        place_space: Space { w, h, u, vb: place_vb, stretch },
        place_log: (size(w, of_the_places.0), size(h, of_the_places.1)),
    })
}

pub(super) fn child_equations<'t>(names: &mut Names<'t>, eg: &'t El) -> Result<Vec<&'t El>, OdgError> {
    let mut equations_in = Vec::new();
    for child in eg.elements() {
        let mark = names.enter(child);
        if names.is(child, Ns::Draw, "equation") {
            equations_in.push(child);
            if equations_in.len() > equations::MOST_EQUATIONS {
                names.leave(mark);
                return Err(OdgError::TooComplex { what: "equations in one shape", max: equations::MOST_EQUATIONS as u64 });
            }
        }
        names.leave(mark);
    }
    Ok(equations_in)
}

/// The sections of the outline, and the row of the `User` section that lists its faces when it has them. `paths` are the second path of the element, which is read where it
/// reads, and its `draw:enhanced-path`.
pub(super) fn custom_path(
    r: &mut Reader,
    ctx: &mut Ctx<'_>,
    budget: &mut Budget,
    (space, own_path): (Space, bool),
    [second, first]: [Option<&str>; 2],
    ty: Option<&str>,
    out: &mut Custom,
) -> Result<Option<Arc<Row>>, OdgError> {
    // An empty path of either name is a path that the element states: only an element with neither has the type's ellipse.
    let is_bare = second.is_none() && first.is_none();
    let second = second.filter(|text| !text.trim().is_empty());
    if !own_path {
        // The rows of the modifiers that the path names are the shape's whoever its geometry is.
        second.or(first).map_or(Ok(()), |text| name_modifiers(r, ctx, text))?;
        return Ok(None);
    }
    if let Some(text) = second {
        let named = ctx.named_mods.clone();
        match path_sections(r, ctx, budget, space, text) {
            Ok(parts) => return path_drawn(r, space, ty, parts, out),
            Err(PathFault::Error(e)) => return Err(e),
            Err(PathFault::Malformed) => ctx.named_mods = named,
        }
    }
    let Some(text) = first else {
        if is_bare && ty == Some("ellipse") {
            r.keep("shape_type_preset");
            out.ellipse = true;
            return Ok(None);
        }
        return preset_or_box(r, ctx, space, ty, out);
    };
    match path_sections(r, ctx, budget, space, text) {
        Ok(parts) => path_drawn(r, space, ty, parts, out),
        Err(PathFault::Error(e)) => Err(e),
        Err(PathFault::Malformed) => {
            r.warn("geometry_unreadable", || "a custom shape's path breaks the syntax; it is drawn as its frame".to_owned());
            out.as_box = true;
            Ok(None)
        }
    }
}

/// The outline a path made: a `rectangle` and an `ooxml-rect` are the frame's box whatever the path says, so one that is anything else is left to the box.
fn path_drawn(r: &mut Reader, space: Space, ty: Option<&str>, parts: Parts, out: &mut Custom) -> Result<Option<Arc<Row>>, OdgError> {
    if ty.is_some_and(is_box_type) && !is_the_box(&parts) {
        out.as_box = true;
        return Ok(None);
    }
    drawn(r, space, ty, parts, out)
}

/// Makes the sections of the outline `parts`, and the row of its faces.
fn drawn(r: &mut Reader, space: Space, ty: Option<&str>, mut parts: Parts, out: &mut Custom) -> Result<Option<Arc<Row>>, OdgError> {
    let faces = read_faces(r, space, ty, &mut parts)?;
    out.sections = sections_of(r, parts)?;
    Ok(faces)
}

/// A type and no path. An `ooxml-` name the preset gallery holds is drawn from the preset, evaluated at the frame's size with the modifiers as its adjust values and read as values; any other
/// type is the frame's box and counted. The element is kept either way.
fn preset_or_box(r: &mut Reader, ctx: &Ctx<'_>, space: Space, ty: Option<&str>, out: &mut Custom) -> Result<Option<Arc<Row>>, OdgError> {
    let named = ty.unwrap_or(NO_TYPE);
    if let Some(Some(parts)) = preset_name(named).map(|name| preset_sections(r, name, space, &ctx.mods)).transpose()? {
        r.keep("shape_type_preset");
        return drawn(r, space, ty, parts, out);
    }
    out.as_box = true;
    r.keep("shape_type");
    // A `rectangle` is its frame's box exactly: counted, as R31 says, and not said to a person as a stand-in (`unknown_shape_type`).
    if named != "rectangle" {
        r.report.boxed_shapes = r.report.boxed_shapes.saturating_add(1);
    }
    Ok(None)
}

/// Reads the parameters of a path that name a modifier, and makes no rows of it.
fn name_modifiers(r: &mut Reader, ctx: &mut Ctx<'_>, path: &str) -> Result<(), OdgError> {
    if !path.contains('$') {
        return Ok(());
    }
    r.take_model_bytes(path.len())?;
    for token in tokens(path) {
        if let Tok::Param(text) = token
            && text.contains('$')
        {
            ctx.param_strict(text);
            ctx.charge(r)?;
        }
    }
    Ok(())
}
