//! The phases of applying one shape's changes to its element.

use std::sync::Arc;

use diacraft_doc::{Cells, Section};

use super::super::compare::{FrameChange, PageDiff, ShapeDiff, WORDS_TURNED_GLUE, read_unflipped, turned_glue_refused};
use crate::ext::fingerprint::Fp;
use crate::ext::member_positions::AXES;
use crate::ext::native::segment_on_page;
use crate::read::Affine;
use crate::read::values::names::Ns;
use crate::write::elements::frame::Editor;
use crate::write::elements::geometry::PageWindow;
use crate::write::elements::own::{Tier2Delta, Tier2Edit};
use crate::write::elements::{picture_box, picture_words};
use crate::write::markup::scan::{Kind, ScanPage, ScanShape};
use crate::write::splice::shapes::extrude::Extruded;
use crate::write::splice::shapes::flip::{self, Form, Rewritten};
use crate::write::splice::shapes::route::{self, Route};
use crate::write::styling::stylemap::{Op, StyleEdit};
use crate::write::{SaveNote, WriteError, elements, paragraphs, styling};

/// What applying one shape's edit carries from phase to phase.
struct ShapeEdit<'a, 'e, 'w> {
    ed: &'a mut Editor<'e, 'w>,
    scan: &'a ScanPage,
    diff: &'a PageDiff,
    change: &'a ShapeDiff,
    shape: &'a ScanShape,
    poly1d: bool,
    who: (usize, u32),
    form: Form,
    rewritten: Option<(Rewritten, bool)>,
    made: ScanShape,
    grow: bool,
    written_outline: Option<Fp>,
    path_written: Option<Fp>,
    whole_written: Option<Fp>,
    path_subpaths: Option<usize>,
    extruded: Option<Extruded>,
    mirror: Option<Op>,
    base: Option<&'a Tier2Edit>,
    segment: Option<Tier2Edit>,
    flipped: Option<Tier2Edit>,
    outlined: Option<Tier2Edit>,
    stamped: Option<Tier2Edit>,
    carried_onto: Option<Tier2Edit>,
    /// The first paragraphs of an element that holds none, put in after every other edit of its content.
    first_text: Option<String>,
    /// What an element written empty is opened with: what stands before the glue points of a rewritten one (its title and description), and what stands after them (its text). The glue points
    /// of an element that is not rewritten are the first of the second.
    opening: (String, String),
}

