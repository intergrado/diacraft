//! What stands beside the paragraphs of a shape's text in the element that holds it, as the model path writes it back: the attributes of a frame's `draw:text-box`, and the children among the
//! paragraphs (`docs/diacraft-format.md` 3.15).

use std::collections::VecDeque;
use std::sync::Arc;

use diacraft_doc::{EMPTY_TEXT_SECTIONS, Kept, Passthrough, Placed, RawElement, RawNode, Shape, SheetRef, TextPart, empty_text_as_read, read_here};

use crate::read::values::cells::long_text_bytes;
use crate::write::elements::picture_words;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::{DRAW_URI, ScanPage, TEXT_URI};
use crate::write::model;
use crate::write::paragraphs::runs::says_none_over_another;

use super::{Editor, KeptMarkup, Kind, MOST_KEPT_PER_SHAPE, NewShape, WORDS_KEPT_BIG, WriteError, local_of, refuse};

/// The name the attributes of a text box are written under to be made: the prefix `xml` needs no declaration, so what the markup made declares is what the attributes need.
const BOX_NAME: &str = "xml:text-box";

/// The bytes of a long text that a stamp reads in one step.
const BYTES_A_STEP: usize = 64;

/// What a new shape writes beside the paragraphs of its text, made with its kept markup ([`Editor::kept_markup`]).
#[derive(Debug, Default)]
pub(in crate::write) struct BesideText {
    /// The attributes of the `draw:text-box` of a frame, as text, after the declarations they need.
    attrs: String,
    /// The children that stood among the paragraphs, as text, each with the number of paragraphs of the file's text that stood before it.
    among: VecDeque<(u32, String)>,
    /// The `draw:text-box` of a frame whose text has no characters, kept whole: it is written in place of one with an empty paragraph.
    whole: Option<String>,
    /// The empty paragraph the shape kept is written, and the rows of the shape, which has no text, are what it says: DiaCraft's data has none of them to carry, and the styles that the shape
    /// names are written as the file had them.
    pub(in crate::write) says_the_rows: bool,
    /// Whether that was asked: of the first empty paragraph met, and of no other.
    asked: bool,
    /// The shape has no words, so it places no line at a side by the style that it names for its text.
    pub(in crate::write) no_words: bool,
    /// A save into a file writes the shape from the model, and it keeps the name of the paragraph style that its file names for its text in place of one that the writer makes.
    pub(in crate::write) keeps_named: bool,
    /// Each line of the text with a bullet stands in a list of the file, whose style is written as the file said it.
    pub(in crate::write) in_lists: bool,
}

impl BesideText {
    /// Takes the next child that stood before the paragraph `at` of the file's text, `None` when the one next in order stood after it. With no paragraph (after the last), any that is left.
    pub(in crate::write) fn next_before(&mut self, at: Option<usize>) -> Option<String> {
        let (after, _) = self.among.front()?;
        if at.is_some_and(|at| *after as usize > at) {
            return None;
        }
        self.among.pop_front().map(|(_, text)| text)
    }

    /// Whether no child is left to write.
    pub(super) fn is_written(&self) -> bool {
        self.among.is_empty()
    }

    /// The paragraphs `xml`, each a `text:p` written as plain characters (so a tag in it is a paragraph's own), with the children that are left at their places among them.
    pub(super) fn put_among(&mut self, xml: &str, text: &str) -> String {
        let (empty, close) = (format!("<{text}:p/>"), format!("</{text}:p>"));
        let mut out = String::with_capacity(xml.len());
        let (mut rest, mut at) = (xml, 0usize);
        while !rest.is_empty() {
            while let Some(child) = self.next_before(Some(at)) {
                out.push_str(&child);
            }
            let end = if rest.starts_with(&empty) { empty.len() } else { rest.find(&close).map_or(rest.len(), |from| from + close.len()) };
            let (paragraph, after) = rest.split_at_checked(end).unwrap_or((rest, ""));
            out.push_str(paragraph);
            (rest, at) = (after, at.saturating_add(1));
        }
        while let Some(child) = self.next_before(None) {
            out.push_str(&child);
        }
        out
    }

