//! The phases of reading one shape element into the shape, its cells and its `.odg` data.

mod carried_glue;
mod layer_stamp;
mod markup_route;
mod outlined_line;
mod side_middles;
mod theme_unsaid;

pub(super) use theme_unsaid::has_words;

use std::sync::Arc;

use diacraft_doc::{Kept, Shape, ShapeType, Sheet};

use super::super::super::alt;
use super::super::super::connectors::{self};
use super::super::super::extrude;
use super::super::super::text;
use super::super::{Bounds, Built, Kindof, Level, turned};
use super::carried_text::hold_text_markup;
use super::image_words::{are_the_shapes, keep_in_image};
use super::inherited_frame;
use super::judged::judge_tier2;
use super::kept_children::keep_children;
use super::master_outline::{self, Unsettled, settle};
use super::saved_bend::judge_route;
use super::shape_outline::geometry_by_kind;
use super::shape_state::{ShapeRead, new_work};
use super::shown_picture::with_best_picture;
use super::style_read::{flat_ends, hold_no_cap};
use super::word_block;
use super::{
    FrameShows, Keep, MOST_GROUP_DEPTH, ShapeInput, beside_text, carries_geometry, clone_out, connection_rows, count_object, empty_text, extrudes,
    frame_object_label, frame_shows, glued_ends, keep_attributes, keep_glue_held, keep_markup_places, mark_object, mark_text_object,
    member_positions, own_glue, parse_transform, picture, points_reversed, put, put_default_label_angle, put_face_words, put_group_entry,
    put_member_formulas, read_2d, read_line, reconcile_route, replacement, replacement_image, rows_for_ends, said_by_the_markup, shell_markers,
    shows_text, stale_sizes, style_group_frame, style_mirrors_of_picture, turn_text, with_name,
};
use crate::error::OdgError;
use crate::ext::docfile::GroupEntry;
use crate::ext::units::{more_than_units, on_styled};
use crate::read::Reader;
use crate::read::kept::{apart::Apart, held};
use crate::read::styling::sheets;
use crate::read::styling::styles::Family;
use crate::read::values::cells;
use crate::read::values::names::Ns;
use crate::read::values::units;
use crate::report::Skew;
use crate::write::elements::groups::GroupGlue;
use markup_route::MarkupRoute;

/// Reads one shape element: the shape, its `draw:z-index` and its box.
///
/// A group's members are read inside this call, one call for each group they are nested in. **So what a call holds while the members are read stands on the stack once for every level**, and the levels that
/// a file may have (`MOST_GROUP_DEPTH`) would not go on the stack of a thread: the state of the shape and the shape made are in a box, and what comes after the members is [`finish_members`]'s, out of line.
pub(super) fn read_shape<'t>(r: &mut Reader, input: ShapeInput<'_, '_, '_, 't>) -> Result<Box<Built>, OdgError> {
    let mut state = shape_head(r, input)?;
    frame_and_ends(r, &mut state)?;
    group_members(r, &mut state)?;
    finish_members(r, state)
}

/// What follows the members of a shape: its master's outline, its geometry, glue, text, kept markup and DiaCraft's data, and the shape itself.
#[inline(never)]
fn finish_members(r: &mut Reader, mut state: Box<ShapeRead<'_, '_, '_, '_>>) -> Result<Box<Built>, OdgError> {
    state.work.of_master = master_outline::decide(r, &mut state)?;
    geometry_by_kind(r, &mut state)?;
    glue_rows(r, &mut state)?;
    text_container(r, &mut state)?;
    word_block::put(r, &mut state)?;
    kept_and_attributes(r, &mut state)?;
    tier2_overlay(r, &mut state)?;
    super::turned_place::take_turned_place(&mut state);
    finish_shape(r, state)
}

