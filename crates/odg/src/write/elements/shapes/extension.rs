//! The tier 2 of a new shape, and the extension that carries it.

use crate::ext::fingerprint::{Fp, plain_format_fp};
use crate::ext::line_place::LinePlace;
use crate::ext::native::frame_of_master::FrameOfMaster;
use crate::ext::payload;
use crate::ext::units::written::NewWriting;
use crate::read::styling::words::is_given;
use crate::write::elements::own::{self, PageTurn};
use crate::write::elements::picture_words;
use crate::write::paragraphs::runs::shown_otherwise_in_lists;
use crate::write::splice::shapes::extrude;

use super::{NewShape, PageDiff, TierCtx, WORDS_PIN_DISAGREES, WriteError, native, refuse};

/// What the extension of a new shape carries from phase to phase.
struct Extension<'a, 'e, 'w, 'n, 't> {
    ed: &'a mut super::Editor<'e, 'w>,
    n: &'a NewShape,
    native: &'a native::Native<'n>,
    tc: &'a TierCtx<'t>,
    tier2: payload::Tier2,
    /// The cells of the frame that have their formulas from the master.
    frame: Option<FrameOfMaster>,
}

impl Extension<'_, '_, '_, '_, '_> {
    /// The markers of a shape written as one element, whose members are all markers:
    /// its style's shell holds them. The glue of an end the markup cannot say, glued to a connector: a `Connect` row the reader takes again while the markup
    /// still puts the end where the glue does.
    fn start<'a, 'e, 'w, 'n, 't>(
        ed: &'a mut super::Editor<'e, 'w>,
        n: &'a NewShape,
        native: &'a native::Native<'n>,
        tc: &'a TierCtx<'t>,
    ) -> Result<Extension<'a, 'e, 'w, 'n, 't>, WriteError> {
        ed.work.charge_compared(ed.limits)?;
        let markers = std::sync::Arc::clone(&ed.work.del_markers);
        let page_id = match n.at.owner {
            diacraft_doc::Owner::Page(id) => Some(id),
            _ => None,
        };
        let own = page_id.filter(|_| n.shape.children.is_empty()).map_or(&[][..], |page| markers.of(page, Some(n.shape.id)));
        let above = native::gradient::Above::of(&ed.resolver, &diacraft_doc::SheetRef::Shape(n.at.clone()), &n.shape.sheet);
        // The markup says each run's look, so a text too long for the data is left to it, and the save says what of it the file has not.
        let flags = (tc.referenced.contains(&n.shape.id), page_id.is_some() && !ed.kept.look_unsaid);
        let look = page_id.and_then(|page| ed.work.style_looks.get(&(page, n.shape.id)));
        // A flat drawing holds no masters for a shape to say its outline or its frame is of.
        let mut outlines = std::mem::take(&mut ed.work.master_outlines);
        let mut counterpart = page_id
            .filter(|_| !ed.flat)
            .and_then(|page| native::as_master::Counterpart::of(&ed.resolver, (&n.at, page), &ed.work.left_sections, &mut outlines));
        let frame = counterpart.as_mut().filter(|_| matches!(native.frame, native::Frame::TwoD { .. })).and_then(|master| master.frame(&n.shape));
        let judged = frame.as_ref().and_then(|frame| frame.judged(&n.shape));
        let (mut tier2, long) = native::tier2_with(judged.as_ref().unwrap_or(&n.shape), native, above, flags, (own, look), counterpart);
        let steps = std::mem::take(&mut outlines.steps);
        ed.work.master_outlines = outlines;
        ed.work.charge_steps(steps)?;
        // The shell says the type the shape has in the drawing.
        let of_drawing = page_id.and_then(|page| markers.type_of(page, n.shape.id));
        if let (Some(kind), Some(shell)) = (of_drawing, tier2.vsdx.as_mut()) {
            std::sync::Arc::make_mut(shell).kind = kind;
        }
        if long && let Some(page) = ed.doc.pages.iter().position(|page| Some(page.id) == page_id) {
            ed.work.charge_copy(n.shape.text.as_deref().map_or(0, payload::Tier2::text_bytes), ed.limits)?;
            ed.notes.push(crate::SaveNote::LongText { page, shape: n.shape.id });
        }
        // A line or a connector in a group: the reader measures its pin and its turn from its ends. (The outline of a line has its whole frame in the data.)
        let by_its_ends = own::is_segment(&n.shape) && native.frame != native::Frame::Segment;
        tier2.line_place = (by_its_ends && is_member(n)).then(|| LinePlace::of(&n.shape.sheet)).flatten();
        let given = native.display.map_or(&[][..], |display| &display.given);
        tier2.block_of_markup = given.iter().any(|(name, text)| is_given(n.shape.sheet.cells.get(*name), Some(text)));
        tier2.image_words = native.picture && picture_words::in_image(&n.shape);
        tier2.no_words = native.picture && picture_words::says_none(&n.shape);
        if (tier2.line_place.is_some() || tier2.image_words || tier2.no_words) && tier2.id.is_none() {
            tier2.id = Some(n.shape.id);
        }
        if let Some(glue) = tc.onto.get(&n.shape.id) {
            tier2.connects.clone_from(glue);
            if tier2.id.is_none() {
                tier2.id = Some(n.shape.id);
            }
        }
        Ok(Extension { ed, n, native, tc, tier2, frame })
    }

    /// The fingerprints of the cells an extrusion was written from, each for a cell the data carries.
    fn extrusion_fps(&mut self) {
        for (cell, fp) in std::mem::take(&mut self.ed.kept.extruded) {
            let key = crate::ext::fingerprint::Key::Cell(cell.to_owned()).attr();
            match fp.filter(|_| self.tier2.cells.contains_key(cell)) {
                Some(fp) => {
                    self.tier2.fps.insert(key, fp.text());
                }
                None => {
                    self.tier2.fps.remove(&key);
                }
            }
        }
    }

    /// The record of an extrusion made from values the shape takes from elsewhere, which a read needs to leave the shape taking them.
    fn extrusion_record(&mut self) {
        extrude::give_record(&mut self.tier2, self.ed.kept.record.take(), self.n.shape.id);
    }

    /// What the element written takes nowhere rides beside the rest (a stand-in custom shape alone has any).
    fn carried_markup(&mut self) {
        self.tier2.markup = Some(std::mem::take(&mut self.ed.kept.carried)).filter(|kept| *kept != diacraft_doc::Kept::default());
        // (The outline of a line has its places in the data alone, which no read of the markup measures.)
        let is_measured = is_member(self.n) && self.native.frame != native::Frame::Segment;
        if is_measured && crate::ext::member_positions::any_formula(&self.tier2.cells) {
            self.ed.work.member_positions = true;
        }
    }

    /// The style cells the engine's copy holds as inherited are none of the shape's own, or its cached values.
    fn inherited(&mut self) -> Result<(), WriteError> {
        if let diacraft_doc::Owner::Page(page) = self.n.at.owner
            && let Some(look) = self.ed.work.style_looks.get(&(page, self.n.shape.id))
        {
            let gradient = |display: &native::Display| display.native.iter().any(|(name, _)| *name == crate::write::styling::gradient::SWITCH);
            let markup = native::style_look::Markup {
                shadow: self.native.display.and_then(|display| display.shadow.as_deref()),
                gradient: self.native.display.is_some_and(gradient),
            };
            native::style_look::leave_cells(&mut self.tier2, look, &self.n.shape.sheet, markup, |name| self.native.style.contains(&name));
        }
        let steps = native::restore_inherited(&mut self.tier2, self.ed.doc, &self.n.at, &self.n.shape);
        self.ed.work.charge_steps(steps)?;
        Ok(())
    }

    /// The lengths to which the markup written gives another unit than the model's.
    fn units(&mut self) {
        let writing = NewWriting {
            shape: &self.n.shape,
            page: self.ed.unit,
            model_path: self.ed.work.model_path,
            one_d: matches!(self.native.frame, native::Frame::OneD),
        };
        self.tier2.units = writing.units(&self.tier2);
    }

    /// A text, or the rows of a text the file says in its characters, is stamped with the formatting its markup says: the save reads its first pass for it.
    fn carried(&mut self) {
        let rides = self.tier2.text.is_some() || self.tier2.carries_text_rows();
        self.ed.work.carried_texts = self.ed.work.carried_texts.saturating_add(u64::from(rides));
        let unstamped = rides && self.native.format.is_none();
        self.ed.work.words_unstamped |= unstamped && !self.ed.work.model_path;
        if let diacraft_doc::Owner::Page(page) = self.n.at.owner
            && unstamped
            && self.ed.work.model_path
            && !self.native.text_native
        {
            self.ed.work.texts_unstamped.insert((page, self.n.shape.id));
        }
        if let diacraft_doc::Owner::Page(page) = self.n.at.owner {
            let palette = |index: i64| self.ed.doc.color(index).map(|c| format!("#{}", c.hex().to_ascii_lowercase()));
            let mut steps = 0;
            // (No program shows words that are hidden.)
            let in_lists = self.ed.kept.beside.in_lists;
            let otherwise = !self.ed.hides_text(self.n) && shown_otherwise_in_lists(&self.n.shape, in_lists, &palette, &mut steps);
            self.ed.work.cells_compared = self.ed.work.cells_compared.saturating_add(steps);
            if otherwise {
                self.ed.work.said_once.plain_words.insert((page, self.n.shape.id));
            }
        }
        self.ed.work.carried_shapes = self
            .ed
            .work
            .carried_shapes
            .saturating_add(u64::from(self.tier2.vsdx.is_some() || self.tier2.foreign.is_some() || self.tier2.markup.is_some()));
    }

    /// A formula of a new shape that names a shape of the file which the save gives no `ID` is refused in words, and so is a pin that disagrees with its frame.
    fn validate(&mut self) -> Result<(), WriteError> {
        if native::carried_pin_the_reader_drops(self.native, &self.tier2) {
            return refuse(WORDS_PIN_DISAGREES);
        }
        // The formulas of the master name shapes of the master.
        if let Some(frame) = &self.frame {
            frame.inherit(&mut self.tier2);
        }
        let mut named: Vec<u32> = Vec::new();
        for cell in self.tier2.cells.values() {
            named.extend(native::formula_sheets(cell));
        }
        for section in &self.tier2.sections {
            for cell in section.cells.values().chain(section.rows.iter().flat_map(|r| r.cells.values())) {
                named.extend(native::formula_sheets(cell));
            }
        }
        if named.iter().any(|id| !self.tc.new_ids.contains(id) && self.tc.held.ordinal(*id).is_some() && !self.tc.stamped.contains(id)) {
            return refuse(
                "a formula of a new shape that names a shape of the file that the save is not to give an ID (a shape that is taken away in the same save has none the formula can rely on)",
            );
        }
        Ok(())
    }

    /// A carried turn or flip of a member of a turned or flipped group is written as the page shows it. **Its place is not**: the pin and the ends a member carries are in the group's
    /// frame, as the model holds them, for the reader takes the place from the markup and judges what is carried in the group's frame. **But that of a line written as the outline it draws is**: the
    /// reader holds the outline against what the data draws, and has the place from the data alone ([`native::segment_on_page`]).
    fn turn_on_page(&self, on_page: &mut Option<payload::Tier2>) {
        let turn = self.n.outer_turn;
        if matches!(self.native.frame, native::Frame::TwoD { .. }) && turn != PageTurn::NONE {
            native::turn_cells_on_page(&mut on_page.get_or_insert_with(|| self.tier2.clone()).cells, turn);
        } else if self.native.frame == native::Frame::Segment && is_member(self.n) {
            native::segment_on_page(&mut on_page.get_or_insert_with(|| self.tier2.clone()).cells, (&self.n.outer, turn));
        }
    }

    fn encode(&self, mut on_page: Option<payload::Tier2>) -> Result<Vec<(String, String)>, WriteError> {
        if let Some(frame) = &self.frame {
            frame.put(on_page.get_or_insert_with(|| self.tier2.clone()), &self.n.shape.sheet, self.n.outer_turn, None);
        }
        match payload::encode(on_page.as_ref().unwrap_or(&self.tier2)) {
            Ok(Some(attrs)) => Ok(crate::fault::without_lost(attrs)),
            Ok(None) => refuse(crate::write::splice::WORDS_XML_CHAR),
            Err(words) => refuse(words),
        }
    }
}