    /// The `draw:text-box` of a frame round `paragraphs`, and whether they are the ones written: a box kept whole holds its own.
    pub(in crate::write) fn text_box(&mut self, draw: &str, paragraphs: &str) -> (String, bool) {
        match self.whole.take() {
            Some(whole) => (whole, false),
            None => (format!("<{draw}:text-box{}>{paragraphs}</{draw}:text-box>", self.attrs), true),
        }
    }
}

impl Editor<'_, '_> {
    /// The text of a new shape from the model, for a shape that has text in its element: a 2-D shape, a line, a connector or a picture. In a save into a file, `None` for a text of characters
    /// alone, which [`Self::paragraphs_text`] writes. (Its size is said round its words there, also in a block that is `fitted`: [`Self::paragraphs_sized`].)
    pub(super) fn rich_text_of(
        &mut self,
        n: &NewShape,
        kind: Kind,
        page: &ScanPage,
        pfx: &Pfx,
        page_at: usize,
        fitted: bool,
    ) -> Result<Option<model::text_model::Rich>, WriteError> {
        let written = matches!(kind, Kind::Custom | Kind::Line | Kind::Connector | Kind::Plain | Kind::Poly) || in_a_picture(n, kind);
        if !written {
            return Ok(None);
        }
        // (A hidden text is written as none, with what stands beside it: `Self::paragraphs_text`.)
        if !self.work.model_path {
            let looks = !self.hides_text(n) && self.text_has_a_look(&n.shape)?;
            let rich = if looks { self.rich_text(&n.shape, page, pfx, page_at, None)? } else { None };
            self.kept.look = rich.as_ref().is_some_and(|rich| rich.look);
            self.kept.look_unsaid = looks && rich.is_none();
            return Ok(rich);
        }
        let hidden = self.hides_text(n);
        let beside = hidden.then(|| std::mem::take(&mut self.kept.beside));
        let counted = self.markup_count();
        let rich = self.rich_text(&n.shape, page, pfx, page_at, fitted.then_some(&n.at));
        self.kept.beside = beside.unwrap_or_else(|| std::mem::take(&mut self.kept.beside));
        if hidden {
            // (The markup of a hidden text is not kept, so what was counted of it is not.)
            self.take_back_markup(counted);
        }
        let Some(mut rich) = rich? else { return Ok(None) };
        // What no attribute says is not said by the file, whatever its paragraphs confirm.
        rich.native = rich.native && !self.is_unsaid(n)?;
        Ok(Some(rich))
    }

    /// Whether a row of the text of the new shape `n` says that it has no face of its own, or no bullet, where its master, its style sheet or the root gives one ([`says_none_over_another`]), or
    /// says a value that a reader leaves out ([`LeftOut`](crate::write::styling::left_out::LeftOut)).
    fn is_unsaid(&mut self, n: &NewShape) -> Result<bool, WriteError> {
        let mut steps = 0u64;
        let place = (&self.resolver, &SheetRef::Shape(n.at.clone()));
        let over = says_none_over_another(place, &n.shape.sheet, None, &mut steps)
            || self.work.left_out.of_the_text(place, (&n.shape.sheet, self.markup_alone(n)), &mut steps);
        self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        Ok(over)
    }
}

/// Whether the new shape `n` is a picture whose `draw:image` takes its text.
fn in_a_picture(n: &NewShape, kind: Kind) -> bool {
    kind == Kind::Picture && picture_words::in_image(&n.shape)
}

/// What the text of `shape` keeps of the element that held it.
pub(super) fn kept_of(shape: &Shape) -> Option<&Kept> {
    Some(&shape.text.as_deref()?.ext.get()?.odf.kept)
}