/// Kind, object, `take_shape`, the names, `z`, the styles and the layer.
#[inline(never)]
fn shape_head<'a, 'c, 's, 't>(r: &mut Reader, input: ShapeInput<'a, 'c, 's, 't>) -> Result<Box<ShapeRead<'a, 'c, 's, 't>>, OdgError> {
    let ShapeInput { names, cx, el, kind, pcx, sc, numbered: (ordinal, id, copy, bound) } = input;
    let shows = match kind {
        Kindof::Frame => {
            let shows = frame_shows(r, &mut *names, cx, el);
            Some(with_best_picture(r, &mut *names, cx, el, shows))
        }
        _ => None,
    };
    // An object DiaCraft does not draw is a `Foreign` shape on its frame, counted by kind.
    let object: Option<&'static str> = match (kind, shows) {
        (Kindof::Object(word), _) => Some(word),
        (Kindof::Frame, Some(FrameShows::Object)) => Some("frame_object"),
        _ => None,
    };
    // What a frame's object is called, for the placeholder it gets when it has no picture: found here, before any child's namespaces are in scope.
    let frame_label = (object == Some("frame_object")).then(|| frame_object_label(&mut *names, el));
    count_object(r, kind, object);
    r.take_shape()?;
    let mut attrs = names.attrs(el);
    r.saw_attrs(attrs.len());
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Shape;
    // The element's own markup that no field reads is the `.odg`'s, and goes in the shape's `odf` slot at the end, never in the VSDX `raw` and `passthrough`.
    let odf_kept = Kept::default();
    // The automatic style the shape named, as written (the shape's own slot holds the name).
    let style_name = held::named(r, cx.shared, &attrs, Ns::Draw, "style-name")?;
    if let Some(name) = attrs.take(Ns::Draw, "name") {
        r.take_bytes(name.len().saturating_mul(2))?;
        shape.name = Some(Arc::from(name));
        shape.name_u = Some(Arc::from(name));
    }
    let z = attrs.take(Ns::Draw, "z-index").and_then(units::integer);
    // Styles.
    let graphic = attrs.take(Ns::Draw, "style-name").and_then(|n| cx.set.find(r, Family::Graphic, n, cx.file));
    let paragraph = attrs.peek(Ns::Draw, "text-style-name").and_then(|n| cx.set.find(r, Family::Paragraph, n, cx.file));
    // The words of an object are markup kept as it was, and no row says what the style that it names for them does.
    if let Some(name) = attrs.peek(Ns::Draw, "text-style-name").filter(|_| object.is_some()) {
        super::empty_text::hold_whole(r, name)?;
    }
    let style = super::shape_style(r, &mut *cx, graphic, paragraph, !copy, super::Turns::of(kind, shows))?;
    let mut sheet = Sheet { links: style.links, ..Sheet::default() };
    // Layer.
    if let Some(layer) = attrs.peek(Ns::Draw, "layer")
        && let Some(at) = {
            r.report.work.name_lookups = r.report.work.name_lookups.saturating_add(1);
            pcx.layers.get(layer).copied()
        }
    {
        attrs.take(Ns::Draw, "layer");
        put(r, &mut sheet, "LayerMember", cells::text(&at.to_string()))?;
    }
    Ok(Box::new(ShapeRead {
        names,
        cx,
        el,
        kind,
        pcx,
        sc,
        ordinal,
        id,
        copy,
        bound,
        shows,
        object,
        frame_label,
        attrs,
        shape,
        odf_kept,
        style_name,
        z,
        graphic,
        style,
        sheet,
        work: new_work(),
    }))
}

