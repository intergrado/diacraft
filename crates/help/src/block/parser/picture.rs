//! The picture line of the block parser: `![alt](site:name)`, a picture of the website, and `![alt](stencil:id)`, the shapes of a built-in stencil.

use crate::Code;
use crate::inline::{valid_id, valid_stencil};
use crate::md::Block;

use super::Parser;

impl Parser<'_> {
    /// The picture on the line `line`: it stands alone, has alt text and names a picture of the website or a stencil.
    pub(super) fn picture(&mut self, ln: usize, line: &str) {
        self.pos += 1;
        let Some((alt_raw, target, trailing)) = split_picture(line) else {
            self.report(ln, Code::PictureSyntax, line);
            return;
        };
        if trailing {
            self.report(ln, Code::PictureAlone, "");
        }
        let (stencil, name) = if let Some(id) = target.strip_prefix("stencil:") {
            if !valid_stencil(id) {
                self.report(ln, Code::TargetId, target);
                return;
            }
            (true, id)
        } else {
            let Some(name) = target.strip_prefix("site:") else {
                self.report(ln, Code::PictureSyntax, target);
                return;
            };
            if !valid_id(name) {
                self.report(ln, Code::PictureName, name);
                return;
            }
            (false, name)
        };
        let alt = unescape_plain(alt_raw);
        if alt.trim().is_empty() {
            self.report(ln, Code::PictureAlt, "");
            return;
        }
        let (alt, name) = (alt.trim().to_owned(), name.to_owned());
        let block = if stencil { Block::Shapes { stencil: name, alt, line: ln } } else { Block::Picture { alt, name, line: ln } };
        self.push(ln, block);
    }
}

/// The alt text, the target and whether text follows, of `![alt](target)`; `None` when the line is not of that form.
fn split_picture(line: &str) -> Option<(&str, &str, bool)> {
    let body = line.strip_prefix("![")?;
    let mut end = None;
    let mut chars = body.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            ']' => {
                end = Some(i);
                break;
            }
            _ => {}
        }
    }
    let end = end?;
    let alt = body.get(..end)?;
    let after = body.get(end + 1..)?.strip_prefix('(')?;
    let close = after.find(')')?;
    Some((alt, after.get(..close)?, !after.get(close + 1..)?.trim().is_empty()))
}

/// Text with the escapes of Help Markdown read and nothing else: the alt text of a picture.
fn unescape_plain(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, chars.peek()) {
            ('\\', Some(&e)) if matches!(e, '*' | '[' | ']' | '(' | ')' | '`' | '|' | '\\') => {
                out.push(e);
                chars.next();
            }
            _ => out.push(c),
        }
    }
    out
}
