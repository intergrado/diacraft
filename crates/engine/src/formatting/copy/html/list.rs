//! The list a run of bulleted paragraphs makes: a `ul` of `li`, so that the other program shows its own mark and goes on with the list.

use super::super::mark::Mark;
use super::super::para::Para;
use super::super::units::points;
use super::{Out, face_style, style};

/// The indent of a list item whose paragraph has none: the quarter inch a bullet gives one, so that the mark stays on the page.
const LEAST_INDENT: f64 = 0.25;

/// The list that is open, if one is.
#[derive(Default)]
pub(super) struct OpenList {
    /// What its items have in common: an item with another kind begins a list of its own.
    kind: Option<Kind>,
}

/// What the items of one list have in common: the `list-style-type`, whether they read right to left, the size of their mark, the number of their bullet and its sign.
type Kind = (String, bool, Option<(i64, bool)>, u8, String);

impl OpenList {
    /// Ends the open list, if one is.
    pub(super) fn close(&mut self, out: &mut Out) -> Option<()> {
        if self.kind.take().is_some() {
            out.push("</ul>")?;
        }
        Some(())
    }

    /// Begins the item of `paragraph`, marked as `mark`, with the list around it where a new one is due.
    pub(super) fn item(&mut self, out: &mut Out, mark: &Mark, paragraph: &Para, default_tab: f64, kept: bool) -> Option<()> {
        let (bullet, sign) = mark.bullet();
        let kind = (mark.css_type(), paragraph.rtl, mark.own_size(), bullet, sign.to_owned());
        let direction = if paragraph.rtl { " dir=\"rtl\"" } else { "" };
        if self.kind.as_ref() != Some(&kind) {
            self.close(out)?;
            let start = if paragraph.rtl { "right" } else { "left" };
            out.push(&format!("<ul{direction}{} style=\"margin:0;padding-{start}:0;list-style-type:{}\">", attributes(mark), kind.0))?;
            self.kind = Some(kind);
        }
        let start = if paragraph.indent_start > 0.0 { paragraph.indent_start } else { LEAST_INDENT };
        let (left, right) = if paragraph.rtl { (paragraph.indent_end, start) } else { (start, paragraph.indent_end) };
        let mut declarations = format!("margin:{}", style::margin(paragraph.before, right, paragraph.after, left));
        style::add_lines(&mut declarations, paragraph, default_tab, None);
        if kept {
            declarations.push_str(";white-space:pre-wrap");
        }
        // The mark takes the face, size and colour of the item, and the runs inside say their own. CSS has no word for where the mark of an item of DiaCraft's
        // hangs, so the first line's indent goes beside it for a paste to read.
        let first = points(paragraph.indent_first);
        let hang = if first == 0.0 { String::new() } else { format!(" data-diacraft-first=\"{first}\"") };
        out.push(&format!("<li{direction}{hang} style=\"{declarations};{}\">", face_style(&mark.font, mark.size, mark.color)))
    }
}

/// DiaCraft's own mark of the list, attributes that no other reader knows: with them a paste reads the bullet back.
fn attributes(mark: &Mark) -> String {
    let (bullet, sign) = mark.bullet();
    let mut attributes = format!(" data-diacraft-list=\"{bullet}\"");
    match mark.own_size() {
        Some((size, true)) => attributes.push_str(&format!(" data-diacraft-size=\"points:{size}\"")),
        Some((size, false)) => attributes.push_str(&format!(" data-diacraft-size=\"percent:{size}\"")),
        None => {}
    }
    if !sign.is_empty() {
        let escaped: String = sign.chars().map(|c| format!("&#{};", u32::from(c))).collect();
        attributes.push_str(&format!(" data-diacraft-sign=\"{escaped}\""));
    }
    attributes
}