/// The transform, the glued ends and the 1-D or 2-D frame.
#[inline(never)]
fn frame_and_ends(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    let transform = match state.attrs.peek(Ns::Draw, "transform") {
        None => None,
        Some(_) if state.kind == Kindof::Group => None,
        Some(text) => match parse_transform(r, text) {
            Some(t) => {
                state.attrs.take(Ns::Draw, "transform");
                Some(t)
            }
            None => {
                r.warn("transform_unreadable", || "a shape's turn cannot be read, so it stands upright".to_owned());
                None
            }
        },
    };
    state.work.transform = transform;
    // The frame, and what is glued at each end of a connector.
    let ends = glued_ends(r, &mut state.attrs, (state.kind, state.el), &*state.sc);
    state.work.ends = ends;
    let one_d = matches!(state.kind, Kindof::Line | Kindof::Connector | Kindof::Object("measure"));
    state.work.one_d = one_d;
    let reversed = !state.copy && points_reversed(r, &*state.cx, state.kind, &state.attrs)?;
    let (w, h, bounds) = if state.kind == Kindof::Group {
        (0.0, 0.0, Bounds { x0: 0.0, x1: 0.0, y0: 0.0, y1: 0.0 })
    } else if one_d {
        let (w, h, bounds, l) = read_line(r, &mut state.attrs, &mut state.sheet, state.work.transform.as_ref(), state.pcx.height, ends, reversed)?;
        state.work.line = Some(l);
        (w, h, bounds)
    } else {
        let (w, h, bounds, shear) = read_2d(r, &mut state.attrs, &mut state.sheet, state.kind, state.work.transform.as_ref(), &*state.pcx)?;
        state.work.sheared = shear;
        (w, h, bounds)
    };
    state.work.w = w;
    state.work.h = h;
    state.work.bounds = bounds;
    Ok(())
}

/// The group members and the group's place.
fn group_members(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    // A group's frame is the box of its members: they are read first, and then measured in it.
    if state.kind == Kindof::Group {
        if state.sc.depth >= MOST_GROUP_DEPTH {
            return Err(OdgError::TooComplex { what: "groups nested", max: MOST_GROUP_DEPTH as u64 });
        }
        state.sc.depth += 1;
        let parent = state.sc.group_ordinal.replace(state.ordinal);
        let above = state.cx.shared.master_geometry.enter(entry_of(state).and_then(|entry| entry.master));
        let level = super::super::read_level(r, &mut *state.names, &mut *state.cx, state.el, &mut *state.pcx, &mut *state.sc, false);
        state.cx.shared.master_geometry.leave(above);
        state.sc.group_ordinal = parent;
        state.sc.depth -= 1;
        place_group(r, state, level?)?;
    }
    style_mirrors_of_picture(r, &*state.cx, &mut state.sheet, (state.shows.as_ref(), state.graphic))?;
    Ok(())
}

/// The group's frame on the page, its pose and its members' formulas, once the members are read.
#[inline(never)]
fn place_group(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>, level: Level) -> Result<(), OdgError> {
    let Level { shapes, passthrough, face } = level;
    state.odf_kept.kept = if own_points(state) { connectors::points::without_points(&passthrough) } else { passthrough };
    state.work.members = shapes;
    // The frame of the group on the page: turned or flipped, or the box of its members, which the frame DiaCraft's document file keeps or the group's own
    // face may replace.
    let styled = style_group_frame(r, &*state.cx, state.graphic);
    let (placed, nowhere) = super::own_frame::place(
        r,
        (&state.pcx.groups, state.bound, &state.shape, styled),
        (&mut state.sheet, &mut state.work.members, &mut state.sc.index, state.ordinal),
        face.map(|(built, mark)| (*built, mark)),
    )?;
    (state.work.w, state.work.h, state.work.bounds, state.work.group_words, state.work.corners) = placed;
    state.work.nowhere = nowhere;
    // The group's own angle, which the group round it takes away again if it is turned, and puts back.
    state.work.own_turn = entry_of(state).and_then(|entry| entry.frame).or(styled).and_then(|kept| kept.own_turn);
    if let Some(turn) = state.work.own_turn {
        turned::put_own_turn(r, &mut state.sheet, turn)?;
    }
    for member in &mut state.work.members {
        if let Some(turn) = member.own_turn.take() {
            turned::put_own_turn(r, Arc::make_mut(&mut member.shape.sheet), turn)?;
        }
        if let Some(place) = member.line_place.take() {
            place.restore(Arc::make_mut(&mut member.shape.sheet));
        }
    }
    put_member_formulas(r, &mut state.work.members)?;
    inherited_frame::end_members(r, state)?;
    state.shape.kind = ShapeType::Group;
    Ok(())
}

