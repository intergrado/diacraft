//! Opening and closing the elements of a label (S-R25, S-R62).

use super::builder::{Builder, Frame, ListState};
use super::classify::heading_level;
use super::el::El;
use super::list_look::{ListLook, declarations, first_indent};
use super::room::Space;
use crate::error::DrawioError;
use crate::html::css::{self, BoxStyle, Ctx, Length, Unit};
use crate::html::lexer::Tag;
use crate::html::{Align, RunExtra, RunFmt};

/// The thickness of an `hr` with no `size` attribute, in px.
const RULE_PX: f64 = 2.0;

/// The width of a list's mark with its space as a share of the item's size, by Helvetica's widths: of the bullet, and of each character of a number.
const BULLET_SHARE: f64 = 0.63;
const DIGIT_SHARE: f64 = 0.556;

impl Builder<'_, '_, '_> {
    /// Whether opening `el` ends the element at the top of the stack, which HTML lets a page leave open: a `p` is ended by a block, a `li` by another `li`, a cell by another
    /// cell, a cell and a row by a row, and a `dt` or a `dd` by another. Only the top of the stack is looked at, so that this costs nothing and a nested list or table is not
    /// touched.
    fn implied_end(&self, el: El) -> bool {
        match (el, self.stack.last().map(|f| f.el)) {
            (El::Li, Some(El::Li)) | (El::Cell, Some(El::Cell)) | (El::Tr, Some(El::Cell | El::Tr)) | (El::Dt | El::Dd, Some(El::Dt | El::Dd)) => {
                true
            }
            (el, Some(El::P)) => el.is_block(),
            _ => false,
        }
    }

    /// Opens an element: the frame it is, the break a block makes, and what its kind does at its start. `false` when it was not opened, as past the depth cap.
    pub(super) fn push_frame(&mut self, el: El, tag: &Tag<'_>) -> Result<bool, DrawioError> {
        while self.implied_end(el) {
            self.pop_frame();
        }
        if self.stack.len() >= self.depth_cap {
            return Ok(false);
        }
        // The first block inside a list item of a paste goes on in the line of the item's sign; a list or another item does not.
        let goes_on = !matches!(el, El::Ul | El::Ol | El::Li) && self.pasting.as_ref().is_some_and(|pasting| pasting.sign_only);
        if el.is_block() && !goes_on {
            self.finish_paragraph();
        }
        let frame = self.make_frame(el, tag)?;
        self.gap.margin(frame.space.margin.0);
        self.gap.padding(frame.space.padding.0);
        if goes_on {
            self.cur.align = frame.align;
            self.measure.room = frame.room;
            self.measure.factor = 0.0;
            self.measure.tallest = 0.0;
            if let Some(pasting) = self.pasting.as_mut() {
                pasting.para.rtl = frame.rtl;
            }
        }
        if let Some(n) = self.open.get_mut(el as usize) {
            *n = n.saturating_add(1);
        }
        self.stack.push(frame);
        self.run_ready = false;
        self.note_list(el, tag)?;
        Ok(true)
    }

    /// Opens what the element does of its kind, with the list a paste reads of a `ul`, an `ol` or an `li`.
    fn note_list(&mut self, el: El, tag: &Tag<'_>) -> Result<(), DrawioError> {
        let pasting = self.pasting.is_some();
        let style = if pasting && matches!(el, El::Ul | El::Ol | El::Li) { self.attribute(tag, "style")? } else { None };
        let mut item = None;
        if el == El::Li && pasting {
            let first = first_indent(tag);
            if let Some(list) = self.lists.last() {
                let mut look = list.look.clone();
                look.take_style(style.as_deref());
                let own = look.own.clone();
                if let Some(pasting) = self.pasting.as_mut() {
                    pasting.item(own, first);
                }
                item = Some(look);
            }
        }
        self.on_open(el, item);
        if pasting
            && matches!(el, El::Ul | El::Ol)
            && let Some(list) = self.lists.last_mut()
        {
            list.look = ListLook::of(tag, style.as_deref());
        }
        Ok(())
    }

    /// The format, alignment and room the element gives: what is outside it, then what its kind gives, then its own attributes.
    fn make_frame(&mut self, el: El, tag: &Tag<'_>) -> Result<Frame, DrawioError> {
        let (mut fmt, mut align, pre, ground) = match self.stack.last() {
            Some(top) => (top.fmt.clone(), top.align, top.pre, top.ground),
            None => (RunFmt::default(), None, false, None),
        };
        let (mut extra, mut rtl) = self.stack.last().map_or_else(|| (RunExtra::default(), false), |top| (top.extra, top.rtl));
        let parent_px = fmt.size_px.unwrap_or(self.base_px);
        el.give(&mut fmt);
        let level = if el == El::Heading { heading_level(tag.name) } else { 0 };
        if let Some(share) = el.size_share(level) {
            fmt.size_px = Some((parent_px * share).min(self.max_px));
        }
        match el {
            El::Font => self.font_attributes(tag, &mut fmt)?,
            El::A => self.note_link(tag)?,
            _ => {}
        }
        let mut boxes = self.align_and_style(el, tag, parent_px, &mut fmt, &mut align)?;
        let mut keeps_space = false;
        if self.pasting.is_some() {
            keeps_space = self.paste_attributes(el, tag, parent_px, &mut extra, &mut fmt, &mut rtl)?;
            // Only the room a document says is kept: no default of a browser.
            for side in boxes.margin.iter_mut().chain(boxes.padding.iter_mut()) {
                side.get_or_insert(Length { value: 0.0, unit: Unit::Px });
            }
        }
        let own = fmt.size_px.unwrap_or(self.base_px);
        let (room, space) = if el.is_block() {
            self.room().block(el, &boxes, own, (level, self.is_nested(el)))
        } else {
            (self.room().inline(&boxes, own), Space::default())
        };
        Ok(Frame { el, fmt, align, pre: pre || el == El::Pre || keeps_space, room, space, ground: boxes.ground.or(ground), extra, rtl })
    }

    /// The reading direction a `dir` gives, and what the `style` says that a label does not read; gives whether an item of DiaCraft's own list keeps its white space.
    fn paste_attributes(
        &mut self,
        el: El,
        tag: &Tag<'_>,
        parent_px: f64,
        extra: &mut RunExtra,
        fmt: &mut RunFmt,
        rtl: &mut bool,
    ) -> Result<bool, DrawioError> {
        if el.is_block()
            && let Some(dir) = self.attribute(tag, "dir")?
        {
            *rtl = dir.trim().eq_ignore_ascii_case("rtl");
        }
        let mut keeps_space = false;
        if let Some(style) = self.attribute(tag, "style")? {
            if el == El::Li
                && self.lists.last().is_some_and(|list| list.look.own.is_some())
                && declarations(&style).any(|(name, value)| name == "white-space" && value.eq_ignore_ascii_case("pre-wrap"))
            {
                keeps_space = true;
            }
            if let Some(pasting) = self.pasting.as_mut() {
                let ctx = Ctx { parent_px, max_px: self.max_px, block: el.is_block() };
                pasting.style(&style, &ctx, extra, fmt);
            }
        }
        Ok(keeps_space)
    }

    /// The paragraph's alignment the element gives, by its `align` and then its `style`, which also gives its format and what its box says.
    fn align_and_style(
        &mut self,
        el: El,
        tag: &Tag<'_>,
        parent_px: f64,
        fmt: &mut RunFmt,
        align: &mut Option<Align>,
    ) -> Result<BoxStyle, DrawioError> {
        let aligns = el.is_block() || el == El::Cell;
        if el == El::Center {
            *align = Some(Align::Center);
        }
        if aligns
            && let Some(value) = self.attribute(tag, "align")?
            && let Some(said) = css::align_attribute(&value)
        {
            *align = Some(said);
        }
        let mut boxes = BoxStyle::default();
        if let Some(style) = self.attribute(tag, "style")? {
            self.charge(style.len())?;
            let ctx = Ctx { parent_px, max_px: self.max_px, block: aligns };
            css::apply(&style, &ctx, fmt, align, &mut boxes);
        }
        Ok(boxes)
    }

    /// Whether a list is inside a list, or a `dl` inside a `dl`, which takes no space of its own.
    fn is_nested(&self, el: El) -> bool {
        match el {
            El::Ul | El::Ol => !self.lists.is_empty(),
            El::Dl => self.open.get(El::Dl as usize).is_some_and(|n| *n > 0),
            _ => false,
        }
    }

    /// `face`, `size` and `color` of a `font`.
    fn font_attributes(&mut self, tag: &Tag<'_>, fmt: &mut RunFmt) -> Result<(), DrawioError> {
        if let Some(face) = self.attribute(tag, "face")?
            && let Some(family) = css::label_family(&face)
        {
            fmt.family = Some(family);
        }
        if let Some(size) = self.attribute(tag, "size")?
            && let Some(n) = css::legacy_font_size(&size)
        {
            fmt.size_px = Some(css::html_font_px(n));
        }
        if let Some(color) = self.attribute(tag, "color")?
            && let Some(rgb) = css::colour(&color)
        {
            fmt.color = Some(rgb);
        }
        Ok(())
    }

    /// The first `a` with an `href` is the label's link, when its address is one that is kept.
    fn note_link(&mut self, tag: &Tag<'_>) -> Result<(), DrawioError> {
        if self.link_seen {
            return Ok(());
        }
        if let Some(href) = self.attribute(tag, "href")? {
            self.link_seen = true;
            self.charge(href.len())?;
            self.link = css::link_of(&href);
        }
        Ok(())
    }

    /// What an element does when it opens, once its frame is on the stack.
    fn on_open(&mut self, el: El, item: Option<ListLook>) {
        match el {
            El::Ul | El::Ol => self.lists.push(ListState { ordered: el == El::Ol, next: 1, look: ListLook::default() }),
            El::Li => self.list_item(item),
            El::Table | El::Tr => self.cells_in_row = false,
            El::Cell => self.cell_start(),
            El::Pre => {
                self.skip_lf = true;
                self.last_cr = false;
            }
            _ => {}
        }
    }

    /// The sign a list item of a paste starts with, a tab after it, none for DiaCraft's own list, whose mark is the paragraph's bullet.
    fn paste_list_item(&mut self, item: Option<&ListLook>) {
        let Some(list) = self.lists.last_mut() else { return };
        let look = match item {
            Some(look) => look.clone(),
            None => list.look.clone(),
        };
        if look.own.is_some() {
            return;
        }
        if list.ordered {
            let n = list.next;
            list.next = n.saturating_add(1);
            self.emit_number(n);
            self.emit('.');
        } else {
            if look.sign.is_empty() {
                return;
            }
            for c in look.sign.chars() {
                self.emit(c);
            }
        }
        self.emit('\t');
        self.at_start = true;
        self.trailing_space = false;
        if let Some(pasting) = self.pasting.as_mut() {
            pasting.sign_only = true;
        }
    }

    /// The bullet or the number a list item starts with, which hangs left of the words.
    fn list_item(&mut self, item: Option<ListLook>) {
        if self.pasting.is_some() {
            self.paste_list_item(item.as_ref());
            return;
        }
        let size = self.stack.last().and_then(|f| f.fmt.size_px).unwrap_or(self.base_px);
        let hang = match self.lists.last_mut() {
            Some(list) if list.ordered => {
                let n = list.next;
                list.next = n.saturating_add(1);
                let digits = self.emit_number(n);
                self.emit('.');
                DIGIT_SHARE * f64::from(digits.saturating_add(1)) * size
            }
            _ => {
                self.emit('\u{2022}');
                BULLET_SHARE * size
            }
        };
        self.measure.mark = Some(hang);
        self.emit(' ');
        self.at_start = true;
        self.trailing_space = false;
    }

    /// The decimal digits of `n`, written into the paragraph with no string made for them: → how many there are.
    fn emit_number(&mut self, mut n: u32) -> u32 {
        let mut digits = [b'0'; 10];
        let mut at = digits.len();
        while at > 0 {
            at -= 1;
            if let Some(slot) = digits.get_mut(at) {
                *slot = b'0'.saturating_add(u8::try_from(n % 10).unwrap_or(0));
            }
            n /= 10;
            if n == 0 {
                break;
            }
        }
        let written = digits.get(at..).unwrap_or(&[]);
        for digit in written {
            self.emit(char::from(*digit));
        }
        u32::try_from(written.len()).unwrap_or(1)
    }

    /// A cell after another in its row is set off by a tab. The side of a cell ends the spaces that go through one another.
    fn cell_start(&mut self) {
        self.gap.wall(0.0);
        if self.cells_in_row {
            self.trim_trailing_space();
            self.emit('\t');
        }
        self.cells_in_row = true;
        self.at_start = true;
        self.trailing_space = false;
    }

    /// Closes the element of kind `el` nearest the top of the stack, and the ones above it. Each frame is popped once, which a push paid for.
    pub(super) fn close(&mut self, el: El) {
        if self.open.get(el as usize).is_none_or(|n| *n == 0) {
            return;
        }
        while let Some(top) = self.stack.last() {
            let found = top.el == el;
            self.pop_frame();
            if found {
                break;
            }
        }
    }

    pub(super) fn pop_frame(&mut self) {
        let Some(frame) = self.stack.pop() else { return };
        if let Some(n) = self.open.get_mut(frame.el as usize) {
            *n = n.saturating_sub(1);
        }
        match frame.el {
            El::Ul | El::Ol => {
                self.lists.pop();
            }
            El::Cell => {
                self.trim_trailing_space();
                self.gap.wall(0.0);
            }
            _ => {}
        }
        if frame.el.is_block() {
            self.finish_paragraph();
        }
        self.gap.padding(frame.space.padding.1);
        self.gap.margin(frame.space.margin.1);
        self.run_ready = false;
    }

    /// An `hr`: a paragraph break with half a size above and below, and its thickness between them. The line is not drawn.
    pub(super) fn rule(&mut self, tag: &Tag<'_>) -> Result<(), DrawioError> {
        self.finish_paragraph();
        let half = self.stack.last().and_then(|f| f.fmt.size_px).unwrap_or(self.base_px) / 2.0;
        let size = self.attribute(tag, "size")?;
        let thick = size.and_then(|size| size.trim().parse::<f64>().ok()).filter(|px| px.is_finite() && *px >= 0.0).unwrap_or(RULE_PX);
        self.gap.margin(half);
        self.gap.wall(thick);
        self.gap.margin(half);
        Ok(())
    }
}
