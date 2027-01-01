//! What the styles of a new shape say of its words, and what a read of the file makes of them.

mod word_margins;

use diacraft_doc::{CellAddr, Shape, ShapeType, Sheet, SheetRef};

use super::{AsRead, Editor, NewShape, WriteError};
use crate::ext::native::Display;
use crate::read::styling::words::{Down, Fit, Height, Holder, WordBlock, WordsSaid, along_said, is_centred, is_vertical, keeps_on_one_line};
use crate::read::values::names::Ns;
use crate::write::elements::own;
use crate::write::markup::emit::Pfx;
use crate::write::styling::stylemap::{GRAPHIC, MARGINS, Op, Val};
use crate::write::styling::styles::KeptAttrs;

/// The `style:writing-mode` that turns the words: the one value that another program turns them for.
const DOWN_MODE: &str = "tb-rl";

/// The element a shape is written as, as far as its words go.
#[derive(Clone, Copy)]
pub(in crate::write) struct WordsIn<'a> {
    pub holder: Holder,
    /// What the shape was read as, for one whose own style is the file's.
    pub read: Option<&'a AsRead>,
    /// The markup holds characters.
    pub holds_text: bool,
    /// The element's mirrors, left to right and top to bottom.
    pub flips: (bool, bool),
    /// The outline says a text area.
    pub keeps_area: bool,
    /// The element's words have a place along its height: not those of a line or a connector.
    pub has_height: bool,
}

impl<'a> WordsIn<'a> {
    /// The words `plain` of a line or a connector, whose markup says no mirror.
    pub(super) fn line(holder: Holder, read: Option<&'a AsRead>, plain: &str) -> WordsIn<'a> {
        WordsIn { holder, read, holds_text: !plain.is_empty(), flips: (false, false), keeps_area: false, has_height: false }
    }
}

impl Editor<'_, '_> {
    /// Turns `ops`, made from the cells of `sheet`, where the words run down, in the automatic style `name` that the shape had in its file or in the style of
    /// a new element (`name` none), so that each attribute says the cell that a read makes of it, and adds to `cells` the direction that the style
    /// says. A line and a connector keep their attributes: only their direction turns.
    pub(in crate::write) fn turn_words(
        &mut self,
        name: Option<&str>,
        sheet: &Sheet,
        (ops, cells): (&mut Vec<Op>, &mut Vec<&'static str>),
    ) -> Result<(), WriteError> {
        let name = name.filter(|name| !name.is_empty());
        if name.is_none() {
            say_down(sheet, (&mut *ops, &mut *cells));
        }
        if sheet.cells.has_end("BeginX") || !self.runs_down(name, ops)? {
            return Ok(());
        }
        let style = sheet.links.line.unwrap_or(0);
        let kept = match name {
            Some(name) => self.remainder_of(name)?,
            None => {
                self.say_across(sheet, style, ops)?;
                None
            }
        };
        if name.is_some() && own::cell_number(sheet, "TextDirection") == Some(1.0) {
            cells.push("TextDirection");
        }
        ops.iter_mut().filter(|op| op.prop == GRAPHIC).for_each(turn);
        let above = self.words_above(style)?;
        let (doc, memo, mut steps) = (self.doc, &mut self.work.words_above.drawing, 0);
        let mut number_above = |name, root| {
            if root { memo.number(doc, (style, name, root), &mut steps) } else { memo.number_read(doc, (style, name), &mut steps) }
        };
        ops.retain(|op| op.prop != GRAPHIC || !adds_nothing((kept.as_deref(), above), op, &mut number_above));
        self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        Ok(())
    }

    /// Says where the columns of a new element stand where its attributes say none: where its `VerticalAlign`, or else the style sheets, put its level words,
    /// in the attribute that turns into the alignment across. Another program need not put such words where a read here puts them.
    fn say_across(&mut self, sheet: &Sheet, style: u32, ops: &mut Vec<Op>) -> Result<(), WriteError> {
        if ops.iter().any(|op| (op.ns, op.local) == (Ns::Draw, "textarea-vertical-align")) {
            return Ok(());
        }
        let shown = match sheet.cell("VerticalAlign") {
            Some(_) => own::cell_number(sheet, "VerticalAlign"),
            None => self.number_above(style, "VerticalAlign", true)?,
        };
        let word = match shown {
            Some(0.0) => "top",
            Some(2.0) => "bottom",
            _ => "middle",
        };
        ops.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: "textarea-vertical-align", val: Val::Text(word.to_owned()) });
        Ok(())
    }