/// Whether the shape is a group whose entry says that its `draw:glue-point` elements are its own connection points: the save made them from the rows, which the entry or the group's
/// master holds, so they make no row and are no markup of another program to keep. A copy is read without DiaCraft's data.
fn own_points(state: &ShapeRead<'_, '_, '_, '_>) -> bool {
    state.kind == Kindof::Group && !state.copy && entry_of(state).is_some_and(|entry| entry.glue == Some(GroupGlue::Own))
}

/// What DiaCraft's document file says of a group, before it is put on the group.
pub(super) fn entry_of<'s>(state: &'s ShapeRead<'_, '_, '_, '_>) -> Option<&'s GroupEntry> {
    state.bound.get(&state.pcx.groups, state.shape.name_u.as_deref().unwrap_or_default())
}

/// The glue rows and the style's local cells.
#[inline(never)]
fn glue_rows(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    let place = turn_text(r, &mut state.sheet, state.kind, state.work.text_turn, state.work.boxed)?;
    state.work.place = place;
    let corners = state.work.corners.take();
    state.work.corners = turned::corners_of(state.kind, corners, &state.sheet, state.work.line);
    // The four standard connection rows, shared by shapes of one size, and the glue points a shape lists.
    if !own_points(state) {
        let listed = state.work.extra_glue.len();
        let element_glue = connectors::glue_points(r, &mut *state.names, state.el, (state.work.w, state.work.h), state.work.u, listed, place)?;
        state.work.extra_glue.extend(element_glue);
    }
    let (standard_glue, extra_glue) =
        own_glue(&*state.cx, (state.kind, state.copy, state.graphic), state.work.standard_glue, std::mem::take(&mut state.work.extra_glue));
    state.work.standard_glue = standard_glue;
    state.work.extra_glue = extra_glue;
    state.work.extra_glue.extend(rows_for_ends(r, &*state.sc, state.el, state.work.line.as_ref(), state.pcx.height)?);
    connection_rows(
        r,
        &mut *state.cx,
        &mut state.sheet,
        (state.work.w, state.work.h, state.work.u),
        (state.work.standard_glue, place),
        std::mem::take(&mut state.work.extra_glue),
    )?;
    // The style's local cells.
    sheets::apply(r, &mut state.sheet, clone_out(&state.style.local))?;
    if flat_ends(r, &mut *state.cx, state.graphic, matches!(state.kind, Kindof::Line | Kindof::Object("measure")))? {
        put(r, &mut state.sheet, "LineCap", cells::plain(1.0))?;
    }
    Ok(())
}