impl ShapeEdit<'_, '_, '_> {
    /// Where the shape stands, for a line with no end.
    fn place(&mut self) -> Result<(), WriteError> {
        let rewritten = match self.form {
            Form::Rewrite { rename } => {
                let window = PageWindow::of(&self.change.sheet, &self.change.outer, (self.diff.width, self.diff.height));
                Some((self.ed.rewritten_outline(&self.change.sheet, window)?, rename))
            }
            _ => None,
        };
        self.rewritten = rewritten;
        self.made = ScanShape { kind: if self.rewritten.is_some() { Kind::Custom } else { self.shape.kind }, ..*self.shape };
        // A turn that would leave a glued point elsewhere than the model's row is refused in words.
        if turned_glue_refused(self.change, self.made.kind, self.rewritten.is_some(), self.form) {
            return Err(WriteError::Unsupported(WORDS_TURNED_GLUE));
        }
        Ok(())
    }

    /// The layer the save declares that the model put the shape on.
    fn layer(&mut self) -> Result<(), WriteError> {
        if let Some(name) = &self.change.layer {
            self.ed.set_layer(self.shape, name)?;
        }
        Ok(())
    }

    /// The `draw:name` of a shape or a group the person renamed.
    fn name(&mut self) -> Result<(), WriteError> {
        if let Some(name) = &self.change.group_name {
            return match name {
                Some(name) => self.ed.set_name(self.shape, name),
                None => self.ed.take_name(self.shape),
            };
        }
        if let Some(name) = self.change.tier2.as_ref().and_then(|t| t.delta.draw_name.as_deref()) {
            self.ed.set_name(self.shape, name)?;
        }
        Ok(())
    }

    /// The outline of a segment the file holds as a polyline is written from the model when its ends, its flips or its geometry changed: the box, the view box and the data. The tier 2 that carries the
    /// segment's frame is made again from the model with it, and the fingerprint of the outline written is stamped.
    fn outline(&mut self) -> Result<(), WriteError> {
        let mut written_outline: Option<Fp> = None;
        if self.poly1d {
            if !matches!(self.change.frame, FrameChange::None) || self.change.geo.is_some() || mirrored_in_place(self.change) {
                written_outline = Some(super::write_segment(self.ed, self.shape, self.change, self.diff.height)?);
            }
        } else {
            super::write_frame(self.ed, (self.shape, &self.made), self.change, self.form, self.who)?;
        }
        super::write_flip_form(self.ed, self.shape, self.change, self.form, self.rewritten.as_ref().map(|(_, rename)| *rename))?;
        self.written_outline = written_outline;
        Ok(())
    }

    /// A custom shape that holds text after a retext has `draw:auto-grow-height="false"` in its style (the retext row), and so does an element rewritten as one that holds text.
    fn auto_grow(&mut self) {
        self.grow = (self.shape.kind == Kind::Custom && self.change.text.as_ref().is_some_and(paragraphs::text::TextEdit::holds_text))
            || (self.rewritten.is_some() && super::holds_text(self.ed, self.shape, self.change));
    }

    /// The outline is written before the style: the rows carried beside a path are stamped with the text written. The style, the frame's
    /// `draw:auto-grow-height`, and what DiaCraft's extension carries of the shape (a group's own style carries none).
    fn style_and_data(&mut self) -> Result<(), WriteError> {
        let (mut path_written, mut whole_written, mut path_subpaths) = (None, None, None);
        if !self.poly1d
            && self.rewritten.is_none()
            && let Some(geo) = self.change.geo.as_ref()
        {
            let window = PageWindow::of(&self.change.sheet, &self.change.outer, (self.diff.width, self.diff.height));
            let outlined = self.ed.outline(self.shape, geo, window)?;
            if !outlined.wrote.is_empty() {
                self.ed.kid_edits.push((self.change.ord, outlined.wrote));
            }
            (path_written, whole_written, path_subpaths) = (outlined.path, outlined.whole, outlined.subpaths);
        }
        self.path_written = path_written;
        self.whole_written = whole_written;
        self.path_subpaths = path_subpaths;
        self.extruded = super::extrude_shape(self.ed, self.shape, self.change, self.rewritten.is_some())?;
        self.base = self.change.tier2.as_ref().filter(|_| !self.change.group);
        Ok(())
    }

    /// A segment whose outline was not written (its ends did not move: an end lost its glue and kept its place) still carries its end cells.
    fn segment_style(&mut self) -> Result<(), WriteError> {
        if self.poly1d {
            // The model measures the cells of a shape in a group from the group, so a segment that is in one, or was, has its cells carried again.
            let in_group = self.shape.parent != 0 || self.change.outer != Affine::IDENTITY;
            match self.base {
                Some(t) if self.written_outline.is_some() || in_group => {
                    let mut edit = super::segment_edit(t, self.written_outline);
                    on_page(&mut edit.delta, self.change);
                    self.segment = Some(edit);
                }
                Some(t) if !t.rebuilt.is_empty() => self.segment = Some(super::whole_frame(t)),
                _ => {}
            }
        }
        self.mirror = super::picture_mirror(self.ed, self.shape, self.change, self.form)?;
        let flipped = {
            let edit = current(self.base, &self.segment, &self.flipped, &self.outlined, &self.stamped, &self.carried_onto);
            edit.and_then(|edit| super::flip_data(self.change, edit, self.form, self.rewritten.as_ref().map(|(made, _)| made)))
        };
        self.flipped = flipped;
        Ok(())
    }

    /// What the save writes of a connector's path, for the stamp of the rows carried beside it: `None` when it writes none and carries no rows, so that the file's stamp stays, and for a figure.
    /// **Rows that the save puts beside a path it keeps are stamped with that path**: it draws no line jump, and another program that routes the connector anew writes another.
    fn path_of_route(&mut self) -> Result<Option<elements::own::OutlineWrite>, WriteError> {
        if !self.change.connector || self.poly1d {
            return Ok(None);
        }
        if let Some(Route::Path(segs)) = &self.change.route {
            let written = route::text(segs, self.diff.height).filter(|_| route::is_routed(&self.change.sheet));
            let stamp = |path: &str| crate::ext::tier3::route_fp(path).filter(|_| !self.ed.legacy);
            return Ok(written.map(|(path, _)| elements::own::OutlineWrite::Route(stamp(&path))));
        }
        if !self.base.is_some_and(|edit| edit.delta.sections.iter().any(is_outline)) {
            return Ok(None);
        }
        let path = self.ed.path_held(self.shape)?;
        Ok(Some(elements::own::OutlineWrite::Route(path.as_deref().and_then(crate::ext::tier3::route_fp))))
    }

    /// The rows carried beside a path this save wrote are stamped with the text written (tier 3), and all of them are carried where a read of the path does not make a section for each.
    fn stamps(&mut self) -> Result<(), WriteError> {
        let route = self.path_of_route()?;
        let outlined = {
            let edit = current(self.base, &self.segment, &self.flipped, &self.outlined, &self.stamped, &self.carried_onto);
            let wrote = self.path_written.is_some() || self.whole_written.is_some() || self.path_subpaths.is_some() || route.is_some();
            edit.filter(|_| wrote).map(|edit| {
                let mut edit = edit.clone();
                if let Some(route) = route {
                    // Rows with nothing to stamp them with would stand over every later route: they stay out, and the file draws its own.
                    if route == elements::own::OutlineWrite::Route(None) && !matches!(self.change.route, Some(Route::Path(_))) {
                        edit.delta.sections.retain(|section| !is_outline(section));
                    }
                    edit.outline = route;
                }
                if let Some(subpaths) = self.path_subpaths {
                    flip::carry_outline(&mut edit.delta, &self.change.sheet, subpaths);
                }
                if edit.outline == elements::own::OutlineWrite::Path
                    && let Some(path) = self.path_written
                {
                    edit.outline = elements::own::OutlineWrite::Written(path);
                }
                if let Some(whole) = self.whole_written {
                    edit.outline = elements::own::OutlineWrite::Whole(whole);
                }
                edit
            })
        };
        self.outlined = outlined;
        let stamped = {
            let edit = current(self.base, &self.segment, &self.flipped, &self.outlined, &self.stamped, &self.carried_onto);
            edit.zip(self.extruded.as_ref()).map(|(edit, done)| super::stamped_edit(edit, done))
        };
        self.stamped = stamped;
        Ok(())
    }

    /// Only the ends glued to a shape the save writes as a connector are carried in the data: an end glued to another shape is written with its glue, as before.
    fn carried_ends(&mut self) {
        let carried_onto = {
            let edit = current(self.base, &self.segment, &self.flipped, &self.outlined, &self.stamped, &self.carried_onto);
            edit.filter(|edit| !edit.onto.is_empty()).map(|edit| {
                let mut edit = edit.clone();
                edit.onto.retain(|glue| glue.to_part.is_some_and(|part| self.ed.onto_targets.contains(&(glue.to_sheet, part))));
                edit
            })
        };
        self.carried_onto = carried_onto;
    }

    /// A picture frame's box as `fo:clip` says it: the attribute written, and the cells it gives back left out of what is carried.
    fn picture_clip(&mut self) -> Result<Option<Op>, WriteError> {
        if self.shape.kind != Kind::Frame {
            return Ok(None);
        }
        let edit = current(self.base, &self.segment, &self.flipped, &self.outlined, &self.stamped, &self.carried_onto);
        let Some(model) = edit.map(|edit| Arc::clone(&edit.model)).filter(|model| !picture_words::is_object(model)) else { return Ok(None) };
        let Some(media) = model.foreign.as_ref().and_then(|foreign| foreign.picture.as_ref()) else { return Ok(None) };
        let held = self.ed.own_style_says(self.shape, Ns::Fo, "clip")?;
        let (unit, ed) = (self.ed.unit, &mut *self.ed);
        let said = picture_box::box_said(&self.change.sheet, held.as_deref(), || ed.picture_size(media), unit);
        if !said.given.is_empty() {
            let given_back = edit.map(|edit| picture_box::not_carried(edit, &said.given));
            self.carried_onto = given_back;
        }
        Ok(said.op)
    }

    /// What the style says besides what the restyle does: a flipped picture's mirror, a picture's crop, and the colour of an extrusion's sides.
    fn style_extras(&mut self) -> Result<(), WriteError> {
        let mut extra: Vec<Op> = self.mirror.take().into_iter().collect();
        extra.extend(self.picture_clip()?);
        extra.extend(self.extruded.take().and_then(|done| done.colour).map(styling::stylemap::secondary_colour));
        extra.extend(self.base.filter(|_| self.rewritten.is_some()).and_then(|edit| edit.block.wrap_of_custom()));
        let tier2 = current(self.base, &self.segment, &self.flipped, &self.outlined, &self.stamped, &self.carried_onto);
        // (A rewrite of the element can carry the outline or the master as DiaCraft's data, which the comparison did not know of.)
        let drawn = tier2.is_some_and(|edit| edit.delta.sections.iter().any(is_outline) || edit.model.master.is_some());
        let style = self.change.style.as_ref().and_then(|edit| edit.for_element(drawn));
        if (style.is_some() || self.grow || tier2.is_some() || !extra.is_empty())
            && let Some(carried) = self.ed.restyle(&self.made, style.unwrap_or(&StyleEdit::default()), self.grow, tier2, self.diff.page_at, extra)?
        {
            self.ed.tier2_edited.push((self.change.ord, carried));
        }
        Ok(())
    }

    /// The paragraphs an edit of the text changed, or the first ones of an element that holds none ([`ShapeEdit::first_content`]), or the look of the empty one where a format was set on no words.
    fn text(&mut self) -> Result<(), WriteError> {
        if let Some(edit) = &self.change.text {
            // (The place of the shape was found once for the page: a search of the page for each edited shape grows with the square of the edits.)
            let model = edit.at.as_ref().and_then(|at| self.ed.doc.shape(at)).map(|shape| &**shape);
            let picture = self.ed.picture_words_images(self.shape, model, edit);
            let picture_image = picture.as_ref().map(|found| found.chosen);
            let mut done = if let Some(image) = self.ed.image_without_words(self.shape, picture_image) {
                self.ed.first_words(self.shape, edit, image)?
            } else if self.ed.holds_no_paragraph(self.shape) {
                let (paragraphs, done) = self.ed.first_paragraphs(self.shape, edit)?;
                self.first_text = Some(paragraphs);
                done
            } else {
                self.ed.retext(self.shape, edit, self.who, picture_image)?
            };
            // The same edit in each image that held the same words, and the check of the bytes made reads the image written.
            // Each goes through the kids of the frame once more, which is counted.
            let kids = self.ed.kids_of(self.shape).len();
            for &same in picture.iter().flat_map(|found| found.same.iter()) {
                self.ed.work.charge_steps(kids)?;
                self.ed.retext(self.shape, edit, self.who, Some(same))?;
            }
            done.expect.extend(picture.and_then(|found| found.nth).map(|nth| paragraphs::zero::Expect::Image { nth }));
            self.ed.note_links_left(done.links_left, self.who)?;
            if !done.styles.is_empty() {
                self.ed.inserted.push((self.change.ord, done.styles));
            }
            if !done.expect.is_empty() {
                self.ed.zero.push((self.change.ord, done.expect));
            }
        } else if let Some(edit) = self.change.tier2.as_ref().filter(|edit| paragraphs::text::has_a_look(Some(*edit))) {
            self.ed.dress_empty_paragraph(self.shape, &edit.model.sheet)?;
        }
        Ok(())
    }

    /// The connection points the model changed, and those a turn, a flip or a resize moved, as glue points of the file. A rewritten element's are written with it
    /// (`flip::Editor::rewrite_element`). An element that says no flips of its own has its points in the frame it says, and keeps the elements it has through a flip that changes no row.
    fn glue(&mut self) -> Result<(), WriteError> {
        let Some(glue) = self.change.glue_rows.as_ref().filter(|_| self.rewritten.is_none()) else { return Ok(()) };
        let unflipped = if self.form.is_data() { Some(read_unflipped(glue, (false, self.ed.transform_flips(self.shape)?))) } else { None };
        let glue = unflipped.as_ref().unwrap_or(glue);
        if glue.moved || glue.now != glue.was {
            let wrote = self.ed.glue_edit(self.scan, self.shape, self.change.ord, glue)?;
            if !wrote.attributes.is_empty() {
                self.ed.kid_edits.push((self.change.ord, wrote.attributes));
            }
            self.opening.1.push_str(&wrote.unplaced);
        }
        Ok(())
    }

    /// The title and the description: the elements `svg:title` and `svg:desc`.
    fn alt(&mut self) -> Result<(), WriteError> {
        if let Some(alt) = &self.change.alt {
            if flip::is_empty_element(self.shape) {
                self.opening.0 = self.ed.first_alt(self.shape, alt)?;
            } else {
                self.ed.alt_text(&self.made, alt)?;
            }
        }
        Ok(())
    }

    /// **The route is written from the cells when the connector was routed anew; otherwise the file's own path is kept, and a change of the page's height shifts it**.
    /// The height edit keeps `PinY`, so every end of the page moves down it by what the page grew, and the path, which is a fixed distance
    /// from the page's top, goes with them. A route the writer cannot write (a hop) is kept as the file has it and said, shifted too: the path and the ends
    /// then differ by the hop, as they did before the page changed, and not by the page. **It is said in the save that keeps the path for it, and not again** at the saves after
    /// it that only change the page's height (`classify` gives such a connector no route, so it reaches the shift below with none). A path the writer
    /// cannot place is another matter: it is not shifted, so the save that cannot shift it says so each time.
    fn route(&mut self) -> Result<(), WriteError> {
        // A line that this save made a connector of has no skew, and in a part of ODF 1.0 or 1.1 its two ends say all of its path.
        let made = self.ed.is_made_connector(self.shape);
        if made && self.ed.legacy {
            return Ok(());
        }
        let mut said = false;
        // (A segment the file holds as a polyline has no route: it is not a connector, whatever cells the model holds.)
        let route = self.change.route.as_ref().filter(|_| !self.poly1d);
        let written = match route {
            Some(Route::Path(segs)) => match route::text(segs, self.diff.height) {
                Some((path, view_box)) => {
                    // An end glued anew has no name yet: the skew follows it (`write_glued_now`). No connector gets one, and none waits, where the caller told nothing of the ends.
                    let glue = &self.diff.glue;
                    let mut of_it =
                        glue.iter().skip(glue.partition_point(|edit| edit.ord < self.change.ord)).take_while(|edit| edit.ord == self.change.ord);
                    let waits = !made && !self.ed.work.route_ends.is_empty() && of_it.any(|edit| edit.to.is_some());
                    if waits {
                        self.ed.skew_waits.insert(self.change.ord);
                    }
                    self.ed.set_route(self.shape, (&path, &view_box), self.who, (!waits && !made).then_some((segs.as_slice(), self.diff.height)))?;
                    true
                }
                None => {
                    said = true;
                    self.note_unwritten_route()?;
                    false
                }
            },
            Some(Route::Unreadable) => {
                said = true;
                self.note_unwritten_route()?;
                false
            }
            None => false,
        };
        let grew = self.diff.grew_by();
        if self.change.connector
            && !self.poly1d
            && !written
            && grew != 0.0
            && !self.ed.shift_route(self.shape, grew * route::HUNDREDTHS_PER_INCH)?
            && !said
        {
            // The file's path cannot be placed: it stays as it is, and the save says the route was not written.
            self.ed.notes.push(SaveNote::RouteNotWritten { page: self.diff.page_at, shape: self.change.id });
        }
        Ok(())
    }

    /// The first text of an element that holds no paragraph goes after the title, the description and the glue points this save put in it.
    fn first_content(&mut self) -> Result<(), WriteError> {
        if let Some(text) = self.first_text.take() {
            let unplaced = self.ed.put_first_text(self.shape, self.rewritten.is_some(), text)?;
            self.opening.1.push_str(&unplaced);
        }
        Ok(())
    }

    /// Says that the connector's route is not written, and whether the file holds a path of its own for it.
    fn note_unwritten_route(&mut self) -> Result<(), WriteError> {
        let (page, shape) = (self.diff.page_at, self.change.id);
        let held = self.ed.path_held(self.shape)?.is_some();
        self.ed.notes.push(if held { SaveNote::RouteNotWritten { page, shape } } else { SaveNote::RouteNotWrittenNoPath { page, shape } });
        Ok(())
    }

    /// **Last**: nothing put at the element's end may come after its geometry. An element written empty is opened here, once, for everything the phases have for it: a rewritten one with its
    /// geometry, any other with its title, description, glue points and text.
    fn geometry(&mut self) -> Result<(), WriteError> {
        if let Some((rewritten, _)) = &self.rewritten {
            let wrote = self.ed.put_geometry(self.shape, self.change, rewritten, (&self.opening.0, &self.opening.1))?;
            if !wrote.is_empty() {
                self.ed.kid_edits.push((self.change.ord, wrote));
            }
        } else if flip::is_empty_element(self.shape) {
            self.ed.open_with(self.shape, &[self.opening.0.as_str(), &self.opening.1].concat());
        }
        Ok(())
    }
}

