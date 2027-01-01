//! Labels, plain and HTML, read into paragraphs of runs (S-R24 to S-R27).
//!
//! **No label is rendered or run** (S-R25): a label with `html=1` is read by [`read_html`] with this crate's own bounded tokenizer, and what the table of S-R25 does
//! not name keeps only its text. A label without it is plain text ([`read_plain`], S-R26). `lexer` cuts the tags and the text, [`diacraft_container::entity`]
//! decodes the references, `label` walks the tokens into [`Para`]graphs of [`Run`]s, and `css` reads the style attribute and the colours.
//!
//! **The budget.** A label is cut at [`MAX_LABEL_BYTES`](crate::limits::MAX_LABEL_BYTES) with `drawio_label_too_long`. Every pass charges
//! [`Unit::LabelSteps`](crate::report::Unit::LabelSteps) **before it runs**: the label's bytes, each token, the bytes each text or attribute decodes, and
//! [`PARA_STEPS`] or [`RUN_STEPS`] for each paragraph or run it builds. A refused charge is `drawio_too_complex` and ends the open. Nothing recurses.

mod css;
mod keep;
mod label;
mod lexer;
mod options;
mod pasted;
mod rgb;

pub use keep::{Keep, addresses_of, keep_of, placeholder_in_tag};
pub use label::{read_html, read_pasted_html, read_plain};
pub use options::Options;
pub use pasted::{ListMark, ParaExtra, PastedLabel, RunExtra, Tab, TabKind};
pub use rgb::Rgb;

pub(crate) use css::{first_family, link_of};
use std::sync::Arc;

/// The class words of the warnings of this reader (M-WARN).
pub mod warn {
    /// An element that holds something DiaCraft does not show (`img`, `svg`, `math`, `iframe`, a form, a picture or a player), dropped with what is inside it. One for each
    /// element that is dropped, and none for the ones inside it.
    pub const LABEL_CONTENT_DROPPED: &str = "drawio_label_content_dropped";
    /// A label of more than the cap of a label, cut (S-R25).
    pub const LABEL_TOO_LONG: &str = "drawio_label_too_long";
    /// A label of a drawing whose `math` is on, with text between `$$` and `$$` or between two backquotes, shown as it is (S-R27).
    pub const MATH_SHOWN_AS_TEXT: &str = "drawio_math_shown_as_text";
}

/// A line break inside a paragraph: what `br` and, in a plain label, a line feed become. The model reads U+2028 as a break of the line that does not end the paragraph,
/// and a paragraph ends where the text has a line feed.
pub const LINE_BREAK: char = '\u{2028}';

/// The steps a paragraph that is built costs, on top of the bytes it was made of: 16. A paragraph is a `Para` pushed, and the model will write a row for it; the number is what the
/// timed twins of `integration-tests/crates/mxfile/it/html/label_hostile.rs` measure it at, so that a label of a million paragraphs is counted as dear as it is.
pub const PARA_STEPS: u64 = 16;

/// The steps a run that is built costs, on top of the bytes it was made of: 8. A run is a new `Run` with a format cloned into it, and the model will write a row for it.
pub const RUN_STEPS: u64 = 8;

/// What a document of HTML from outside a drawing holds, for a reader of pasted HTML: its body, the first picture it carries itself, and whether it names one elsewhere.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Scan<'a> {
    /// The text from after `</head>`, or all of it.
    pub body: &'a str,
    /// The address of the first `img` that is a `data:` address of a picture in base64, as written.
    pub picture: Option<&'a str>,
    /// Whether an `img` names a picture elsewhere.
    pub elsewhere: bool,
}

/// The horizontal alignment a block says for its paragraph: `text-align` of its `style` (S-R25).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// `left` (and `start`).
    Left,
    /// `center`.
    Center,
    /// `right` (and `end`).
    Right,
    /// `justify`.
    Justify,
}

/// Raised or lowered text: `sub` and `sup`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Script {
    /// Neither.
    #[default]
    Normal,
    /// `sub`.
    Sub,
    /// `sup`.
    Super,
}