/// The text box, picture or object container and the text.
fn text_container(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    // Text, pictures, and the children kept.
    // A frame's text box or picture is read within its own namespace declarations.
    let mut shown_image = None;
    // What each paragraph of the shape's text named; the text's `.odg` data is made at the end, from the rows as they are then.
    let mut text_paragraphs: Vec<text::ParaOdf> = Vec::new();
    let mut bare_text = false;
    let (container, inner) = match state.shows {
        Some(FrameShows::Text(text_box)) => {
            let mark = state.names.enter(text_box);
            (Some(text_box), mark)
        }
        Some(FrameShows::Image(image)) => {
            let mark = state.names.enter(image);
            state.shape.kind = ShapeType::Foreign;
            let mut foreign = picture(r, &mut *state.names, &mut *state.cx, image)?;
            // The words in the image are the shape's own where the frame's data says so, a copy's too, and another program's markup elsewhere.
            let own_words = state.graphic.and_then(|g| state.cx.set.get(g)).is_some_and(|s| !s.common && are_the_shapes(&s.dia.tier2));
            keep_in_image(r, &mut *state.names, image, &mut foreign, own_words)?;
            replacement(r, &mut *state.names, &mut *state.cx, state.el, image, &foreign)?;
            state.shape.foreign = Some(Arc::new(foreign));
            (own_words.then_some(image), mark)
        }
        // An object frame shows its replacement image, the first `draw:image` it holds, when it has one.
        Some(FrameShows::Object) => {
            state.shape.kind = ShapeType::Foreign;
            let mut mark = 0;
            if let Some(image) = replacement_image(&mut *state.names, state.el) {
                mark = state.names.enter(image);
                let mut foreign = picture(r, &mut *state.names, &mut *state.cx, image)?;
                keep_in_image(r, &mut *state.names, image, &mut foreign, false)?;
                state.shape.foreign = Some(Arc::new(foreign));
                shown_image = Some(image);
            }
            (None, mark)
        }
        None => (if state.kind == Kindof::Group || state.object.is_some() { None } else { Some(state.el) }, 0),
    };
    if state.object.is_some() && state.shape.kind != ShapeType::Foreign {
        state.shape.kind = ShapeType::Foreign;
    }
    mark_object(r, &mut state.sheet, &state.shape, state.object, state.frame_label)?;
    if let Some(container) = container {
        let t = text::read(r, &mut *state.names, &mut *state.cx, container, &state.style.text_layers, state.style.text_size)?;
        let in_image = matches!(state.shows, Some(FrameShows::Image(_)));
        state.work.empty_text = t.text.is_none();
        // An empty paragraph in an image is LibreOffice's, which writes one in each.
        bare_text = !in_image && state.work.empty_text && beside_text::holds_bare_paragraph(&mut *state.names, container);
        if in_image {
            state.work.beside_text = beside_text::keep_lists(r, &mut *state.names, &t)?;
        } else if shows_text(state.shows.as_ref()) {
            state.work.beside_text = beside_text::keep_box(r, &mut *state.names, container, &t, &mut state.odf_kept.kept)?;
        } else {
            (state.work.beside_text, state.work.among_text) = beside_text::keep_among(r, &mut *state.names, &t)?;
        }
        empty_text::put_rows(r, state, &t, in_image)?;
        state.shape.text = t.text.map(Arc::new);
        text_paragraphs = t.odf;
        mark_text_object(r, &mut state.sheet, t.holds_object)?;
    }
    state.names.leave(inner);
    state.work.shown_image = shown_image;
    state.work.text_paragraphs = text_paragraphs;
    state.work.bare_text = bare_text;
    Ok(())
}

/// The label angle, the kept children, the alt text and the attributes.
#[inline(never)]
fn kept_and_attributes(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    // The default is for a connector whose style carries no data of DiaCraft's (a drawing of another program, or a shape DiaCraft gave none): where it carries some, the data is the
    // shape as DiaCraft had it, a text that turns with its line included (a one-dimensional master with no `TxtAngle`), and the overlay below gives it. A save of a connector the
    // default turned carries its `TxtAngle`, so the label stays level once the style holds data.
    let carries_data = !state.copy && state.graphic.and_then(|g| state.cx.set.get(g)).is_some_and(|s| !s.common && more_than_units(&s.dia.tier2));
    put_default_label_angle(
        r,
        &mut state.sheet,
        carries_data,
        (state.kind, state.sc.depth, state.work.transform.is_some(), state.shape.text.is_some()),
        state.work.place.angle,
    )?;
    // Children of the element that are not text: kept, in place.
    let keep = match (state.kind, state.shows) {
        (Kindof::Frame, Some(FrameShows::Object)) => Keep::AllBut(state.work.shown_image),
        (Kindof::Frame, _) => Keep::AllBut(state.shows.and_then(FrameShows::child)),
        _ if state.object.is_some() => Keep::AllBut(None),
        (Kindof::Group, _) => Keep::Members,
        _ => Keep::NotText { empty: state.work.empty_text },
    };
    // The title and the description are rows of the `User` section, and the elements that became rows are not kept.
    let alt = alt::find(&mut *state.names, state.el);
    alt.put(r, &mut state.sheet)?;
    let element = (&mut *state.names, state.el);
    keep_children(r, &mut *state.cx.shared, element, &mut state.odf_kept.kept, keep, &alt, &state.work.among_text)?;
    state.work.alt = alt;
    // Attributes not mapped: kept as the file has them (`keep_attributes`).
    state.odf_kept.raw = keep_attributes(r, &*state.names, &state.attrs, state.cx.legacy)?;
    Ok(())
}