    /// The automatic graphic style of a new element, as [`Editor::new_style`] makes it, with the mode beside it in its paragraph properties where its
    /// attributes `ops` turn the words: other programs look for the mode there, and the standard wants both places to say the same.
    pub(super) fn new_style_turned(
        &mut self,
        name: &str,
        parent: Option<&str>,
        ops: &[Op],
        dia: &[(String, String)],
        wrote: &mut Vec<(Ns, &'static str)>,
    ) -> Result<String, WriteError> {
        let beside = if says_down(ops) { self.mode_in_paragraphs()? } else { String::new() };
        self.new_style_with(name, parent, ops, (&[], None, beside.as_str()), dia, wrote)
    }

    fn mode_in_paragraphs(&mut self) -> Result<String, WriteError> {
        let scope = self
            .book
            .as_ref()
            .and_then(|book| book.auto.as_ref())
            .map(|auto| auto.scope)
            .ok_or(WriteError::Unsupported("a part with no office:automatic-styles to put a new style in"))?;
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        Ok(format!("<{}:paragraph-properties{}/>", pfx.style, pfx.attr(Ns::Style, "writing-mode", DOWN_MODE)))
    }

    /// Whether the words of a new element run down, as the style of the file that it takes over (`name`) says, or the new style's own attributes `ops`.
    pub(super) fn runs_down(&mut self, name: Option<&str>, ops: &[Op]) -> Result<bool, WriteError> {
        let said = match name {
            Some(name) => self.said_by_kept_style(name, true)?,
            None => WordsSaid::default(),
        };
        // A mode on the graphic properties is one of the new style's own attributes.
        Ok(said.paragraph_mode.or(said.graphic_mode).or(says_down(ops).then_some(true)) == Some(true))
    }

    /// The style that the file gave `shape`, where its words run down there and still do: a new element takes it over, so that the file written from it says the mode, the alignments and the
    /// paddings as the file read did.
    pub(in crate::write) fn down_style(&mut self, shape: &Shape) -> Result<Option<AsRead>, WriteError> {
        if shape.sheet.cells.has_end("BeginX") || own::cell_number(&shape.sheet, "TextDirection") != Some(1.0) {
            return Ok(None);
        }
        let Ok(Some(named)) = AsRead::of_group(shape) else { return Ok(None) };
        let Some(name) = named.style.as_deref() else { return Ok(None) };
        let said = self.said_by_kept_style(name, true)?;
        let held = shape.ext.get().is_some_and(|data| data.odf.held.iter().filter_map(|held| held.attrs.get("style:writing-mode")).any(is_vertical));
        Ok((said.paragraph_mode.or(said.graphic_mode).or(held.then_some(true)) == Some(true)).then_some(named))
    }

    /// Says on the style of a new custom shape whether its words break, where the styles above it say another (5), and notes in `display` the cells that a read of the file will give the shape's
    /// block of words, so that DiaCraft's data carries what the shape holds otherwise (6).
    pub(in crate::write) fn say_block(
        &mut self,
        n: &NewShape,
        words: WordsIn<'_>,
        ops: &mut Vec<Op>,
        display: &mut Display,
    ) -> Result<Option<Op>, WriteError> {
        let links = n.shape.sheet.links;
        let above = self.words_above(links.line.unwrap_or(0))?;
        let mut own = match words.read.and_then(|read| read.style.as_deref()).filter(|name| !name.is_empty()) {
            Some(name) => self.said_by_kept_style(name, is_centred(&n.shape.sheet).is_some())?,
            None => WordsSaid::default(),
        };
        let stated = own.height.is_some();
        for op in ops.iter().filter(|op| op.prop == GRAPHIC) {
            if let Val::Text(value) = &op.val {
                own.take_graphic(op.ns, op.local, value);
            }
        }
        let is_new = words.holder == Holder::Custom && words.read.is_none_or(|read| read.element != "custom-shape");
        if is_new && n.shape.kind != ShapeType::Guide {
            let breaks = !self.keeps_words_on_one_line(n);
            if own.over(above).breaks != Some(breaks) {
                ops.retain(|op| (op.ns, op.local) != (Ns::Fo, "wrap-option"));
                ops.push(own::wrap_option(breaks));
                own.breaks = Some(breaks);
            }
            // The frame of a new custom shape that holds words is held.
            own.grows_high = own.grows_high.or(words.holds_text.then_some(false));
        }
        if !words.holds_text {
            return Ok(None);
        }
        let mut held_top = None;
        if words.has_height && n.shape.foreign.is_none() {
            // A read of words that run down gives the shape a `VerticalAlign` of its own, which this one holds none of.
            if words.read.is_none() && own.paragraph_mode.or(own.graphic_mode) == Some(true) && n.shape.sheet.cell("VerticalAlign").is_none() {
                display.adds.push("VerticalAlign");
            }
            held_top = self.say_height(n, (&mut own, above, stated), (ops, display))?;
        }
        own.centred = self.centred_by_paragraph_style(n, words.read.is_some())?.or(own.centred);
        let block = block_of_new(n, words.holder, own, above);
        if block.is_plain() {
            return Ok(held_top);
        }
        // The formulas of a text area are not known here.
        if words.keeps_area {
            display.adds.extend(block.names());
            return Ok(held_top);
        }
        let formulas = block.names().into_iter().zip(block.formulas(words.flips));
        display.given = formulas.filter_map(|(name, text)| Some((name, text?))).collect();
        Ok(held_top)
    }

    /// Says where the level words of a new element stand along its height where no style of it would: a read of the file
    /// puts such words at the top. `stated` is whether the shape's own style of the file says it already. In a drawing read from an `.odg` the top that the
    /// read gave a shape is not written where a read of the element gives it again, since its file said nothing: it is given back, for a shape whose style then holds the data of a shape that
    /// DiaCraft drew. Under a style that places the words the top is written.
    fn say_height(
        &mut self,
        n: &NewShape,
        (own, above, stated): (&mut WordsSaid, WordsSaid, bool),
        (ops, display): (&mut Vec<Op>, &mut Display),
    ) -> Result<Option<Op>, WriteError> {
        let sheet = &n.shape.sheet;
        let style = sheet.links.line.unwrap_or(0);
        let runs_down = own.paragraph_mode.or(own.graphic_mode) == Some(true);
        let is_placed = stated || runs_down || above.height.is_some() || own.fit == Some(Fit::Stretch);
        if is_placed || self.number_above(style, "VerticalAlign", false)?.is_some() {
            return Ok(None);
        }
        if let Some(height) = own.height {
            let from_odg = self.doc.ext.get().is_some_and(|data| data.odf != diacraft_doc::OdfDoc::default());
            let at = ops.iter().position(|op| (op.ns, op.local) == (Ns::Draw, "textarea-vertical-align"));
            // The top goes only where a read of the element without it gives the shape the top: no style above places the words.
            let goes = from_odg && height == Height::Top && above.fit != Some(Fit::Stretch) && !self.holds_height(style)?;
            return Ok(at.filter(|_| goes).map(|at| ops.remove(at)));
        }
        // (`cell_number` counts a cell that is not there as 0, which is a place here.)
        let shown = match sheet.cell("VerticalAlign").and_then(|_| own::cell_number(sheet, "VerticalAlign")) {
            Some(number) => Some(number),
            None => self.number_above(style, "VerticalAlign", true)?,
        };
        let word = match shown {
            Some(0.0) => "top",
            Some(2.0) => "bottom",
            _ => "middle",
        };
        own.take_graphic(Ns::Draw, "textarea-vertical-align", word);
        ops.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: "textarea-vertical-align", val: Val::Text(word.to_owned()) });
        if sheet.cell("VerticalAlign").is_none() {
            display.adds.push("VerticalAlign");
        }
        Ok(None)
    }

    /// The number of a cell that the style sheet `sheet` and those above it give, the root style after them where `root`, the steps of the walk charged.
    fn number_above(&mut self, sheet: u32, name: &'static str, root: bool) -> Result<Option<f64>, WriteError> {
        let mut steps = 0;
        let number = self.work.words_above.drawing.number(self.doc, (sheet, name, root), &mut steps);
        self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        Ok(number)
    }

    /// [`WordsAbove::holds_height`](crate::read::styling::words::WordsAbove::holds_height) for the style sheet `sheet`, the steps of the walk charged.
    fn holds_height(&mut self, sheet: u32) -> Result<bool, WriteError> {
        let mut steps = 0;
        let holds = self.work.words_above.drawing.holds_height(self.doc, sheet, &mut steps);
        self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        Ok(holds)
    }

    /// What the styles above the own style of a shape on the style sheet `sheet` say of its words.
    fn words_above(&mut self, sheet: u32) -> Result<WordsSaid, WriteError> {
        let mut steps = 0;
        let said = self.work.words_above.drawing.of(self.doc, sheet, &mut steps);
        self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        Ok(said)
    }

    /// What the automatic style of a file says of the words, in what no cell reads of it, and in its paragraph properties: their mode, and, where the shape is `aligned` by a cell of
    /// its own, their alignment, which is written again for no other shape.
    fn said_by_kept_style(&mut self, name: &str, aligned: bool) -> Result<WordsSaid, WriteError> {
        let mut said = WordsSaid::default();
        if let Some(kept) = self.remainder_of(name)? {
            self.work.charge_steps(kept.attrs.len())?;
            kept.attrs.iter().for_each(|(ns, local, value)| said.take_graphic(*ns, local, value));
            let paragraph = kept.rest.properties.iter().filter(|kept| !kept.text).filter_map(|kept| kept.said.as_ref());
            let read = paragraph.flat_map(|element| &element.read).filter(|read| aligned || read.local == "writing-mode");
            read.for_each(|read| said.take_paragraph(read.ns, &read.local, &read.value));
        }
        Ok(said)
    }

    /// Whether the paragraph style that the element names for its text centres its words, `None` where it says nothing of it: the one that a shape of a file kept (`was_read`), which is written
    /// with what the first paragraph row of the shape says, or the one that a new shape is given; then the style sheet of the shape's text.
    fn centred_by_paragraph_style(&mut self, n: &NewShape, was_read: bool) -> Result<Option<bool>, WriteError> {
        let sheet = &n.shape.sheet;
        let mut centred = None;
        if was_read {
            let named = n.shape.ext.get().and_then(|data| data.odf.kept.raw.get("draw:text-style-name"));
            let Some(name) = named else { return Ok(None) };
            centred = is_centred(sheet).filter(|_| !self.commons.contains(name));
        }
        let text = sheet.links.text.filter(|text| Some(*text) != sheet.links.line && *text != 0);
        if let (None, Some(text)) = (centred, text) {
            let mut steps = 0;
            centred = self.work.words_above.drawing.centred(self.doc, text, &mut steps);
            self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        }
        Ok(centred)
    }

    /// Whether the width of the shape's text block, its own or its master's, keeps the words on one line.
    fn keeps_words_on_one_line(&self, n: &NewShape) -> bool {
        let found = self.resolver.resolve(&SheetRef::Shape(n.at.clone()), &CellAddr::direct("TxtWidth"));
        keeps_on_one_line(n.shape.sheet.cell("TxtWidth").or_else(|| found.and_then(|found| found.value.cell)))
    }

    /// Whether the words of a group's face break, for the style of that face: said where the styles above it say another.
    pub(in crate::write) fn wrap_of_face(&mut self, parent: Option<&str>) -> Result<Option<Op>, WriteError> {
        let sheet = parent.and_then(|parent| self.style_names.iter().find(|(_, name)| *name == parent)).map_or(0, |(id, _)| *id);
        Ok((self.words_above(sheet)?.breaks == Some(false)).then(|| own::wrap_option(true)))
    }
}

