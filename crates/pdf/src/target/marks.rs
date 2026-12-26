//! The marks of a page whose file has a structure tree: which element of the tree each thing drawn belongs to.
//!
//! Marked content does not nest, so there is one mark at a time. It is opened when something is drawn, stays open for what belongs to the same element, and ends
//! where the next thing belongs elsewhere: a member of a group ends the group's mark, and the group opens another after it. A clip begins and ends outside every
//! mark. **What belongs where**: a shape with alt text is a figure and holds everything drawn for it and in it; the words of a shape without are a paragraph;
//! the rest is an artifact, which a reader passes over, unless it is in a group with alt text. The shapes of a background are artifacts whatever they say.

use std::ops::Range;

use craft_pdf::write::backend as krilla;
use diacraft_render::export::TextMode;
use diacraft_render::{ShapeLabel, TextRun};
use krilla::tagging::{Artifact, ArtifactType, ContentTag, Identifier};

use super::PdfTarget;
use crate::publish::tags::{Kind, PageTree};
use crate::spoken::spoken;

/// The most characters of a shape's alt text, or of its words said in place of outlines: as UTF-16 they fit the longest text an archive file may hold (32,767 bytes).
const MOST_SPOKEN: usize = 8_000;

/// What an element of the tree costs in the file besides its text, in bytes, and what a mark costs.
const BYTES_PER_TAG: u64 = 192;
const BYTES_PER_MARK: u64 = 64;

/// The marks of one page and the tree they build.
pub(crate) struct Marks {
    /// The `ID` of the page that is read. The shapes of any other page are a background's.
    page: u32,
    tree: PageTree,
    /// The shapes being drawn, the outermost first.
    open: Vec<Shape>,
    /// The words being drawn, of a shape whose words are a paragraph.
    words: Option<Words>,
    /// What the mark that is open belongs to, if one is.
    mark: Option<Owner>,
    /// The open mark takes everything drawn, whatever it is: a layer or a blur is being written.
    held: bool,
    /// What the paragraphs made since the last mark cost in the file, in bytes.
    owed: u64,
    /// Each letter written as text has to stand for a character with a meaning of its own.
    strict: bool,
}

/// A shape that has begun and not ended.
#[derive(Clone, Copy)]
struct Shape {
    /// The element its paragraph, its members and its link go into.
    inside: usize,
    /// The figure its drawing belongs to: its own, or that of a group around it.
    figure: Option<usize>,
    paragraph: Option<usize>,
    /// Its own alt text says it all, its words too.
    said: bool,
    background: bool,
}

/// The words of a shape as they are drawn.
struct Words {
    text: String,
    /// Some of them have been written as text.
    letters: bool,
    /// Some of them are outlines.
    outlines: bool,
}

/// What a mark belongs to: an element of the tree, or none for an artifact.
type Owner = Option<usize>;

impl Marks {
    /// The marks of the page `page`, called `name`. With `strict` a letter of the private use area, which means nothing without its font, is not written as text.
    pub(crate) fn new(page: u32, name: String, strict: bool) -> Marks {
        Marks { page, tree: PageTree::new(name), open: Vec::new(), words: None, mark: None, held: false, owed: 0, strict }
    }

    /// Whether a letter that stands for no character with a meaning of its own is drawn as outlines.
    pub(crate) fn is_strict(&self) -> bool {
        self.strict
    }

    /// Begins a shape, and gives what it costs in the file.
    pub(super) fn begin(&mut self, label: &ShapeLabel<'_>) -> u64 {
        self.words = None;
        let around = self.open.last().copied();
        let (inside, figure) = around.map_or((PageTree::PAGE, None), |around| (around.inside, around.figure));
        let background = around.map_or(label.page != Some(self.page), |around| around.background);
        let alt = if background { None } else { alt_of(label) };
        let cost = alt.as_ref().map_or(0, |alt| BYTES_PER_TAG.saturating_add(alt.len() as u64));
        self.open.push(match alt {
            Some(alt) => {
                let own = self.tree.add(inside, Kind::Figure(alt));
                Shape { inside: own, figure: Some(own), paragraph: None, said: true, background }
            }
            None => Shape { inside, figure, paragraph: None, said: false, background },
        });
        cost
    }

    /// Ends the innermost shape. For one with a link, gives the element the link annotation goes into: it stands in the shape's own figure or paragraph, else in
    /// the shape's place.
    pub(super) fn end(&mut self, linked: bool) -> Option<usize> {
        self.words = None;
        let shape = self.open.pop()?;
        linked.then(|| self.tree.add(shape.paragraph.unwrap_or(shape.inside), Kind::Link))
    }

    /// The words `text` of the innermost shape begin. They are its paragraph, unless its alt text stands for them, it is a background's or they are blank.
    pub(super) fn begin_words(&mut self, text: &str) {
        let apart = self.open.last().is_some_and(|shape| !shape.said && !shape.background);
        self.words = (apart && !text.trim().is_empty()).then(|| Words { text: spoken(text, MOST_SPOKEN), letters: false, outlines: false });
    }