/// What the document file says of a group, put on it: its words that no face says, its cells and links, and the ends that are glued.
fn overlay_of_entry(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    let held = if state.kind == Kindof::Group { entry_of(state) } else { None };
    if let Some(words) = held.and_then(|entry| entry.words.clone()) {
        // The words the group hides, or none where it took its master's away: the words another program gave the group are put over this below.
        state.shape.text = Some(words);
    }
    let entry = put_group_entry(
        r,
        &mut *state.pcx,
        (state.kind, state.bound),
        &mut state.shape,
        &mut state.sheet,
        (&state.work.members, state.sc.depth == 0),
    )?;
    state.work.frame_formulas = entry.formulas;
    state.work.group_ends = entry.ends.map(Box::new);
    state.work.entry_markers = entry.markers;
    carried_glue::keep_connects(r, state, entry.glue)
}

/// The tier 2 overlay and the tier 3 judgement.
fn tier2_overlay(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<(), OdgError> {
    // Tier 2: what the shape's own automatic style carries over what its native markup gave. A copy is read without it; a group's own style carries none.
    overlay_of_entry(r, state)?;
    // The markers the `vsdx` shell of a shape written as one element holds.
    let mut own_markers: Vec<Arc<Shape>> = Vec::new();
    let words = state.work.group_words.take();
    state.work.master_words = words.as_ref().is_some_and(|words| words.of_master);
    put_face_words(r, &mut state.shape, &mut state.sheet, words)?;
    let (mut stale, mut stale_link, mut natives) = (Vec::new(), None, None);
    let mut carried = turned::Carried::default();
    // The outline DiaCraft's data carried: the cells' outline is then not the element's, and no value of the element's outline is held beside them.
    let mut geometry_carried = false;
    // Whether DiaCraft's data carried the rows of a gradient: the cells are then the model's own, and no value of a gradient of DiaCraft's own is held beside them.
    let mut apart = Apart::default();
    // What a custom shape's markup says of an extrusion, and what is to be read of it.
    let mut extruded = None;
    let set = state.cx.set;
    let own = state.graphic.and_then(|g| set.get(g)).filter(|s| !s.common && !state.copy);
    if !state.copy && state.kind != Kindof::Group {
        if let Some(dia) = own.filter(|s| more_than_units(&s.dia.tier2)) {
            let (mut tier2, outline, unsettled) = match state.work.of_master.take() {
                Some(of_master) => of_master.into_parts(),
                None => (crate::ext::payload::decode(r, &dia.dia.tier2)?, None, Unsettled::default()),
            };
            let (frame, unread) = inherited_frame::put_in(r, state, &mut tier2)?;
            state.work.carried_box = beside_text::put_back_markup(&mut tier2, &mut state.odf_kept);
            state.work.positions = member_positions(r, &*state.sc, dia, &tier2, (state.id, state.ordinal), state.work.bounds, state.work.line)?;
            state.work.line_place = tier2.line_place.take().filter(|_| state.sc.depth > 0 && state.work.one_d);
            // A member's carried place and size are measured as the markup's are, before what tier 3 judges of them. A segment written as an outline has no end in
            // its markup: its data says its places on the page, and the group measures them with the rest.
            let outlined = matches!(state.kind, Kindof::Polyline | Kindof::Path) && crate::ext::tier3::carries_segment(&tier2);
            let member = state.sc.depth > 0 && !outlined;
            let said = tier2.cells.get("Angle").and_then(|c| c.value.clone());
            let resized = keep_markup_places((member, said_by_the_markup(state)), &state.sheet, &mut tier2);
            let angle_stands = tier2.cells.get("Angle").is_some_and(|c| c.value == said);
            // A connector's rows are judged by the path of the file, before tier 3 judges the rest (its element has no outline kind).
            let words = state.shape.text.is_some() || tier2.text.is_some();
            let d = state.names.attrs(state.el).peek(Ns::Svg, "d");
            let first = MarkupRoute::first_row(state.kind, &state.sheet);
            let routed_anew = judge_route(r, (state.kind == Kindof::Connector, d, state.sc.depth == 0, words), &mut state.sheet, &mut tier2)?;
            // Tier 3: an item whose native outputs changed since DiaCraft wrote it (LibreOffice edited the path, the text, the name or a line end) is left out, and what
            // the markup says stands.
            outlined_line::follow_the_move(r, state, (&unsettled, &mut tier2))?;
            let markup = (&state.shape, &state.sheet, &state.style.local);
            (stale, stale_link, natives) = judge_tier2(r, &mut *state.names, state.el, (state.kind, outline), markup, &mut tier2)?;
            let of_master = settle(r, unsettled, (&mut state.sheet, &mut tier2, &mut stale))?;
            stale.extend(routed_anew.into_iter().chain(unread));
            apart = Apart::of(&tier2);
            theme_unsaid::look_of_the_markup(r, state, &mut tier2)?;
            stale_sizes(r, resized, &mut stale)?;
            if tier2.text_end {
                text::last_break::put_back(r, &mut state.shape)?;
            }
            // The same for what the data says of the extrusion, which is judged part by part.
            extruded = extrudes(state.kind, state.object)
                .then(|| extrude::judge_data(r, &mut *state.names, (set, state.el, state.graphic), &mut tier2, (&mut stale, &mut natives)))
                .transpose()?;
            reconcile_route(r, (state.work.has_connector_path, state.sc.depth == 0, words), &mut state.sheet, &mut tier2)?;
            geometry_carried = of_master || carries_geometry(&tier2);
            carried = turned::Carried { angle_stands, ..turned::Carried::of(&tier2, geometry_carried) };
            hold_text_markup(r, state, &mut tier2)?;
            // The glue points the markup gave, whose rows a carried `Connection` section replaces: a row of it that is still what its element gives has the element held again.
            let carries_points = tier2.sections.iter().any(|s| s.name.as_str() == "Connection");
            let glue = if carries_points { connectors::markup_glue_rows(&state.sheet) } else { Vec::new() };
            // The glue DiaCraft's data carries: a `Connect` row of the page for each end the markup cannot glue, kept for the page to take once it is numbered.
            let mut carried_glue = std::mem::take(&mut tier2.connects);
            // An end glued to a connector is written free and its glue is carried: it holds only while the markup puts the end where the carried cells do. An end another program
            // moved is free at the markup's place, and the carried formula is not taken (the cells win over carried data).
            keep_glue_held(&mut tier2, &state.sheet, &mut carried_glue);
            // (Words or letters that another program changed are the shape's own.)
            state.work.master_words = tier2.master_words
                && !stale.iter().any(|key| matches!(key, crate::ext::fingerprint::Key::Text | crate::ext::fingerprint::Key::Format));
            own_markers = shell_markers(r, tier2.vsdx.as_deref(), state.sc.depth)?;
            state.work.file_route = MarkupRoute::put_data(r, first, tier2, (&mut state.shape, &mut state.sheet))?;
            inherited_frame::end(r, state, frame)?;
            carried.segment = outlined && outlined_line::measure(state);
            if state.work.one_d && !carries_points {
                side_middles::follow_the_size(r, &mut state.sheet)?;
            }
            carried_glue::glue_as_carried(r, state, carried_glue)?;
            connectors::restore_held_glue(r, &mut state.sheet, &glue)?;
            state.work.carries_tier2 = true;
        } else if let Some(dia) = own {
            // Units alone are no data a shape carries: they go over what the markup gave, and nothing else is judged.
            on_styled(r, &dia.dia.tier2, &mut state.sheet)?;
        }
    } else if let Some(dia) = own.filter(|_| state.cx.package.is_none()) {
        // A group of a flat drawing says its units on its own style: a package's says them in its entry.
        on_styled(r, &dia.dia.tier2, &mut state.sheet)?;
    }
    state.work.own_markers = own_markers;
    state.work.stale = stale;
    state.work.stale_link = stale_link;
    state.work.natives = natives;
    state.work.carried = carried;
    state.work.geometry_carried = geometry_carried;
    state.work.apart = apart;
    state.work.extruded = extruded;
    Ok(())
}

/// The extrusion, the held data, the children and the markers.
fn finish_shape(r: &mut Reader, mut state: Box<ShapeRead<'_, '_, '_, '_>>) -> Result<Box<Built>, OdgError> {
    // The effect cells of an extrusion the markup says: of a shape with no data of DiaCraft's all of them, of one with some what another program changed.
    let record = extrudes(state.kind, state.object)
        .then(|| extrude::read_into(r, &mut *state.names, (state.cx.set, state.el, state.graphic), state.work.extruded.take(), &mut state.sheet))
        .transpose()?
        .flatten();
    if state.work.carries_tier2 {
        // The elements are what another program edits, and DiaCraft's data may have been kept through an edit: where a carried row says another text, the element's stands.
        let given = state.work.alt.reconcile(r, &mut state.sheet)?;
        let link = (state.shape.master, state.shape.master_shape);
        state.work.given_alt = (!given.is_empty() && link != (None, None)).then_some((link, given));
    }
    let natives = with_name(state.kind, &state.shape, state.work.natives.take());
    // The `.odg` data of the shape: what no field reads, the style it named, the values its styles and its element hold beside their stand-in cells, with the stamps of the cells as
    // read (after tier 2), the units no cell spells and the paragraphs of its text.
    let facts = held::Facts {
        kind: state.kind,
        el: state.el,
        attrs: &state.attrs,
        graphic: state.graphic,
        transform: state.work.transform.is_some(),
        one_d: state.work.one_d,
        style_name: state.style_name.take(),
        kept: state.odf_kept,
        paragraphs: state.work.text_paragraphs,
        frame_text: shows_text(state.shows.as_ref()),
        bare_text: state.work.bare_text,
        geometry_carried: state.work.geometry_carried,
        apart: state.work.apart,
        record,
    };
    let set = state.cx.set;
    let shared = &mut *state.cx.shared;
    held::shape_data(r, &mut *state.names, set, shared, &mut state.shape, &state.sheet, facts)?;
    if flat_ends(r, &mut *state.cx, state.graphic, matches!(state.kind, Kindof::Line | Kindof::Object("measure")))? {
        hold_no_cap(r, &mut *state.cx, &state.sheet, &mut state.shape)?;
    }
    beside_text::put_on_text(&mut state.shape, state.work.beside_text, state.work.carried_box);
    layer_stamp::stamp_layer(&state.attrs, &state.pcx.layers, &state.sheet, &mut state.shape);
    empty_text::hold(r, &mut state.cx.shared.text_stamps, state.work.empty_rows, (&state.sheet, &mut state.shape))?;
    state.shape.sheet = Arc::new(state.sheet);
    // The members, with the markers of the group's entry put back at their places (R28 item 4), or the markers of a shape written as one element.
    let mut children: Vec<Arc<Shape>> = state.work.members.into_iter().map(|b| Arc::new(b.shape)).collect();
    crate::members::delmarkers::put_back(
        &mut children,
        state.work.entry_markers.into_iter().filter(|(_, m)| crate::members::delmarkers::fits(m, state.sc.depth.saturating_add(1))).collect(),
    );
    children.extend(state.work.own_markers);
    state.shape.children = diacraft_doc::SharedVec::from_vec(children);
    let unrouted = state.kind == Kindof::Connector && state.work.line.is_some() && !state.work.has_connector_path && !state.work.geometry_carried;
    let skew = if unrouted { Skew::of(&state.attrs) } else { None };
    Ok(Box::new(Built {
        shape: state.shape,
        z: state.z,
        bounds: state.work.bounds,
        tier2: state.work.carries_tier2,
        unrouted,
        skew,
        file_route: state.work.file_route,
        given_alt: state.work.given_alt,
        master_words: state.work.master_words,
        positions: state.work.positions,
        corners: state.work.corners,
        carried: state.work.carried,
        line_place: state.work.line_place,
        own_turn: state.work.own_turn,
        nowhere: state.work.nowhere,
        sheared: state.work.sheared,
        stale: state.work.stale,
        stale_link: state.work.stale_link,
        natives,
        frame_formulas: state.work.frame_formulas,
        ends: state.work.group_ends,
    }))
}