/// What a run says of its text beyond the cell's style (S-R25). **A field that is `None` says nothing**, so that the run keeps what the cell's own style gives it (the first
/// `Character` row of the shape); a flag that is `Some(false)` says the run is not bold (or italic, or underlined, or struck) although the cell's style is, which is
/// what `font-weight: normal` says inside a bold cell. A size is in px, and a px is 0.01 inch.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RunFmt {
    /// `b`, `strong`, a heading, `font-weight` (bold from 600).
    pub bold: Option<bool>,
    /// `i`, `em`, `font-style: italic`.
    pub italic: Option<bool>,
    /// `u`, `ins`, `text-decoration: underline`.
    pub underline: Option<bool>,
    /// `s`, `strike`, `del`, `text-decoration: line-through`.
    pub strike: Option<bool>,
    /// `sub` and `sup`.
    pub script: Script,
    /// The first family `font face` or `font-family` names, quotes removed.
    pub family: Option<Arc<str>>,
    /// `font size` (1 to 7, as a browser sizes them), or a `font-size` length, percentage or keyword, in px; always finite, and 0 for letters the label gives no size, which draw
    /// nothing.
    pub size_px: Option<f64>,
    /// `font color` or `color`, with the opacity of a `color` of a `style`.
    pub color: Option<Rgb>,
}

/// A piece of a paragraph whose text has one format. Its text is never empty, and the run next to it has another format.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    /// The text, with a [`LINE_BREAK`] where a line breaks and a tab between the cells of a table row.
    pub text: String,
    /// Its format.
    pub fmt: RunFmt,
}

/// Where the blocks of a label place a paragraph (S-R62), in px, as `SpBefore`, `SpAfter`, `IndLeft`, `IndRight`, `IndFirst` and `SpLine` hold it. All zero and
/// `None` is what a paragraph nothing is said of has.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ParaSpace {
    /// The space above the paragraph, and the space below the last one.
    pub before: f64,
    pub after: f64,
    /// The indents at the sides, and of the first line.
    pub left: f64,
    pub right: f64,
    pub first: f64,
    /// `SpLine`: negative, the line height as a share of the size. `None` is 1.2.
    pub line: Option<f64>,
}

/// A paragraph: runs of text, and the alignment its block says. A paragraph with no run is an empty line (`<div><br></div>`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Para {
    /// `text-align` of the block it is in, or of the nearest block around it that says one; `None` leaves the cell's own `align`.
    pub align: Option<Align>,
    /// Its runs, in order.
    pub runs: Vec<Run>,
    /// The direction of the paragraph (S-R40): the cell's `textDirection`, which [`Label::set_direction`] gives each paragraph of a label read. Left to right until it is set, as a
    /// label read says nothing of it itself.
    pub direction: crate::style::TextDirection,
    /// Its spaces, indents and line height.
    pub space: ParaSpace,
}

/// The first link of a label, when it is one DiaCraft keeps (S-R25): the scheme is `http:`, `https:`, `mailto:` or a page link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    /// An `http:`, `https:` or `mailto:` address, as the `href` has it (white space at its ends and inside removed, as a browser does).
    Url(String),
    /// A link to a page of the file, `data:page/id,` and the page's `id`.
    Page(String),
}

/// A label read: its paragraphs, its first link and the ground of its words.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Label {
    /// The paragraphs, in order. A label with no text has none.
    pub paras: Vec<Para>,
    /// The first `a` of the label that has an `href`, when its address is kept; the others are not read (gives it to the shape when the wrapper has no link).
    pub link: Option<Link>,
    /// The one background color every character that shows stands on, when there is one.
    pub ground: Option<Rgb>,
}

impl Label {
    /// The text as the model holds it: the paragraphs' runs joined, and a line feed between paragraphs.
    pub fn text(&self) -> String {
        let mut out = String::new();
        for (n, para) in self.paras.iter().enumerate() {
            if n > 0 {
                out.push('\n');
            }
            for run in &para.runs {
                out.push_str(&run.text);
            }
        }
        out
    }