    /// The words end. Where some of them are outlines, gives the paragraph and what it is to say.
    pub(super) fn end_words(&mut self) -> Option<(usize, String)> {
        let (words, paragraph) = (self.words.take()?, self.open.last()?.paragraph?);
        (words.outlines || !words.letters).then_some((paragraph, words.text))
    }

    /// The tree, whole.
    pub(super) fn into_tree(self) -> PageTree {
        self.tree
    }

    /// What the next thing drawn belongs to. The paragraph of a shape is made here, for its first letter.
    fn owner(&mut self) -> Owner {
        let shape = self.open.last_mut()?;
        if shape.background {
            return None;
        }
        if self.words.is_none() {
            return shape.figure;
        }
        if shape.paragraph.is_none() {
            shape.paragraph = Some(self.tree.add(shape.inside, Kind::Paragraph(None)));
            self.owed = self.owed.saturating_add(BYTES_PER_TAG);
        }
        shape.paragraph
    }

    /// The mark `leaf` of `owner` has been opened.
    fn opened(&mut self, owner: Owner, leaf: Identifier) {
        self.mark = Some(owner);
        if let Some(element) = owner {
            self.tree.put(element, leaf);
        }
    }
}

impl PdfTarget<'_> {
    /// Opens the mark that what is drawn next belongs to, and ends the one before when it is another's.
    pub(super) fn mark_drawing(&mut self) {
        let Some(marks) = self.marks().filter(|marks| !marks.held) else { return };
        let owner = marks.owner();
        if marks.mark == Some(owner) {
            return;
        }
        let owed = std::mem::take(&mut marks.owed);
        self.end_mark();
        let tag = match owner {
            Some(_) => ContentTag::Other,
            None => ContentTag::Artifact(Artifact::with_kind(ArtifactType::Other)),
        };
        let leaf = self.surface.start_tagged(tag);
        if let Some(marks) = self.marks() {
            marks.opened(owner, leaf);
        }
        self.charge(BYTES_PER_MARK.saturating_add(owed));
    }

    /// The words of the innermost shape end. What their paragraph says counts against the bytes the sheet may cost.
    pub(super) fn finish_words(&mut self) {
        let Some((paragraph, words)) = self.marks().and_then(Marks::end_words) else { return };
        if self.charge(words.len() as u64)
            && let Some(marks) = self.marks()
        {
            marks.tree.say(paragraph, words);
        }
    }

    /// The stretches of `run` that are written as text. Where that is not all of it, the paragraph will say its words.
    pub(super) fn written_stretches(&mut self, run: &TextRun<'_>) -> Vec<Range<usize>> {
        let found = if self.text == TextMode::AsText { crate::text::stretches(self, run) } else { Vec::new() };
        let written = found.iter().map(ExactSizeIterator::len).fold(0, usize::saturating_add);
        if written < run.glyphs.len() {
            self.mark_outlined();
        }
        found
    }

    /// Writes `run` as text, or says `false`: its letters are to be drawn as outlines, and the paragraph will say its words.
    pub(super) fn writes_as_text(&mut self, run: &TextRun<'_>) -> bool {
        let written = crate::text::write_run(self, run);
        if !written {
            self.mark_outlined();
        }
        written
    }

    fn mark_outlined(&mut self) {
        if let Some(words) = self.marks().and_then(|marks| marks.words.as_mut()) {
            words.outlines = true;
        }
    }

    /// Opens the mark of letters that are written as text.
    pub(crate) fn mark_letters(&mut self) {
        self.mark_drawing();
        if let Some(words) = self.marks().and_then(|marks| marks.words.as_mut()) {
            words.letters = true;
        }
    }

    /// Ends the mark that is open.
    pub(super) fn end_mark(&mut self) {
        let open = self.marks().filter(|marks| !marks.held).and_then(|marks| marks.mark.take());
        if open.is_some() {
            self.surface.end_tagged();
        }
    }

    /// Opens the mark of what is drawn next and keeps it for all that `write` writes, on the page and in streams of their own.
    pub(super) fn in_one_mark(&mut self, write: impl FnOnce(&mut Self)) {
        self.mark_drawing();
        self.hold_mark(true);
        write(self);
        self.hold_mark(false);
    }

    fn hold_mark(&mut self, held: bool) {
        if let Some(marks) = self.marks() {
            marks.held = held;
        }
    }
}

/// What a shape says of itself: its alt text's title, then the description, in one line. `None` when it holds neither.
fn alt_of(label: &ShapeLabel<'_>) -> Option<String> {
    let (title, description) = (label.title.trim(), label.description.trim());
    let whole = match (title.is_empty(), description.is_empty()) {
        (true, true) => return None,
        (false, true) => title.to_owned(),
        (true, false) => description.to_owned(),
        (false, false) if title == description => title.to_owned(),
        (false, false) => {
            let stop = if title.ends_with(['.', '!', '?', ':', ';', ',']) { " " } else { ". " };
            [title, stop, description].concat()
        }
    };
    let alt = spoken(&whole, MOST_SPOKEN);
    (!alt.trim().is_empty()).then_some(alt)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/target/marks/tests.rs"]
mod tests;