/// Whether the text of `shape` holds anything the writer writes in a paragraph: characters, a field or a mark. The shape's element then holds that text, and not the empty one it was read with.
pub(super) fn holds_words(shape: &Shape) -> bool {
    shape.text.as_deref().is_some_and(|text| {
        text.parts.iter().any(|part| match part {
            TextPart::Chars(chars) | TextPart::Hidden(chars) => !chars.is_empty(),
            TextPart::Fld { .. } | TextPart::OdfRaw(_) => true,
            _ => false,
        })
    })
}

/// What the text of the new shape `n` keeps beside its paragraphs, put in `out`: **the attributes of its text box** on the box of a frame, and **the children among its paragraphs** as text, for the
/// writer of the paragraphs to put at their places. A shape written as a custom shape has no text box, and takes no child the standard gives it none of: both are carried in DiaCraft's data
/// (`super::place_in_custom`), **in one box that says their places** ([`in_one_box`]), but for the text of a frame, whose shape keeps each apart. What a shape of another kind keeps, and markup of a
/// namespace that is not known, is counted for the note.
pub(super) fn put(
    ed: &mut Editor<'_, '_>,
    n: &NewShape,
    (kind, frame): (Kind, bool),
    (page, pfx): (&ScanPage, &Pfx),
    out: &mut KeptMarkup,
) -> Result<(), WriteError> {
    let Some(kept) = kept_of(&n.shape).filter(|kept| !kept.raw.is_empty() || !kept.kept.is_empty()) else { return Ok(()) };
    ed.work.charge_steps(kept.raw.len().saturating_add(kept.kept.len()).saturating_add(1))?;
    if matches!(kind, Kind::Group | Kind::Picture | Kind::Object) && !in_a_picture(n, kind) {
        out.left_attrs = out.left_attrs.saturating_add(kept.raw.len());
        out.left_elements = out.left_elements.saturating_add(kept.kept.len());
        return Ok(());
    }
    if model::head_total(BOX_NAME, kept.raw.iter(), MOST_KEPT_PER_SHAPE).is_none()
        || !model::bounded(kept.kept.iter().map(|placed| &placed.node), MOST_KEPT_PER_SHAPE)
    {
        return refuse(WORDS_KEPT_BIG);
    }
    if !kept.raw.is_empty() {
        let name = if kind == Kind::Custom { format!("{}:text-box", pfx.draw) } else { BOX_NAME.to_owned() };
        let text_box = RawElement { name: Arc::from(name), attrs: kept.raw.clone(), children: Vec::new() };
        put_box(ed, &text_box, (kind, frame), (page, pfx), out)?;
    }
    let text_box = (kind == Kind::Custom && !frame).then(|| std::mem::take(&mut out.carried.kept));
    for placed in kept.kept.iter() {
        put_child(ed, (&placed.node, placed.after), kind, (page, pfx), out)?;
    }
    if let Some(text_box) = text_box {
        let among = std::mem::take(&mut out.carried.kept);
        out.carried.kept = in_one_box(&text_box, among, &pfx.draw);
    }
    Ok(())
}

/// **What a custom shape's text keeps beside its paragraphs, as DiaCraft's data carries it**: one `draw:text-box` with the attributes of `text_box`, when there is one, and the children `among` in it. A
/// count of the paragraphs that stood before a run of children is ahead of the run ([`read_here`]). The box begins with one also where none did: that tells it from a box that a shape kept whole, and a
/// reader gives what it holds back to the text.
fn in_one_box(text_box: &Passthrough, mut among: Passthrough, draw: &str) -> Passthrough {
    if text_box.is_empty() && among.is_empty() {
        return Passthrough::new();
    }
    let attrs = text_box.iter().find_map(|placed| if let RawNode::Element(el) = &placed.node { Some(el.attrs.clone()) } else { None });
    let mut children = Vec::with_capacity(among.len().saturating_mul(2).saturating_add(1));
    let mut before = 0u32;
    for Placed { after, node } in std::mem::take(among.nodes_mut()) {
        let more = after.saturating_sub(before);
        if more > 0 || children.is_empty() {
            children.push(read_here(more as usize));
            before = before.saturating_add(more);
        }
        children.push(node);
    }
    if children.is_empty() {
        children.push(read_here(0));
    }
    let el = RawElement { name: Arc::from(format!("{draw}:text-box")), attrs: attrs.unwrap_or_default(), children };
    Passthrough::from_nodes(vec![Placed { after: 0, node: RawNode::Element(el) }])
}

