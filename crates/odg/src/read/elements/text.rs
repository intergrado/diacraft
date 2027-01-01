//! A shape's text.
//!
//! * **Paragraphs and runs**: each distinct set of what a paragraph's chain resolves is one `Paragraph` row, and each distinct set of what a
//!   run's chain resolves one `Character` row, numbered from 0 in order of first use. A span's chain is flattened with the enclosing ones into one
//!   layer, so a span nested deep costs what one alone does. The `pp` and `cp` markers open each paragraph and run whose row differs from the one
//!   before, `cp` before `pp` where both open one place.
//! * **White space** collapses as LibreOffice reads it: a run of spaces alone at a paragraph's end is a space of the text, and a run that holds
//!   a tab, a line feed or a carriage return there goes. **Lists** make bulleted paragraphs; a numbered level gives no cell and is kept.
//!   **Fields** are `Field` rows with the shown text as the cached value; any other field reads as its shown text and is kept.
//! * **A text with no characters** is no text, and what its paragraph says is row 0 of `Paragraph` and `Character`.
//! * Tab stops of a paragraph's own style are kept and not modelled: the shape's tab stops are its `Tabs` row 0 (`props.rs`).
mod bullet;
mod highlight;
pub(crate) mod last_break;
mod numbering;
pub(crate) mod page_words;
mod row_of;
mod rules;
mod run;

use std::rc::Rc;

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{Cell, OdfListLevel, RawElement, Text, TextPart, breaks_kept};

use super::shapes::Cx;
use crate::error::OdgError;
use crate::ext::hidden_runs;
use crate::read::styling::props::Serves;
use crate::read::styling::styles::Resolved;
use crate::read::values::names::{Names, Ns};
use crate::read::{Reader, cost};
use numbering::Numbering;
use row_of::RowOf;
pub(crate) use rules::TextRules;
pub(crate) use run::MOST_SPACES;
pub(crate) use run::empty::base_cells;
use run::{Para, Piece, State, list, paragraph};