/// Whether `section` is one of the shape's outline.
fn is_outline(section: &Arc<Section>) -> bool {
    section.name.as_str() == "Geometry"
}

/// The tier-2 edit in force after the phases that carried one.
fn current<'x>(
    base: Option<&'x Tier2Edit>,
    segment: &'x Option<Tier2Edit>,
    flipped: &'x Option<Tier2Edit>,
    outlined: &'x Option<Tier2Edit>,
    stamped: &'x Option<Tier2Edit>,
    carried_onto: &'x Option<Tier2Edit>,
) -> Option<&'x Tier2Edit> {
    carried_onto.as_ref().or(stamped.as_ref()).or(outlined.as_ref()).or(flipped.as_ref()).or(segment.as_ref()).or(base)
}

/// Applies one shape's changes, phase by phase.
pub(super) fn apply(ed: &mut Editor<'_, '_>, scan: &ScanPage, diff: &PageDiff, change: &ShapeDiff, shape: &ScanShape) -> Result<(), WriteError> {
    let poly1d = segment(change, shape)?;
    let form = flips(ed, shape, change)?;
    let mut edit = ShapeEdit {
        ed,
        scan,
        diff,
        change,
        shape,
        poly1d,
        who: (diff.page_at, change.id),
        form,
        rewritten: None,
        made: *shape,
        grow: false,
        written_outline: None,
        path_written: None,
        whole_written: None,
        path_subpaths: None,
        extruded: None,
        mirror: None,
        base: None,
        segment: None,
        flipped: None,
        outlined: None,
        stamped: None,
        carried_onto: None,
        first_text: None,
        opening: (String::new(), String::new()),
    };
    edit.place()?;
    edit.layer()?;
    edit.name()?;
    edit.outline()?;
    edit.auto_grow();
    edit.style_and_data()?;
    edit.segment_style()?;
    edit.stamps()?;
    edit.carried_ends();
    edit.style_extras()?;
    edit.text()?;
    edit.glue()?;
    edit.alt()?;
    edit.route()?;
    edit.first_content()?;
    edit.geometry()?;
    Ok(())
}

