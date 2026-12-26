//! The whole web page: its head, title, facts, contents and main.

use super::blocks::Writer;
use super::escape::{CONTENT_POLICY, lang_attr};
use super::lists::Lists;
use super::out::Out;
use super::{Headings, Options, Pictures, inline};
use crate::error::Error;
use crate::outline::Outline;
use crate::report::Report;

/// The rules of the page: neutral ones, with no font to fetch.
const STYLE: &str = "\
body{font-family:system-ui,sans-serif;margin:0 auto;max-width:60rem;padding:1rem 1.25rem;line-height:1.5;color:#1b1b1b;background:#fff}\
h1{font-size:1.8rem;margin:.25rem 0 .5rem}\
h2{font-size:1.45rem;margin:2rem 0 .5rem}\
h3{font-size:1.2rem;margin:1.5rem 0 .5rem}\
h4,h5,h6{font-size:1rem;margin:1.25rem 0 .5rem}\
a{color:#0b57d0}\
.subtitle{margin-top:0;color:#4a4a4a}\
nav ul{list-style:none;padding-left:1.25rem}\
table{border-collapse:collapse;width:100%;margin:.75rem 0}\
table.facts{width:auto}\
th,td{border:1px solid #c8c8c8;padding:.25rem .5rem;text-align:left;vertical-align:top}\
th{background:#f1f1f1}\
blockquote{margin:.75rem 0;padding-left:1rem;border-left:4px solid #c8c8c8;color:#4a4a4a}\
pre{background:#f1f1f1;padding:.5rem .75rem;white-space:pre-wrap}\
code{font-family:ui-monospace,monospace}\
figure{margin:1rem 0}\
figure svg,figure img{max-width:100%;height:auto}\
figcaption{color:#4a4a4a;font-size:.9rem}\
@media print{body{max-width:none}section{break-before:page}h2,h3,h4,h5,h6{break-after:avoid}thead{display:table-header-group}tr,figure{break-inside:avoid}.wide{page:wide}}\
@page wide{size:landscape}";

/// The report as one web page.
pub(super) fn write(report: &Report, pictures: &mut dyn Pictures, options: &Options<'_>) -> Result<Vec<u8>, Error> {
    let mut text = String::new();
    let mut out = Out::new(&mut text, options.max_bytes);
    let outline = Outline::of(report);
    head(&mut out, report)?;
    front(&mut out, report)?;
    contents(&mut out, report, &outline)?;
    body(Writer::new(out, Headings::Kept, Some(pictures), Some(options)), report, &outline)?;
    Ok(text.into_bytes())
}

fn head(out: &mut Out<'_>, report: &Report) -> Result<(), Error> {
    out.push("<!DOCTYPE html>\n")?;
    match lang_attr(report.lang.as_deref()) {
        Some(tag) => {
            out.push("<html lang=\"")?;
            out.escaped(tag)?;
            out.push("\">\n")?;
        }
        None => out.push("<html>\n")?,
    }
    out.push("<head>\n<meta charset=\"utf-8\">\n")?;
    // The policy holds no character an attribute needs escaped: its quotes are single ones.
    out.push("<meta http-equiv=\"Content-Security-Policy\" content=\"")?;
    out.push(CONTENT_POLICY)?;
    out.push("\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>")?;
    out.escaped(&report.title)?;
    out.push("</title>\n<style>")?;
    out.push(STYLE)?;
    out.push("</style>\n</head>\n<body>\n")
}

/// The title, the subtitle and the facts.
fn front(out: &mut Out<'_>, report: &Report) -> Result<(), Error> {
    out.push("<h1>")?;
    out.escaped(&report.title)?;
    out.push("</h1>\n")?;
    if !report.subtitle.is_empty() {
        out.push("<p class=\"subtitle\">")?;
        out.escaped(&report.subtitle)?;
        out.push("</p>\n")?;
    }
    if report.facts.is_empty() {
        return Ok(());
    }
    out.push("<table class=\"facts\">\n<tbody>\n")?;
    for (name, value) in &report.facts {
        out.push("<tr><th scope=\"row\">")?;
        inline::lines(out, name)?;
        out.push("</th><td>")?;
        inline::lines(out, value)?;
        out.push("</td></tr>\n")?;
    }
    out.push("</tbody>\n</table>\n")
}

/// The table of contents: the listed headings with their numbers, nested by level. None when there is no listed heading, and none for a report that asks for none.
fn contents(out: &mut Out<'_>, report: &Report, outline: &Outline) -> Result<(), Error> {
    if report.without_contents || outline.entries().is_empty() {
        return Ok(());
    }
    out.push("<nav>\n")?;
    if !report.contents_title.is_empty() {
        out.push("<h2>")?;
        out.escaped(&report.contents_title)?;
        out.push("</h2>\n")?;
    }
    let mut lists = Lists::default();
    for entry in outline.entries() {
        lists.item(out, entry.level.saturating_sub(1), None)?;
        out.push("<a href=\"#")?;
        out.push(entry.anchor.as_str())?;
        out.push("\">")?;
        out.push(&entry.number)?;
        out.push(" ")?;
        out.escaped(&entry.text)?;
        out.push("</a>")?;
    }
    lists.close(out)?;
    out.push("</nav>\n")
}

/// The blocks, a section for each listed heading of level 1, and the end of the page.
fn body(mut writer: Writer<'_, '_>, report: &Report, outline: &Outline) -> Result<(), Error> {
    writer.out.push("<main>\n")?;
    let mut entries = outline.entries().iter().peekable();
    let mut in_section = false;
    for (at, block) in report.blocks().iter().enumerate() {
        let entry = entries.next_if(|entry| entry.block == at);
        if entry.is_some_and(|entry| entry.level == 1) {
            writer.end_lists()?;
            if in_section {
                writer.out.push("</section>\n")?;
            }
            writer.out.push("<section>\n")?;
            in_section = true;
        }
        writer.block(block, entry)?;
    }
    writer.end_lists()?;
    if in_section {
        writer.out.push("</section>\n")?;
    }
    writer.out.push("</main>\n</body>\n</html>\n")
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/report/src/html/page/tests.rs"]
mod tests;