/// Says on the graphic style of a new element that its words run down, where its `sheet` says so, and adds the cell that the
/// style then says to `cells`.
pub(in crate::write) fn say_down(sheet: &Sheet, (ops, cells): (&mut Vec<Op>, &mut Vec<&'static str>)) {
    if own::cell_number(sheet, "TextDirection") == Some(1.0) {
        ops.push(Op { prop: GRAPHIC, ns: Ns::Style, local: "writing-mode", val: Val::Text(DOWN_MODE.to_owned()) });
        cells.push("TextDirection");
    }
}

/// Whether the attributes `ops` of a graphic style turn its words.
fn says_down(ops: &[Op]) -> bool {
    ops.iter().any(|op| op.prop == GRAPHIC && op.local == "writing-mode" && matches!(&op.val, Val::Text(mode) if is_vertical(mode)))
}

/// Puts in `ops`, the turned attributes of words that run down, where their block stands along its columns as the pins of `sheet` say it: no cell of an alignment says it.
/// `mirrored` says that the shape is flipped top to bottom.
pub(super) fn place_along(sheet: &Sheet, ops: &mut Vec<Op>, mirrored: bool) {
    let formula = |name| sheet.cell(name).and_then(|cell| cell.formula.text());
    let Some(word) = along_said(formula("TxtHeight"), formula("TxtLocPinY"), mirrored) else { return };
    ops.retain(|op| (op.prop, op.ns, op.local) != (GRAPHIC, Ns::Draw, "textarea-vertical-align"));
    ops.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: "textarea-vertical-align", val: Val::Text(word.to_owned()) });
}