    /// The model's text adds no line for a last line feed, so a label whose last line is empty takes one more paragraph after it. The
    /// breaks that end a label after words are empty lines, and so is a line feed that ends it and made no break (`feed`, with `nl2Br=0`).
    pub(crate) fn keep_last_line(&mut self, feed: bool) {
        let Some(last) = self.paras.last_mut() else { return };
        let mut empty = usize::from(feed);
        // A paragraph of breaks alone stays as it is: its lines are drawn so.
        if last.runs.iter().any(|run| run.text.chars().any(|c| c != LINE_BREAK)) {
            while let Some(run) = last.runs.last_mut() {
                while run.text.ends_with(LINE_BREAK) {
                    run.text.pop();
                    empty = empty.saturating_add(1);
                }
                if !run.text.is_empty() {
                    break;
                }
                last.runs.pop();
            }
        }
        if empty > 0 || last.runs.is_empty() {
            empty = empty.saturating_add(1);
        }
        // The space below the label is below its last line.
        let after = std::mem::take(&mut last.space.after);
        let space = ParaSpace { before: 0.0, ..last.space };
        let line = Para { align: last.align, runs: Vec::new(), direction: last.direction, space };
        self.paras.extend(std::iter::repeat_n(line, empty));
        if let Some(end) = self.paras.last_mut() {
            end.space.after = after;
        }
    }

    /// Gives each paragraph of the label the direction of the cell's `textDirection` (S-R40): the model's `Paragraph` rows are `Flags` 1 for right to left (`Para::direction.flags()`).
    pub fn set_direction(&mut self, direction: crate::style::TextDirection) {
        for para in &mut self.paras {
            para.direction = direction;
        }
    }

    /// Whether the label holds no text at all: no paragraph, or one empty one. Empty paragraphs more than one are the line feeds between them, which are text.
    pub fn is_empty(&self) -> bool {
        match self.paras.as_slice() {
            [] => true,
            [only] => only.runs.is_empty(),
            _ => false,
        }
    }
}

/// Whether letters of the format `fmt` draw nothing: a size of 0, or a color with no opacity.
pub(crate) fn draws_nothing(fmt: &RunFmt) -> bool {
    fmt.size_px == Some(0.0) || fmt.color.is_some_and(|color| color.a == 0)
}

/// Looks through the tags of `text` once. What a `script`, a `style`, a `template` and a `noscript` hold is not looked at. Nothing is fetched.
pub fn scan_document(text: &str) -> Scan<'_> {
    let mut scan = Scan { body: text, picture: None, elsewhere: false };
    let mut lexer = lexer::Lexer::new(text);
    // The elements open whose content is not the document's.
    let mut aside = 0usize;
    while let Some(token) = lexer.next() {
        match token {
            lexer::Tok::Start => {
                let name = lexer.tag().name;
                if ["script", "style"].iter().any(|raw| name.eq_ignore_ascii_case(raw)) {
                    lexer.skip_raw_text(name);
                } else if ["template", "noscript"].iter().any(|nested| name.eq_ignore_ascii_case(nested)) {
                    aside = aside.saturating_add(1);
                } else if aside == 0 && name.eq_ignore_ascii_case("img") {
                    let address = lexer.tag().attr("src").map(str::trim).unwrap_or_default();
                    if is_picture_data(address) {
                        if scan.picture.is_none() {
                            scan.picture = Some(address);
                        }
                    } else if !address.is_empty() {
                        scan.elsewhere = true;
                    }
                }
            }
            lexer::Tok::End(name) => {
                if ["template", "noscript"].iter().any(|nested| name.eq_ignore_ascii_case(nested)) {
                    aside = aside.saturating_sub(1);
                } else if aside == 0 && name.eq_ignore_ascii_case("head") {
                    scan.body = lexer.rest();
                }
            }
            lexer::Tok::Text(_) | lexer::Tok::Skip => {}
        }
    }
    scan
}

/// `data:image/<type>;base64,…`, the only address a picture is read from.
fn is_picture_data(address: &str) -> bool {
    let head = address.get(..address.find(',').unwrap_or(0)).unwrap_or_default().to_ascii_lowercase();
    head.starts_with("data:image/") && head.ends_with(";base64")
}