/// The attributes of the text box `el`, which holds nothing else.
fn put_box(
    ed: &mut Editor<'_, '_>,
    el: &RawElement,
    (kind, frame): (Kind, bool),
    (page, pfx): (&ScanPage, &Pfx),
    out: &mut KeptMarkup,
) -> Result<(), WriteError> {
    match ed.kept_element_declaring(el, page, pfx)? {
        Some((text, uri, declared)) if kind == Kind::Custom => {
            super::place_in_custom(kind, out, (el, 0), (&text, uri.as_deref(), &declared));
        }
        Some((text, _, _)) if frame && kind != Kind::Picture => {
            let attrs = text.strip_prefix('<').and_then(|t| t.strip_prefix(BOX_NAME)).and_then(|t| t.strip_suffix("/>"));
            out.beside.attrs = attrs.ok_or(WriteError::Mismatch("the attributes of a text box that were not written as made"))?.to_owned();
        }
        _ => out.left_attrs = out.left_attrs.saturating_add(el.attrs.len()),
    }
    Ok(())
}

/// One child among the paragraphs, after as many as `after` says.
fn put_child(
    ed: &mut Editor<'_, '_>,
    (node, after): (&RawNode, u32),
    kind: Kind,
    (page, pfx): (&ScanPage, &Pfx),
    out: &mut KeptMarkup,
) -> Result<(), WriteError> {
    let el = match node {
        RawNode::Element(el) => el,
        RawNode::Text(text) if text.trim().is_empty() => return Ok(()),
        _ => {
            out.left_elements = out.left_elements.saturating_add(1);
            return Ok(());
        }
    };
    let Some((text, uri, declared)) = ed.kept_element_declaring(el, page, pfx)? else {
        out.left_elements = out.left_elements.saturating_add(1);
        return Ok(());
    };
    // (A word of the standard's a custom shape takes is one of its paragraphs' neighbours here, and not of its own words before them.)
    if super::custom_takes_words(uri.as_deref(), local_of(&el.name))
        || !super::place_in_custom(kind, out, (el, after), (&text, uri.as_deref(), &declared))
    {
        out.beside.among.push_back((after, text));
    }
    Ok(())
}

/// **What the shape kept of a text with no characters**, `el`, the namespace of its name `uri` and its markup `text`: gives whether it is taken care of here.
///
/// The `draw:text-box` of a frame is kept whole: it is the frame's box again while the text has no characters. **Once the shape holds words, they stand in place of the empty text**: the attributes
/// of the box and its children that are no paragraphs stay round and beside them, and an empty paragraph is written no more, which would be read as a paragraph more of the text. One that held an
/// element (a bookmark) is counted for the note.
pub(super) fn put_empty_text(
    ed: &mut Editor<'_, '_>,
    n: &NewShape,
    (kind, frame): (Kind, bool),
    (el, uri, text): (&RawElement, Option<&str>, &str),
    (page, pfx): (&ScanPage, &Pfx),
    out: &mut KeptMarkup,
) -> Result<bool, WriteError> {
    let words = holds_words(&n.shape);
    let local = local_of(&el.name);
    if uri == Some(DRAW_URI) && local == "text-box" && frame && kind == Kind::Plain && out.beside.whole.is_none() {
        if !words {
            out.beside.whole = Some(text.to_owned());
            note_rows(ed, &n.shape, el, &mut out.beside)?;
            return Ok(true);
        }
        if !el.attrs.is_empty() {
            ed.work.charge_copy(model::element_total(el, MOST_KEPT_PER_SHAPE).unwrap_or(MOST_KEPT_PER_SHAPE), ed.limits)?;
            let text_box = RawElement { name: Arc::from(BOX_NAME), attrs: el.attrs.clone(), children: Vec::new() };
            put_box(ed, &text_box, (kind, frame), (page, pfx), out)?;
        }
        ed.work.charge_steps(el.children.len())?;
        // The children before the box's first paragraph stay before the words, and any other after them.
        let mut after = 0u32;
        for child in &el.children {
            if let RawNode::Element(inner) = child
                && is_paragraph(ed.name_uri(inner, page, pfx).as_deref(), local_of(&inner.name))
            {
                after = u32::MAX;
                leave_empty(inner, out);
                continue;
            }
            put_child(ed, (child, after), kind, (page, pfx), out)?;
        }
        return Ok(true);
    }
    if words && is_paragraph(uri, local) && !holds_characters(el) {
        leave_empty(el, out);
        return Ok(true);
    }
    // (A custom shape takes a paragraph and a list. Its heading rides in DiaCraft's data, where no reader looks for rows.)
    if is_paragraph(uri, local) && (kind != Kind::Custom || super::custom_takes_words(uri, local)) {
        note_rows(ed, &n.shape, el, &mut out.beside)?;
    }
    Ok(false)
}