/// The text of a shape and the rows it needs.
#[derive(Default)]
pub(crate) struct TextOut<'t> {
    pub text: Option<Text>,
    /// The cells of each `Paragraph` row, by `IX`. A text with no characters has the rows its empty paragraph says.
    pub paragraphs: Vec<Vec<(&'static str, Cell)>>,
    /// The cells of each `Character` row, by `IX`.
    pub characters: Vec<Vec<(&'static str, Cell)>>,
    /// The `Field` rows, by `IX`: each value cell.
    pub fields: Vec<Cell>,
    /// Whether the text holds the frame of an object: as a child of the text box or in a paragraph. The model keeps nothing of such a frame, so the caller marks the
    /// shape.
    pub holds_object: bool,
    /// The colour every word has behind its letters ([`highlight`]), the shape's `TextBkgnd`.
    pub highlight: Option<String>,
    /// What each paragraph of the file named, in the file's order: its style's name, where each span begins and ends, and a stamp of its characters. The
    /// text's `OdfText` is made of it once the rows are in the shape's sheet.
    pub odf: Vec<ParaOdf>,
    /// The children of the container that hold no paragraph of the text, in order, each with how many paragraphs stood before it. None for a text with no characters.
    pub others: Vec<(u32, &'t El)>,
}

/// What a `text:span` named, or another element of the paragraph's text, and where it lay in its paragraph's characters.
pub(crate) struct SpanOdf {
    pub style: Option<usize>,
    pub name: Option<Arc<str>>,
    pub from: usize,
    pub to: usize,
    /// The `Character` row of the span's own text, when it has any.
    pub row: Option<u32>,
    /// Whether it is a `text:span` (its style is held with it), and not a hyperlink, a field or another element.
    pub span: bool,
    /// Its element, when it is not a `text:span` with no attribute but its style name.
    pub element: Option<Arc<RawElement>>,
    /// Where it was opened among the elements of its paragraph: of two runs over the same characters the one opened first is the outer.
    pub opened: usize,
}

/// What a paragraph named: see [`TextOut::odf`].
pub(crate) struct ParaOdf {
    pub style: Option<usize>,
    pub name: Option<Arc<str>>,
    /// The `Paragraph` row.
    pub row: u32,
    /// The `Character` row of the paragraph's own text, the characters no span holds (they read through the paragraph's style, text properties included), when it has any.
    pub own_row: Option<u32>,
    /// A stamp of the paragraph's characters and where its spans lie, as read.
    pub characters: diacraft_doc::Stamp,
    pub spans: Vec<SpanOdf>,
    /// Its element, when it is not a `text:p` with no attribute but its style name.
    pub element: Option<Arc<RawElement>>,
    /// The lists it is in, each held by the paragraph that opens it.
    pub levels: Vec<OdfListLevel>,
}

/// The reading of one text whose blocks may stand in more than one element: a table cell's, with the words of the cells under its span.
pub(crate) struct Blocks<'v, 't> {
    st: State<'v>,
    others: Vec<(u32, &'t El)>,
    /// The styles found before this text was read.
    found: usize,
}

impl<'v, 't> Blocks<'v, 't> {
    pub(crate) fn new(cx: &Cx<'_>, shape_layers: &'v [(Rc<Resolved>, Serves)], size: f64) -> Self {
        let st = State {
            shape_layers,
            size,
            run_size: size,
            rules: TextRules::default(),
            last_letters: None,
            paragraphs: Numbering::default(),
            characters: Numbering::default(),
            fields: Vec::new(),
            paras: Vec::new(),
            base: None,
            asian_alone: false,
            holds_object: false,
            levels: Vec::new(),
            tab: None,
            highlight: highlight::Highlight::default(),
        };
        Blocks { st, others: Vec::new(), found: cx.set.found_so_far() }
    }

    /// Reads one child of the element that holds the text: a paragraph or a list, else it is held among the others.
    pub(crate) fn child(&mut self, r: &mut Reader, names: &mut Names<'t>, cx: &mut Cx<'_>, child: &'t El) -> Result<(), OdgError> {
        let st = &mut self.st;
        let mark = names.enter(child);
        st.holds_object |= super::shapes::frame_holds_object(names, child);
        let before = st.paras.len();
        match names.element(child) {
            (Ns::Text, "p" | "h") => {
                r.saw_element();
                paragraph(r, names, cx, child, st, None)?;
            }
            (Ns::Text, "list") => {
                r.saw_element();
                list(r, names, cx, child, st, None, 1)?;
            }
            _ => {}
        }
        names.leave(mark);
        if st.paras.len() == before {
            r.take_items(1)?;
            self.others.push((u32::try_from(before).unwrap_or(u32::MAX), child));
        }
        Ok(())
    }

    /// The text and rows of the blocks read.
    pub(crate) fn finish(mut self, r: &mut Reader, cx: &mut Cx<'_>) -> Result<TextOut<'t>, OdgError> {
        if no_text(&self.st.paras) {
            self.st.run_of_no_letters(r, cx)?;
        }
        let out = finish(r, self.st, self.others)?;
        if out.text.is_none() {
            // An empty text is held as the markup it is (`frame_shows::beside_text`), and what it names is held with it.
            cx.set.let_go(self.found);
        }
        Ok(out)
    }
}

/// Reads the text children of `container` (a shape, or a frame's `draw:text-box`): its `text:p`, `text:h` and `text:list`. Its other
/// children are given back, each with the paragraphs before it. The shape's text chain is `shape_layers`, and `size` its text's size.
pub(crate) fn read<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &mut Cx<'_>,
    container: &'t El,
    shape_layers: &[(Rc<Resolved>, Serves)],
    size: f64,
) -> Result<TextOut<'t>, OdgError> {
    read_by(r, names, cx, container, (shape_layers, size), TextRules::Current)
}

/// Reads the text children of `container` as [`read`] does, by `rules`.
pub(crate) fn read_by<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    cx: &mut Cx<'_>,
    container: &'t El,
    (shape_layers, size): (&[(Rc<Resolved>, Serves)], f64),
    rules: TextRules,
) -> Result<TextOut<'t>, OdgError> {
    let mut blocks = Blocks::new(cx, shape_layers, size);
    blocks.st.rules = rules;
    for child in container.elements() {
        blocks.child(r, names, cx, child)?;
    }
    blocks.finish(r, cx)
}

/// Whether `el` is a text child of a shape (what [`read`] reads).
pub(crate) fn is_text<'t>(names: &Names<'t>, el: &'t El) -> bool {
    matches!(names.element(el), (Ns::Text, "p" | "h" | "list"))
}

