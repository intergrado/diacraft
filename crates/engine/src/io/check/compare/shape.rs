//! The phases of a shape's comparison.

mod kept_markup;
mod layer_named;
pub(super) mod leads;
pub(super) mod members;
pub(super) mod numbers;
mod table_picture;
mod table_words;
mod text_marks;

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::{Held, HeldGroup, Owner, RawAttrs, RawNode, Shape, ShapeRef, Text, TextPart};
use diacraft_odg::write::{counts_in_the_frame, held_of_copy};

use super::super::class::Class;
use super::super::kept;
use super::super::meter::{Meter, Stop};
use super::glue::without_points_that_moved_up;
use super::{Compare, RESOLVE_STEPS};
use kept_markup::{kept_class, missing_kept, object_elements, without_object_elements};
use layer_named::{is_a_layer, is_on_a_layer, without_the_layer};

/// How far the legs of a connector's route stand from where another program puts them: a word of the route, which the reader leaves among the attributes of the element too.
const SKEW: &str = "draw:line-skew";

impl Compare<'_, '_> {
    /// Whether the cells of the frame and the outline, and those of the text block, came back: what the model writer's markup spells of them is then not asked for again.
    pub(super) fn shape_text_foreign(
        &mut self,
        before: &Shape,
        (after, at): (&Shape, &(ShapeRef, ShapeRef)),
        sheet_flags: u32,
        counted: (u64, u64),
    ) -> Result<(u32, bool, bool), Stop> {
        let came_back = |class: Class, was: u64| self.tally.count(class) == was && sheet_flags & class.bit() == 0;
        let outline_back = self.model_file && came_back(Class::Geometry, counted.0);
        let text_block_back = outline_back && came_back(Class::TextFormatting, counted.1);
        let mut flags = 0;
        self.links_of_a_text(before, after)?;
        if let Some(wanted) = before.text.as_ref() {
            // A text box the model writer wrote as a custom shape has what it held on the file's shape.
            let moved = self.model_file.then(|| kept::box_on_the_shape(before, after, &self.meter)).flatten();
            flags |= self.text(before, (after.text.as_deref(), &after.sheet), moved.as_ref())?;
            flags |= self.marks_of_no_row(before, after, &at.1)?;
            if after.text.is_none() && !shows_words(wanted) && self.has_words_of_its_master(&at.1)? {
                flags |= self.flag(Class::Text, || "the shape shows none of its master's words, and shows them in the file".to_owned());
            }
        }
        self.shown_by_shape(before, after)?;
        Ok((flags, outline_back, text_block_back))
    }

    /// Whether the shape of the file at `at`, which has no text of its own, shows the words of its master's shape.
    fn has_words_of_its_master(&mut self, at: &ShapeRef) -> Result<bool, Stop> {
        self.step(RESOLVE_STEPS)?;
        let res = self.resolver_after();
        let master = res.master_step(at).ok().flatten().and_then(|step| res.shape(&step.shape));
        Ok(master.and_then(|shape| shape.text.as_deref()).is_some_and(shows_words))
    }

    /// Whether the save wrote the extrusion or the look of the shape at `at` again: a theme that changed changes what a shape shows and none of its cells.
    pub(super) fn shown_anew(&self, at: (u32, u32)) -> bool {
        self.beside.0.of(at) != self.beside.1.of(at) || self.beside.3.contains_key(&at)
    }

    /// What the shape kept beside its cells: attributes, elements, and each format's data.
    pub(super) fn shape_kept_attrs(&mut self, before: &Shape, after: &Shape) {
        if !self.attrs_kept(&before.raw, &after.raw) || !self.nodes_kept(&before.passthrough, &after.passthrough) {
            self.count(Class::KeptData, 1, || "what the shape kept beside its cells (attributes and elements)".to_owned());
        }
    }

    /// Whether the writer of the model stated the look that the shape `id` takes from its theme again, and whether the theme rounds its corners: what the file before said of the look, and of the
    /// outline of such a shape, is of the theme it had then.
    fn look_anew(&self, owner: Owner, id: u32) -> (bool, bool) {
        match owner {
            Owner::Page(page) if self.odg_model => {
                let look = self.beside.3.get(&(page, id));
                (look.is_some(), look.is_some_and(|look| look.cells.iter().any(|name| name.as_str() == "Rounding")))
            }
            _ => (false, false),
        }
    }

