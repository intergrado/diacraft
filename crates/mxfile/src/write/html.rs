//! A label of runs as draw.io's HTML (S-W4), built only of what draw.io writes and what this crate's reader reads back (S-R25): a
//! `div` for each paragraph (a `ul` of `li` for a run of bullets) with the `style` of its spaces, indents and line height, a `span` for what a run's format differs in, `b`, `i`,
//! `u`, `s`, `sub` and `sup`, and `br`.
//!
//! The HTML is what a cell's `value` holds before the attribute's own escaping ([`crate::write_file`], W-R10), so `<b>` is written `&lt;b&gt;` in the file.

use crate::read::decode::keep_char;
use crate::write::number;
use crate::write::selection::fine;

/// A non-breaking space, which HTML does not fold away.
const NBSP: &str = "&nbsp;";

/// A tab is written as this many spaces (S-W4).
const TAB_SPACES: usize = 4;

/// A run's place above or below the line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Script {
    #[default]
    Normal,
    Sub,
    Super,
}

/// How a paragraph is aligned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
    Justify,
}

/// A run, with only what differs from the cell's own style keys set (S-W4).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    /// Its characters; `\n` is a line break inside the paragraph.
    pub text: String,
    pub font: Option<String>,
    pub size_px: Option<f64>,
    /// Letters of no size, written `font-size:0px`.
    pub zero_size: bool,
    /// `#RRGGBB`, or `rgba(r,g,b,a)` with the opacity from 0 to 1.
    pub colour: Option<String>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub script: Script,
}

/// The height a `div` says its lines have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineHeight {
    /// A share of the size of the letters.
    Share(f64),
    /// A length in px.
    Px(f64),
}

/// What a paragraph's `style` says of its room, lengths in px. A length of 0 is not said.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spacing {
    /// Set only when the least size of the paragraph's letters is below the cell's `fontSize`.
    pub size_px: Option<f64>,
    /// Set only when the line height is not 1.2.
    pub line_height: Option<LineHeight>,
    pub margin_top: f64,
    pub margin_bottom: f64,
    pub margin_left: f64,
    pub margin_right: f64,
    pub text_indent: f64,
}

/// A paragraph: its alignment, whether it is a bullet, the room round it and its runs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Paragraph {
    /// Set only when it differs from the cell's `align`.
    pub align: Option<Align>,
    pub bullet: bool,
    pub spacing: Spacing,
    pub runs: Vec<Run>,
}

/// The label's HTML (S-W4), before W-R10's escaping for the attribute.
pub fn html_label(paragraphs: &[Paragraph]) -> String {
    let mut out = String::new();
    // The `padding-left` of the `ul` that is open.
    let mut listed: Option<f64> = None;
    for paragraph in paragraphs {
        match (paragraph.bullet, listed) {
            (true, None) => listed = Some(open_list(&mut out, &paragraph.spacing)),
            (false, Some(_)) => {
                out.push_str("</ul>");
                listed = None;
            }
            _ => {}
        }
        let tag = if paragraph.bullet { "li" } else { "div" };
        out.push('<');
        out.push_str(tag);
        push_style(&mut out, &declarations(paragraph, listed));
        out.push('>');
        body(&mut out, &paragraph.runs);
        out.push_str("</");
        out.push_str(tag);
        out.push('>');
    }
    if listed.is_some() {
        out.push_str("</ul>");
    }
    out
}

/// Writes the `ul` of a run of bullets whose first is spaced as `first`, and gives its `padding-left`: the `ul` has no space of its own, and keeps its mark in the room of the words
/// when the first has no hang.
fn open_list(out: &mut String, first: &Spacing) -> f64 {
    let indent = first.margin_left;
    out.push_str("<ul style=\"margin:0px;padding-left:");
    out.push_str(&number(indent));
    out.push_str("px");
    if first.text_indent >= 0.0 {
        out.push_str(";list-style-position:inside");
    }
    out.push_str("\">");
    indent
}

/// The declarations of the `style` of `paragraph`, in S-W4's order. In a list of `padding-left` `listed`, a `li` says no `text-indent`, and its `margin-left` is only what its indent
/// differs from the list's.
fn declarations(paragraph: &Paragraph, listed: Option<f64>) -> Vec<String> {
    let spacing = &paragraph.spacing;
    let mut out = Vec::new();
    if let Some(align) = paragraph.align {
        out.push(format!(
            "text-align:{}",
            match align {
                Align::Left => "left",
                Align::Center => "center",
                Align::Right => "right",
                Align::Justify => "justify",
            }
        ));
    }
    if let Some(size) = spacing.size_px.filter(|size| size.is_finite() && *size > 0.0) {
        out.push(format!("font-size:{}px", size_number(size)));
    }
    match spacing.line_height {
        Some(LineHeight::Share(share)) => out.push(format!("line-height:{}", number(share))),
        Some(LineHeight::Px(px)) => out.push(format!("line-height:{}px", number(px))),
        None => {}
    }
    let left = spacing.margin_left - listed.unwrap_or(0.0);
    let indent = if listed.is_some() { 0.0 } else { spacing.text_indent };
    let lengths = [
        ("margin-top", spacing.margin_top),
        ("margin-bottom", spacing.margin_bottom),
        ("margin-left", left),
        ("margin-right", spacing.margin_right),
        ("text-indent", indent),
    ];
    for (name, px) in lengths {
        let written = number(px);
        if written != "0" {
            out.push(format!("{name}:{written}px"));
        }
    }
    out
}

/// A ` style="..."` of the declarations, when there are some.
fn push_style(out: &mut String, declarations: &[String]) {
    if !declarations.is_empty() {
        out.push_str(" style=\"");
        out.push_str(&declarations.join(";"));
        out.push('"');
    }
}