/// The text and rows of everything read.
fn finish<'t>(r: &mut Reader, st: State<'_>, others: Vec<(u32, &'t El)>) -> Result<TextOut<'t>, OdgError> {
    let State { paragraphs, characters, fields, paras, holds_object, highlight, .. } = st;
    // A paragraph that holds nothing but marks is as empty as one that holds nothing: the marks are not held when the text is empty. (A drawing object a paragraph holds alone is no
    // exception: the shape keeps the empty text's paragraph whole, the object in it, as its own markup, `frame_shows::beside_text`.)
    // **The rows of the one empty paragraph are the shape's**: words typed there are on them, as another program sets them.
    if no_text(&paras) {
        return Ok(TextOut { holds_object, paragraphs: paragraphs.rows, characters: characters.rows, ..TextOut::default() });
    }
    // Each run of characters becomes one part, its buffer let go: the pieces are moved in and dropped as they go, so the text is held at most twice while it is put
    // together.
    let (parts, odf) = build_parts(&paragraphs, &characters, paras);
    // Each paragraph is a line of its own, though a blank in another format or nothing but blanks ends it: no blank of the markup's text is the file's indentation, which is collapsed.
    let parts = breaks_kept(parts, |_| false);
    // Each part its place in the list and, for a run of characters, its string ([`super::text::cost::TEXT_PART`]); the characters were charged as they were read.
    charge(r, &parts)?;
    Ok(TextOut {
        text: Some(Text { parts, ..Default::default() }),
        paragraphs: paragraphs.rows,
        characters: characters.rows,
        fields,
        holds_object,
        highlight: highlight.of_every_word(),
        odf,
        others,
    })
}

/// Whether every paragraph holds nothing but marks, and there is at most one: the text is empty.
fn no_text(paras: &[Para]) -> bool {
    paras.iter().all(|p| p.pieces.iter().all(|piece| matches!(piece, Piece::Raw(_)))) && paras.len() <= 1
}

/// The text's parts from its paragraphs, and what each paragraph named, in the file's order.
fn build_parts(paragraphs: &Numbering, characters: &Numbering, paras: Vec<Para>) -> (Vec<TextPart>, Vec<ParaOdf>) {
    let first_empty = |n: &Numbering| n.rows.first().is_none_or(Vec::is_empty);
    let mut prev_pp: Option<u32> = first_empty(paragraphs).then_some(0);
    let mut prev_cp: Option<u32> = first_empty(characters).then_some(0);
    let mut chars = String::new();
    let mut parts: Vec<TextPart> = Vec::new();
    let flush = |chars: &mut String, parts: &mut Vec<TextPart>| {
        if !chars.is_empty() {
            parts.push(TextPart::Chars(std::sync::Arc::from(std::mem::take(chars))));
        }
    };
    let mut odf: Vec<ParaOdf> = Vec::with_capacity(paras.len());
    for (i, para) in paras.into_iter().enumerate() {
        odf.push(para.odf);
        if i > 0 {
            chars.push('\n');
        }
        let first_row = para.pieces.iter().find_map(|p| match p {
            Piece::Chars { row, .. } | Piece::Field { row, .. } => Some(*row),
            Piece::Raw(_) => None,
        });
        // A run of hidden words has its row's number with the mark of them ([`hidden_runs`]): the markers name the row.
        // A line with no letter stands on the row of its end.
        let first_row = first_row.or(para.end_row).map(hidden_runs::row_of);
        let opens_cp = first_row.filter(|row| prev_cp != Some(*row));
        let opens_pp = (prev_pp != Some(para.row)).then_some(para.row);
        if opens_cp.is_some() || opens_pp.is_some() {
            flush(&mut chars, &mut parts);
        }
        if let Some(row) = opens_cp {
            parts.push(TextPart::Cp(row));
            prev_cp = Some(row);
        }
        if let Some(row) = opens_pp {
            parts.push(TextPart::Pp(row));
            prev_pp = Some(row);
        }
        for piece in para.pieces {
            // A zero-width mark: the run in force is not changed, and the characters before it are a part of their own.
            if let Piece::Raw(node) = piece {
                flush(&mut chars, &mut parts);
                parts.push(TextPart::OdfRaw(Box::new(node)));
                continue;
            }
            let marked = match &piece {
                Piece::Chars { row, .. } | Piece::Field { row, .. } => *row,
                Piece::Raw(_) => continue,
            };
            let row = hidden_runs::row_of(marked);
            if prev_cp != Some(row) {
                flush(&mut chars, &mut parts);
                parts.push(TextPart::Cp(row));
                prev_cp = Some(row);
            }
            if hidden_runs::is_hidden(marked) {
                // The words another program hid are a part of their own, which shows nothing. A field among them is its shown words.
                flush(&mut chars, &mut parts);
                if let Piece::Chars { text, .. } | Piece::Field { shown: text, .. } = piece {
                    parts.push(TextPart::Hidden(std::sync::Arc::from(text)));
                }
                continue;
            }
            match piece {
                Piece::Chars { text, .. } if chars.is_empty() => chars = text,
                Piece::Chars { text, .. } => chars.push_str(&text),
                Piece::Field { ix, shown, .. } => {
                    flush(&mut chars, &mut parts);
                    parts.push(TextPart::Fld { ix, text: std::sync::Arc::from(shown) });
                }
                Piece::Raw(_) => {}
            }
        }
    }
    flush(&mut chars, &mut parts);
    (parts, odf)
}

/// Charges each part of the text ([`cost::TEXT_PART`]) before it is put in the model.
fn charge(r: &mut Reader, parts: &[TextPart]) -> Result<(), OdgError> {
    r.take_items(parts.len().saturating_mul(cost::TEXT_PART))
}
