//! A topic written as Help Markdown again, as the answer of a program's request and the help file of the browser carry it.

use std::fmt::Write as _;

use crate::header::Header;
use crate::md::{Block, CodeLang, List, Text, Topic};

/// A topic as a file has it, its header and its blocks. `english` is the English topic when `topic` is a translation of it: its title and keywords go into the header
/// as `english_title` and `english_keywords`, which only the browser's help file has.
pub fn write_topic(topic: &Topic, english: Option<&Topic>) -> String {
    let mut out = write_header(&topic.header, english.map(|t| &t.header));
    out.push_str(&write_markdown(topic));
    out
}

/// The header of a topic between its two lines of dashes.
fn write_header(header: &Header, english: Option<&Header>) -> String {
    let mut out = String::from("---\n");
    let mut key = |name: &str, value: &str| {
        if !value.is_empty() {
            let _ = writeln!(out, "{name}: {}", line(value));
        }
    };
    key("id", &header.id);
    key("title", &header.title);
    key("summary", &header.summary);
    key("keywords", &header.keywords.join(", "));
    if let Some(english) = english {
        key("english_title", &english.title);
        key("english_keywords", &english.keywords.join(", "));
    }
    let aliases: Vec<String> =
        header.aliases.iter().map(|a| a.path.as_ref().map_or_else(|| a.id.clone(), |path| format!("{}={path}", a.id))).collect();
    key("aliases", &aliases.join(", "));
    key("unlisted", if header.unlisted { "yes" } else { "" });
    let site = &header.site;
    key("site", if site.publish { "yes" } else { "no" });
    for (name, value) in
        [("path", &site.path), ("description", &site.description), ("seo_title", &site.seo_title), ("picture", &site.picture), ("h1", &site.h1)]
    {
        key(name, value.as_deref().unwrap_or_default());
    }
    out.push_str("---\n");
    out
}

/// The blocks of a topic as Help Markdown, one block after another with a blank line between. A text may hold a line break (a catalog's `\n`), which is a space here.
pub fn write_markdown(topic: &Topic) -> String {
    let blocks: Vec<String> = topic.doc.blocks.iter().map(write_block).collect();
    let mut out = blocks.join("\n\n");
    out.push('\n');
    out
}

/// One block as Help Markdown.
fn write_block(block: &Block) -> String {
    match block {
        Block::Heading { level, text, anchor } => format!("{} {} {{#{anchor}}}", if *level == 3 { "###" } else { "##" }, line(&text.source)),
        Block::Para(text) => line(&text.source),
        Block::Note(text) => format!("> {}", line(&text.source)),
        Block::List(list) => {
            let mut lines = Vec::new();
            write_list(list, "", &mut lines);
            lines.join("\n")
        }
        Block::Code { lang, text } => write_code(*lang, text),
        Block::Table { header, rows } => write_table(header, rows),
        Block::Picture { alt, name, .. } => format!("![{}](site:{name})", escape_alt(&line(alt))),
        Block::Shapes { stencil, alt, .. } => format!("![{}](stencil:{stencil})", escape_alt(&line(alt))),
    }
}

/// A code block with its fences.
fn write_code(lang: CodeLang, text: &str) -> String {
    let word = match lang {
        CodeLang::Text => "text",
        CodeLang::Sh => "sh",
        CodeLang::Json => "json",
    };
    format!("```{word}\n{text}\n```")
}

/// A table: the header row, the separator and the rows.
fn write_table(header: &[Text], rows: &[Vec<Text>]) -> String {
    let row = |cells: Vec<String>| format!("|{}|", cells.join("|"));
    let cells = |texts: &[Text]| texts.iter().map(|t| format!(" {} ", line(&t.source).replace('|', "\\|"))).collect::<Vec<_>>();
    let mut lines = vec![row(cells(header)), row(header.iter().map(|_| "---".to_owned()).collect())];
    lines.extend(rows.iter().map(|r| row(cells(r))));
    lines.join("\n")
}

/// The items of a list, and of the list nested in each (two levels).
fn write_list(list: &List, indent: &str, lines: &mut Vec<String>) {
    for (i, item) in list.items.iter().enumerate() {
        let marker = if list.ordered { format!("{}.", i + 1) } else { "-".to_owned() };
        lines.push(format!("{indent}{marker} {}", line(&item.text.source)));
        if let Some(sub) = &item.sub {
            write_list(sub, "  ", lines);
        }
    }
}

/// A text on one line.
fn line(text: &str) -> String {
    text.replace('\n', " ")
}

/// The alt text of a picture as Help Markdown writes it.
fn escape_alt(alt: &str) -> String {
    alt.replace('\\', "\\\\").replace('[', "\\[").replace(']', "\\]")
}
