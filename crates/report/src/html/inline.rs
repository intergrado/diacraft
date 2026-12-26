//! Writes runs of text as inline HTML.

use super::out::Out;
use crate::error::Error;
use crate::link::{Link, Target};
use crate::run::{Run, Style};

/// Writes `runs`: those beside each other with one link are one `<a>`, and with `breaks` a line feed is a line break.
pub(super) fn runs(out: &mut Out<'_>, runs: &[Run], breaks: bool) -> Result<(), Error> {
    for group in runs.chunk_by(|a, b| a.link == b.link) {
        if group.iter().all(|run| run.text.is_empty()) {
            continue;
        }
        let link = group.first().and_then(|run| run.link.as_ref());
        if let Some(link) = link {
            anchor_start(out, link)?;
        }
        for run in group.iter().filter(|run| !run.text.is_empty()) {
            styled(out, &run.text, run.style, breaks)?;
        }
        if link.is_some() {
            out.push("</a>")?;
        }
    }
    Ok(())
}

/// Writes `text` escaped, a line feed as a line break.
pub(super) fn lines(out: &mut Out<'_>, text: &str) -> Result<(), Error> {
    for (at, line) in text.split('\n').enumerate() {
        if at > 0 {
            out.push("<br>")?;
        }
        out.escaped(line)?;
    }
    Ok(())
}

fn anchor_start(out: &mut Out<'_>, link: &Link) -> Result<(), Error> {
    out.push("<a href=\"")?;
    match link.target() {
        Target::Address(address) => out.escaped(address)?,
        Target::Anchor(anchor) => {
            out.push("#")?;
            out.push(anchor.as_str())?;
        }
    }
    out.push("\" rel=\"noopener noreferrer\">")
}

fn styled(out: &mut Out<'_>, text: &str, style: Style, breaks: bool) -> Result<(), Error> {
    let marks =
        [(style.bold, "<strong>", "</strong>"), (style.italic, "<em>", "</em>"), (style.strike, "<s>", "</s>"), (style.code, "<code>", "</code>")];
    for (_, open, _) in marks.iter().filter(|mark| mark.0) {
        out.push(open)?;
    }
    if breaks {
        lines(out, text)?
    } else {
        out.escaped(text)?
    }
    for (_, _, close) in marks.iter().rev().filter(|mark| mark.0) {
        out.push(close)?;
    }
    Ok(())
}