/// The block that a read of the new element makes of its words, `own` being what its own style says and `above` what the styles above say. Words run
/// down where the shape's own style says so; a line and a connector keep the block of level words.
fn block_of_new(n: &NewShape, holder: Holder, own: WordsSaid, above: WordsSaid) -> WordBlock {
    let vertical = own.paragraph_mode.or(own.graphic_mode);
    let down = (vertical == Some(true) && !n.shape.sheet.cells.has_end("BeginX")).then(|| Down::of(own, above));
    WordBlock::of(holder, WordsSaid { vertical, ..own.over(above) }, None).turned(down)
}

/// Whether the turned `op` says no more than a read finds without it: the automatic style of the file, `kept`, states no such attribute, and the
/// value is the one that the styles above give the cell: what they say of the words, `above`, and the number `number_above` finds for a cell of the style
/// sheet, the root style after it where asked.
fn adds_nothing((kept, above): (Option<&KeptAttrs>, WordsSaid), op: &Op, mut number_above: impl FnMut(&'static str, bool) -> Option<f64>) -> bool {
    let stated = |local: &str| kept.is_some_and(|kept| kept.attrs.iter().any(|(ns, name, _)| *ns == op.ns && name == local));
    match (op.local, &op.val) {
        ("textarea-horizontal-align", Val::Text(across)) => {
            let columns = number_above("VerticalAlign", false);
            let columns = columns.unwrap_or_else(|| above.height.map_or(0.0, |height| f64::from(height.columns())));
            let word = match columns {
                1.0 => "center",
                2.0 => "left",
                _ => "right",
            };
            !stated(op.local) && across == word
        }
        (side, Val::Length(inches)) => {
            let Some((cell, _)) = MARGINS.iter().find(|(_, local)| *local == side) else { return false };
            let given = number_above(cell, true);
            !stated(side) && !stated("padding") && given.is_some_and(|given| (given - inches).abs() < 1e-9)
        }
        _ => false,
    }
}

/// The attribute that says the same cell once the words run down. An alignment of words that only the file says stays as it is.
fn turn(op: &mut Op) {
    match (op.ns, op.local) {
        (Ns::Draw, "textarea-vertical-align") => {
            let Val::Text(value) = &op.val else { return };
            let across = match value.as_str() {
                "top" => "right",
                "middle" => "center",
                "bottom" => "left",
                _ => return,
            };
            (op.local, op.val) = ("textarea-horizontal-align", Val::Text(across.to_owned()));
        }
        (Ns::Fo, "padding-top") => op.local = "padding-left",
        (Ns::Fo, "padding-bottom") => op.local = "padding-right",
        (Ns::Fo, "padding-left") => op.local = "padding-bottom",
        (Ns::Fo, "padding-right") => op.local = "padding-top",
        _ => {}
    }
}