/// Notes whether the rows of `shape`, which has no text, are what the empty paragraph in `el` says: markup that the shape kept, and that is written. **Asked once for a shape**, whatever it kept: the
/// elements walked, and the cells and the long texts that the stamp of the rows reads, are charged first.
fn note_rows(ed: &mut Editor<'_, '_>, shape: &Shape, el: &RawElement, beside: &mut BesideText) -> Result<(), WriteError> {
    if beside.asked || shape.text.is_some() || !holds_paragraph(ed, el)? {
        return Ok(());
    }
    beside.asked = true;
    let rows = shape.sheet.sections.iter().filter(|s| EMPTY_TEXT_SECTIONS.contains(&s.name.as_str())).flat_map(|s| s.rows.iter());
    let read = rows.flat_map(|row| row.cells.values()).map(|cell| 1 + long_text_bytes(cell) / BYTES_A_STEP);
    ed.work.charge_steps(read.fold(0, usize::saturating_add))?;
    beside.says_the_rows = empty_text_as_read(shape) == Some(true);
    Ok(())
}

/// Whether a paragraph or a heading is `el` or in it. A step for each element.
fn holds_paragraph(ed: &mut Editor<'_, '_>, el: &RawElement) -> Result<bool, WriteError> {
    let mut stack: Vec<&RawElement> = vec![el];
    while let Some(here) = stack.pop() {
        ed.work.charge_steps(1)?;
        if matches!(local_of(&here.name), "p" | "h") {
            return Ok(true);
        }
        stack.extend(here.children.iter().filter_map(|child| if let RawNode::Element(inner) = child { Some(inner) } else { None }));
    }
    Ok(false)
}

/// Whether anything in `el` is a character a reader shows: the words of an object that a stand-in is written for are kept as elements too, and stay. (The walk goes over what the markup was made of,
/// which was charged and bounded, with a stack of its own.)
fn holds_characters(el: &RawElement) -> bool {
    let mut stack: Vec<&RawElement> = vec![el];
    while let Some(here) = stack.pop() {
        for child in &here.children {
            match child {
                RawNode::Element(inner) => stack.push(inner),
                RawNode::Text(text) if !text.trim().is_empty() => return true,
                _ => {}
            }
        }
    }
    false
}

/// Whether an element is one an empty text of the file was made of.
fn is_paragraph(uri: Option<&str>, local: &str) -> bool {
    uri == Some(TEXT_URI) && matches!(local, "p" | "h" | "list")
}

/// Counts an empty paragraph that words stand in place of, when it held an element.
fn leave_empty(el: &RawElement, out: &mut KeptMarkup) {
    let holds = el.children.iter().any(|child| matches!(child, RawNode::Element(_)));
    out.left_elements = out.left_elements.saturating_add(usize::from(holds));
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/shapes/beside_text/tests.rs"]
mod tests;