    /// The values `held` of the markup of the shape `before` that the file is asked for. `anew` says whether its extrusion and its look are written again: an extrusion whose cells changed since the
    /// read is written from them, and what the reader recorded of the old one, or of the old look, is not asked for.
    fn asked_markup<'h>(
        &self,
        held: &'h [diacraft_doc::Held],
        (before, at): (&Shape, &ShapeRef),
        outline_back: bool,
        anew: (bool, bool),
    ) -> std::borrow::Cow<'h, [diacraft_doc::Held]> {
        let mut asked = self.asked_held(held);
        if outline_back && self.meter.charge(asked.len()) {
            let wanted = |h: &&diacraft_doc::Held| !kept::spells_the_cells(h) && !diacraft_odg::write::is_stale_path(h, &before.sheet);
            asked = std::borrow::Cow::Owned(asked.iter().filter(wanted).cloned().collect());
        }
        asked = kept::without_followed_shadow(kept::without_bare_paragraph(asked, before, &self.meter), before, &self.meter);
        let is_on_a_layer = is_on_a_layer(&before.sheet);
        let line_before = self.meter.charge(held.len()).then(|| diacraft_odg::write::LineBefore::of(held, self.resolver_before(), at));
        let old = |h: &diacraft_doc::Held| {
            diacraft_odg::write::is_stale_extrusion(h, &before.sheet)
                || anew.0 && diacraft_odg::write::is_extrusion_record(h)
                || anew.1 && kept::is_of_a_look(h)
                || diacraft_odg::write::is_width_of_another_size(h, self.resolver_before(), at)
                || line_before.is_some_and(|line| line.says(h))
                || is_on_a_layer && is_a_layer(h)
        };
        if self.meter.charge(asked.len()) && asked.iter().any(old) {
            asked = std::borrow::Cow::Owned(asked.iter().filter(|h| !old(h)).cloned().collect());
        }
        asked
    }

    /// The values `asked` of the shape `before`, those of a line end or a fill that `have` has not as they are in a copy of the shape: one with no style sheet above it says the whole itself
    /// ([`held_of_copy`]), and what it says beside the shape's own is no loss. Nor is a dashed stroke whose style names no dash, which a copy leaves
    /// to its cells.
    fn asked_of_a_copy<'h>(&self, mut asked: Cow<'h, [Held]>, have: &[Held], before: &Shape) -> Cow<'h, [Held]> {
        let is_in_part = |held: &Held| matches!(held.group, HeldGroup::LineEnds | HeldGroup::Fill);
        let have: Vec<&Held> = have.iter().filter(|held| is_in_part(held) || held.group == HeldGroup::Line).collect();
        // (Each value is compared with each, here and below: the steps are charged first.)
        let is_there = |value: &Held| {
            self.meter.charge(have.len()) && have.iter().any(|h| h.group == value.group && kept::same_attrs(&value.attrs, &h.attrs, &self.meter))
        };
        let is_named = asked.iter().any(|value| value.attrs.get("draw:stroke-dash").is_some());
        let is_left = |value: &Held| !is_named && value.attrs.get("draw:stroke").is_some() && !is_there(value);
        if asked.iter().any(is_left) {
            asked.to_mut().retain(|value| !is_left(value));
        }
        let in_part = |value: &Held| is_in_part(value) && !is_there(value);
        if !asked.iter().any(in_part) {
            return asked;
        }
        let mut steps = 0;
        let style_of = |id: u32| self.resolver_before().style(id).map(|style| &**style);
        let whole = held_of_copy(before, &before.sheet, style_of, &mut steps);
        let Some(whole) = whole.filter(|_| self.meter.charge(usize::try_from(steps).unwrap_or(usize::MAX))) else { return asked };
        let mut asked = asked.into_owned();
        for value in asked.iter_mut().filter(|value| in_part(value)) {
            if !self.meter.charge(whole.len()) {
                break;
            }
            let said = whole.iter().find(|held| held.group == value.group && kept::attrs_kept(&value.attrs, &held.attrs, &self.meter));
            if let Some(said) = said {
                value.clone_from(said);
            }
        }
        Cow::Owned(asked)
    }

    /// The element of an embedded object (`draw:object`, `draw:object-ole`) is the object's: a VSDX file holds it as an embedding, which the shape reads back as the object, and an object that is
    /// in neither form in the file is an object that did not come back (an `.odg`'s frame shows the replacement picture, and holds the object's element).
    fn object_kept(&mut self, after: &Shape, wanted: &diacraft_doc::Kept, kept: &diacraft_doc::Kept) {
        let object_in_file = after.foreign.as_ref().is_some_and(|f| f.attr("ForeignType") == Some("Object"));
        let held_objects = object_elements(wanted);
        if held_objects > 0 && !object_in_file && object_elements(kept) < held_objects {
            self.count(Class::Objects, 1, || "the element of the shape's object is not in the file".to_owned());
        }
    }

    /// A shape that shows a bevel or a turn it does not hold has its extrusion written from what it shows.
    pub(super) fn shape_held_markup(
        &mut self,
        before: &Shape,
        after: &Shape,
        at: &(ShapeRef, ShapeRef),
        outline_back: bool,
        text_block_back: bool,
    ) -> u32 {
        let mut flags = 0;
        let effects = |shown: &diacraft_odg::ShownEffects| match at.0.owner {
            Owner::Page(page) => shown.of((page, before.id)).0.map(Arc::clone),
            _ => None,
        };
        let (shown_now, shown_was) = (effects(&self.beside.0), effects(&self.beside.1));
        let shows_other = shown_now.is_some() || shown_was.is_some();
        let (look_anew, rounded_anew) = self.look_anew(at.0.owner, before.id);
        // An extrusion the writer of the model makes again though no cell changed (an inherited bevel the shape takes no more).
        let remade = self.model_file && diacraft_odg::write::remakes_extrusion(before, shown_now.as_deref(), shown_was.as_deref());
        if let Some(wanted) = before.ext.get() {
            let found = after.ext.get();
            let have: &[diacraft_doc::Held] = found.map_or(&[], |f| f.odf.held.as_slice());
            // A shape a save into the file rewrote holds the markup the file had before ([`Splice`]), and a table with changed words is written anew: it is not asked for.
            let rewritten = self.rewritten_here || self.table_written(&at.0, before.id);
            let lost = if rewritten {
                0
            } else {
                let asked = self.asked_markup(&wanted.odf.held, (before, &at.0), outline_back, (shows_other || remade, look_anew));
                let have = kept::without_bare_paragraph(std::borrow::Cow::Borrowed(have), before, &self.meter);
                let asked = self.asked_of_a_copy(asked, &have, before);
                kept::held_lost_with_outline(&asked, &have, &self.meter, || {
                    let Some(found) = found else { return false };
                    let children = &found.odf.kept.kept;
                    !self.meter.charge(children.len().saturating_add(before.sheet.sections.len()))
                        || diacraft_odg::write::matches_flipped_outline(&before.sheet, children)
                })
            };
            let empty = diacraft_doc::Kept::default();
            let kept = found.map_or(&empty, |f| &f.odf.kept);
            flags |= self.flags(lost, "a held value of the shape did not come back") | self.table_words(&at.0, before.id, kept);
            self.object_kept(after, &wanted.odf.kept, kept);
            let mut wanted_kept = kept::without_empty_paragraphs(without_object_elements(&wanted.odf.kept), before, &self.meter);
            let (mut found_kept, mut kept) = (None, kept);
            wanted_kept = self.without_what_is_written_again(wanted_kept, before, outline_back);
            // The outline that DiaCraft's data carried is drawn from the cells whatever changed, and so is one whose view box counts in the frame, and that of a shape whose master's shape changed. Its
            // path and its glue points may be other numbers, and the cells are compared: the rest of the element is asked for.
            if outline_back && (!wanted.odf.held.iter().any(diacraft_odg::write::is_outline_record) || is_framed(&wanted_kept, &self.meter))
                || self.master_changed(&at.0, before.id)
            {
                wanted_kept = kept::without_path_attributes(&wanted_kept, &self.meter);
                kept = found_kept.insert(kept::without_path_attributes(kept, &self.meter));
            }
            if text_block_back {
                wanted_kept = kept::without_flip_attributes(&wanted_kept, &self.meter);
                let found = kept::without_flip_attributes(kept, &self.meter);
                kept = found_kept.insert(found);
            }
            if shows_other || remade {
                wanted_kept = kept::without_extrusion_attributes(&wanted_kept, &self.meter);
                let found = kept::without_extrusion_attributes(kept, &self.meter);
                kept = found_kept.insert(found);
            }
            if rounded_anew && outline_back {
                wanted_kept = kept::without_geometry(&wanted_kept, &self.meter);
                let found = kept::without_geometry(kept, &self.meter);
                kept = found_kept.insert(found);
            }
            if let Some(stated) = kept::with_handles_stated(&wanted_kept, &self.meter) {
                wanted_kept = stated;
            }
            if let Some(stated) = kept::with_handles_stated(kept, &self.meter) {
                kept = found_kept.insert(stated);
            }
            if let Some((was, now)) = kept::without_mirrored_caption_point(&wanted_kept, kept, &wanted.odf.held, &before.sheet, &self.meter) {
                wanted_kept = was;
                kept = found_kept.insert(now);
            }
            // Words typed into an empty text box: the model writer puts what the box held on the box of the words.
            wanted_kept = if self.model_file { kept::without_filled_box(wanted_kept, before, after, &self.meter) } else { wanted_kept };
            if let Some(said) = table_picture::said_alike(&wanted_kept, kept, (self.before, self.after), &self.meter) {
                kept = found_kept.insert(said);
            }
            if !rewritten && !self.markup_kept((&wanted_kept, wanted.odf.in_styles), (kept, found.is_some_and(|f| f.odf.in_styles))) {
                let class = kept_class(&wanted_kept, kept);
                let trace = self.trace_on;
                flags |=
                    self.flag(class, || format!("the shape's kept markup: {}", if trace { missing_kept(&wanted_kept, kept) } else { String::new() }));
            }
            if !self.rest_kept(&wanted.vsdx, &found.map(|f| f.vsdx.clone()).unwrap_or_default()) {
                self.count(Class::KeptData, 1, || "the VSDX elements the shape had no place for".to_owned());
            }
        }
        flags
    }

    /// Whether the shape `id` at `at` stands for a shape of a master that the drawing holds otherwise than when the file was last read or saved, or did before an earlier save into it: the save writes
    /// the outline of such a shape again from the cells, which are compared, and the drawing holds the element from before (**only for a splice**).
    pub(super) fn master_changed(&mut self, at: &ShapeRef, id: u32) -> bool {
        let here = (at.owner, id);
        let Some(splice) = self.splice.as_ref() else { return false };
        if splice.now.outlines.contains(&here) {
            return true;
        }
        if !self.meter.charge(RESOLVE_STEPS) {
            return false;
        }
        let res = self.resolver_before();
        let Some(step) = res.master_step(at).ok().flatten() else { return false };
        let Some(of_the_master) = res.shape(&step.shape) else { return false };
        // (Past its steps the walk of the shapes held before gives none at all: a shape that it does not know is none that changed, as in [`Compare::rewritten`].)
        let changed = splice.known.contains_key(&(step.shape.owner, of_the_master.id))
            && splice.unedited.as_ref().is_some_and(|held| !held.contains(&Arc::as_ptr(of_the_master).addr()));
        if changed && let Some(splice) = self.splice.as_mut() {
            splice.now.outlines.insert(here);
        }
        changed
    }

    /// `kept`, what the shape `before` kept of its element, without what the writer writes again from the cells, which say it and were compared: **the glue points of a turned or flipped shape** and of a line, whose ends say its pose, by the
    /// model writer, those of **a shape new to the file** by a splice, **the geometry element of a custom shape whose outline the person changed**, or that has another shape's (Change Shape), and **the skew of a connector that was routed again**, where the outline came back (`outline_back`). The element that the drawing holds is an
    /// earlier file's, or that of the shape it was copied from.
    fn without_what_is_written_again(&self, kept: diacraft_doc::Kept, before: &Shape, outline_back: bool) -> diacraft_doc::Kept {
        let mut kept = kept;
        if self.new_here || self.model_file && (self.pose_here || before.sheet.cells.has_end("BeginX")) {
            kept = kept::without_row_glue_points(&kept, &before.sheet, &self.meter);
        } else if self.model_file {
            kept = without_points_that_moved_up(kept, &before.sheet, &self.meter);
        }
        if is_on_a_layer(&before.sheet) && self.meter.charge(kept.raw.len()) {
            kept = without_the_layer(kept);
        }
        let held = before.ext.get().map_or(&[][..], |data| data.odf.held.as_slice());
        // (A shape that a splice writes in a new element may have another outline than the element it holds: its sections were compared, whatever came of them. The writer writes that element again
        // only where the reader recorded that it is the outline, and draws one from the cells of a shape whose outline DiaCraft's data carried.)
        let drawn_anew = self.new_here && !held.iter().any(diacraft_odg::write::is_outline_record);
        if drawn_anew || (outline_back || self.new_here) && held.iter().any(|held| diacraft_odg::write::is_stale_outline(held, &before.sheet)) {
            kept = kept::without_geometry(&kept, &self.meter);
        }
        let rerouted = || held.iter().any(|held| diacraft_odg::write::is_stale_path(held, &before.sheet));
        if outline_back && kept.raw.get(SKEW).is_some() && self.meter.charge(kept.raw.len().saturating_add(held.len())) && rerouted() {
            kept.raw = RawAttrs::from_pairs(kept.raw.iter().filter(|(name, _)| *name != SKEW));
        }
        kept
    }
}

/// Whether a text shows anything: a character or a field.
pub(super) fn shows_words(text: &Text) -> bool {
    text.parts.iter().any(|part| match part {
        TextPart::Chars(chars) => !chars.is_empty(),
        TextPart::Fld { .. } => true,
        _ => false,
    })
}

/// Whether the kept markup of a shape holds a `draw:enhanced-geometry` element whose view box has no width or no height and counts in the frame.
fn is_framed(kept: &diacraft_doc::Kept, meter: &Meter) -> bool {
    let framed = |node: &RawNode| matches!(node, RawNode::Element(el) if el.name.as_ref() == "draw:enhanced-geometry" && counts_in_the_frame(el));
    meter.charge(kept.kept.len()) && kept.kept.iter().any(|placed| framed(&placed.node))
}