/// **A segment the file holds as a polyline or a path** (a one-dimensional shape of a geometry of its own is written as the outline it draws, and its frame rides in DiaCraft's
/// data over the box of the outline) is a segment of the model and a 2-D element of the file.
fn segment(change: &ShapeDiff, shape: &ScanShape) -> Result<bool, WriteError> {
    let poly1d = change.one_d && matches!(shape.kind, Kind::Polyline | Kind::Path);
    let kind_agrees = if poly1d {
        !change.group
    } else {
        shape.kind.one_d() == change.one_d && (shape.kind == Kind::Connector) == change.connector && (shape.kind == Kind::Group) == change.group
    };
    if !kind_agrees {
        return Err(WriteError::Mismatch("the part holds another kind of element than the model's shape"));
    }
    Ok(poly1d)
}

/// Whether the flips of a segment changed, which mirror its outline where its ends stay, as those of an arc that is flipped over the line between them do.
fn mirrored_in_place(change: &ShapeDiff) -> bool {
    let says = |data: &Tier2Delta, flip: &str| data.cells.contains_key(flip) || data.removed_cells.iter().any(|name| name == flip);
    change.tier2.as_ref().is_some_and(|edit| ["FlipX", "FlipY"].iter().any(|flip| says(&edit.delta, flip)))
}