/// A size of letters in px. Letters below 1 px stand only on a page that enlarges its drawing, where a hundredth of a px is much of them.
fn size_number(size: f64) -> String {
    if size < 1.0 { fine(size) } else { number(size) }
}

/// The inside of a paragraph: its runs, and `br` for one with no characters, so that it keeps its line.
fn body(out: &mut String, runs: &[Run]) {
    // The characters each run shows: line ends as one `\n`, a return that ends one run and the line feed that starts the next too, and none that XML cannot hold.
    let mut after_return = false;
    let texts: Vec<(&Run, String)> = runs
        .iter()
        .map(|run| {
            let own = run.text.strip_prefix('\n').filter(|_| after_return).unwrap_or(&run.text);
            if !run.text.is_empty() {
                after_return = run.text.ends_with('\r');
            }
            (run, own.replace("\r\n", "\n").replace('\r', "\n").chars().filter(|c| keep_char(*c)).collect::<String>())
        })
        .filter(|(_, text)| !text.is_empty())
        .collect();
    // The paragraph's characters, one after another through its runs, so that a space can look at what follows it.
    let all: Vec<char> = texts.iter().flat_map(|(_, text)| text.chars()).collect();
    if all.is_empty() {
        out.push_str("<br>");
        return;
    }
    let mut place = 0usize;
    // Whether HTML would fold a space away here: at the paragraph's start, after white space and after a line break.
    let mut folds = true;
    for (run, text) in &texts {
        let close = open_run(out, run);
        for c in text.chars() {
            place = place.saturating_add(1);
            match c {
                '\n' => out.push_str("<br>"),
                // Folded too before a line break and at the paragraph's end.
                ' ' => out.push_str(if folds || all.get(place).is_none_or(|next| *next == '\n') { NBSP } else { " " }),
                '\t' => (0..TAB_SPACES).for_each(|_| out.push_str(NBSP)),
                c => escape_html(out, c),
            }
            folds = matches!(c, ' ' | '\t' | '\n');
        }
        for tag in close.iter().rev() {
            out.push_str("</");
            out.push_str(tag);
            out.push('>');
        }
    }
    // A `br` at the end of a block makes no line of its own (a browser's rule, S-R25), so a text that ends in a line break takes a second.
    if all.last() == Some(&'\n') {
        out.push_str("<br>");
    }
}

/// Writes the tags that open `run` (a `span` of what differs, then `b`, `i`, `u`, `s`, then `sub` or `sup` innermost) and gives the names to close, outermost first.
fn open_run(out: &mut String, run: &Run) -> Vec<&'static str> {
    let mut close = Vec::new();
    let mut style: Vec<String> = Vec::new();
    if let Some(font) = &run.font {
        // S-W4: the name with `;`, `"`, `,`, `<` and `>` left out, and no quotes. `'` and `\` are left out too: with no quotes around the name, an apostrophe opens a CSS string
        // and a backslash escapes what follows it, and either takes the size and the colour with it.
        let name: String =
            font.chars().filter(|c| !matches!(c, ';' | '"' | '\'' | '\\' | ',' | '<' | '>') && !c.is_control() && keep_char(*c)).collect();
        if !name.trim().is_empty() {
            let mut escaped = String::new();
            name.chars().for_each(|c| escape_html(&mut escaped, c));
            style.push(format!("font-family:{escaped}"));
        }
    }
    if run.zero_size {
        style.push("font-size:0px".to_owned());
    } else if let Some(size) = run.size_px
        && size.is_finite()
        && size > 0.0
    {
        style.push(format!("font-size:{}px", size_number(size)));
    }
    if let Some(colour) = &run.colour
        && is_written_colour(colour)
    {
        style.push(format!("color:{colour}"));
    }
    if !style.is_empty() {
        out.push_str("<span style=\"");
        out.push_str(&style.join(";"));
        out.push_str("\">");
        close.push("span");
    }
    let script = match run.script {
        Script::Normal => None,
        Script::Sub => Some("sub"),
        Script::Super => Some("sup"),
    };
    let flags = [(run.bold, "b"), (run.italic, "i"), (run.underline, "u"), (run.strike, "s")];
    for tag in flags.into_iter().filter_map(|(on, tag)| on.then_some(tag)).chain(script) {
        out.push('<');
        out.push_str(tag);
        out.push('>');
        close.push(tag);
    }
    close
}

/// Whether `colour` is one that may be written into a `style`: `#RRGGBB`, or `rgba()` of three numbers and an opacity of digits and a point.
fn is_written_colour(colour: &str) -> bool {
    if let Some(hex) = colour.strip_prefix('#') {
        return hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit());
    }
    colour.strip_prefix("rgba(").and_then(|rest| rest.strip_suffix(')')).is_some_and(|parts| {
        parts.split(',').count() == 4 && parts.split(',').all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit() || b == b'.'))
    })
}

/// `c` as HTML text.
fn escape_html(out: &mut String, c: char) {
    match c {
        '&' => out.push_str("&amp;"),
        '<' => out.push_str("&lt;"),
        '>' => out.push_str("&gt;"),
        c => out.push(c),
    }
}

/// A plain label's text with `%` doubled and each placeholder kept, for a label with placeholders on:
/// `parts` are text (`Ok`) or a placeholder name (`Err`), joined as `%name%`.
pub fn placeholder_text(parts: &[Result<String, String>]) -> String {
    let mut out = String::new();
    for part in parts {
        match part {
            Ok(text) => out.push_str(&text.replace('%', "%%")),
            Err(name) => {
                out.push('%');
                out.push_str(name);
                out.push('%');
            }
        }
    }
    out
}