impl super::Editor<'_, '_> {
    /// The fingerprint of the formatting of the text written for the new shape `n` (`fingerprint::format_fp`), for the tier-2 item that carries the text: **a text written as plain characters
    /// has the plain text's**, and **one written with its look has what a read of the file a first pass made gives** (`WriteWork::formats`, by the page's place in the model and the shape's `ID`),
    /// which the first pass has not (`None`: the item is judged by its characters alone). A text the file says whole carries no item.
    pub(in crate::write) fn format_written(&self, diff: &PageDiff, n: &NewShape, plain: &str, text_native: bool) -> Option<Fp> {
        if text_native {
            return None;
        }
        self.look_written((diff.page_at, n.shape.id), plain, self.work.model_path || self.kept.look)
    }

    /// [`Self::format_written`] for the words of the group `at`, written in its face: in a save into a file, a look that has no fingerprint yet asks for the pass that gives it one.
    pub(in crate::write) fn face_format(&mut self, at: (usize, u32), plain: &str, look: bool) -> Option<Fp> {
        if self.work.model_path {
            return None;
        }
        let format = self.look_written(at, plain, look);
        self.work.words_unstamped |= format.is_none();
        format
    }

    /// The fingerprint of the formatting of the characters `plain` of the shape `at`, which are written plain, or with a look.
    fn look_written(&self, at: (usize, u32), plain: &str, look: bool) -> Option<Fp> {
        if look {
            return self.work.formats.get(&at).copied();
        }
        Some(plain_format_fp(u64::try_from(plain.chars().count()).unwrap_or(u64::MAX)))
    }
}

/// The tier 2 of a new shape, and the attributes of the extension that carry it.
pub(super) fn extension_of(
    ed: &mut super::Editor<'_, '_>,
    n: &NewShape,
    native: &native::Native<'_>,
    tc: &TierCtx<'_>,
) -> Result<(payload::Tier2, Vec<(String, String)>), WriteError> {
    let mut extension = Extension::start(ed, n, native, tc)?;
    extension.extrusion_fps();
    extension.extrusion_record();
    extension.carried_markup();
    extension.inherited()?;
    extension.units();
    extension.carried();
    extension.validate()?;
    let mut on_page = None;
    extension.turn_on_page(&mut on_page);
    let attrs = extension.encode(on_page)?;
    let mut tier2 = extension.tier2;
    if native.frame == native::Frame::Segment && is_member(n) {
        tier2.measured = crate::ext::member_positions::AXES.map(diacraft_doc::CellName::new).to_vec();
    }
    Ok((tier2, attrs))
}

/// Whether the new shape is in a group, of the save's or of the file.
fn is_member(n: &NewShape) -> bool {
    n.parent.is_some() || n.in_group.is_some()
}