/// Carries the places of a segment's pin and ends, its turn and its flips as the page has them, in a group too ([`segment_on_page`]): its element does not move when a group takes it or leaves it, and a read
/// measures it from the group's frame once it has held the outline against them. What a read gives is the model's cells, which the check of the file made compares.
fn on_page(data: &mut Tier2Delta, change: &ShapeDiff) {
    if change.outer == Affine::IDENTITY {
        return;
    }
    let of_the_pose = |name: &str| AXES.contains(&name) || ["Angle", "FlipX", "FlipY"].contains(&name);
    let model: Cells = data.cells.iter().filter(|(name, _)| of_the_pose(name.as_str())).map(|(name, cell)| (name.clone(), cell.clone())).collect();
    let mut shown = model.clone();
    segment_on_page(&mut shown, (&change.outer, change.outer_turn));
    for (name, cell) in shown {
        data.removed_cells.retain(|gone| gone != name.as_str());
        // (A turn that the groups alone give the line reads back as none of its own.)
        data.read_as.insert(name.clone(), model.get(&name).cloned().unwrap_or_else(|| crate::read::values::cells::plain(0.0)));
        data.cells.insert(name, cell);
    }
}

/// How the element says the shape's flips (the bullet on flips), and the element it is after this save.
fn flips(ed: &mut Editor<'_, '_>, shape: &ScanShape, change: &ShapeDiff) -> Result<Form, WriteError> {
    ed.flip_form(shape, change)
}
