//! The inside of one page of the help: its head, its sections, the lists beside them, and the page as a whole.

use std::fmt::Write as _;

use diacraft_help::{Block, Span, Text, Topic, md};

use super::frame::Frame;
use super::{Kind, MARK, MAX_TITLE, NUMBERS, Pictures, SUFFIX, Source, TABLE_NAMES, Tree, phrases};
use crate::pages::help::site_html::{Context, attribute, escape, words};

/// The line of a page of a language whose English changed since its translation, and the context of its row in the shared catalog, which the site's own tool
/// says too.
const BEHIND: &str = "The English page has changed since this translation.";
const BEHIND_CONTEXT: &str = "site";

/// The body of a topic: what comes before its first section, and its sections (each a heading of level 2 and what follows).
pub(super) struct Body<'a> {
    lead: Option<&'a Text>,
    before: &'a [Block],
    pub(super) sections: Vec<Section<'a>>,
}

pub(super) struct Section<'a> {
    heading: &'a Text,
    anchor: &'a str,
    pub(super) blocks: &'a [Block],
}

/// One stop of a list of places: where it goes, its name and its words.
struct Stop {
    href: String,
    name: String,
    text: String,
}

pub(super) fn body(topic: &Topic) -> Body<'_> {
    let blocks = topic.doc.blocks.as_slice();
    let lead = match blocks.first() {
        Some(Block::Para(text)) => Some(text),
        _ => None,
    };
    let starts: Vec<usize> = blocks.iter().enumerate().filter(|(_, b)| matches!(b, Block::Heading { level: 2, .. })).map(|(n, _)| n).collect();
    let first = starts.first().copied().unwrap_or(blocks.len());
    let before = blocks.get(usize::from(lead.is_some())..first).unwrap_or_default();
    let mut sections = Vec::new();
    for (n, &at) in starts.iter().enumerate() {
        let end = starts.get(n + 1).copied().unwrap_or(blocks.len());
        if let Some(Block::Heading { text, anchor, .. }) = blocks.get(at) {
            sections.push(Section { heading: text, anchor, blocks: blocks.get(at + 1..end).unwrap_or_default() });
        }
    }
    Body { lead, before, sections }
}

/// The whole page of `source`, before the site's finishing. `lang` is the tag of a page of a language, and `behind` whether it shows some English that changed
/// since its translation.
pub(super) fn render(
    source: &Source,
    tree: &Tree<'_>,
    cx: &Context<'_>,
    frame: &Frame,
    pictures: &Pictures,
    lang: Option<&str>,
    behind: bool,
) -> Result<String, String> {
    let header = &source.topic.header;
    let title = format!("{}{SUFFIX}", header.site.seo_title.as_deref().unwrap_or(&header.title));
    let length = title.chars().count();
    if length > MAX_TITLE {
        return Err(format!(
            "the page's title is {length} characters with `{SUFFIX}`, and a result shows {MAX_TITLE} characters: shorten `seo_title`"
        ));
    }
    let description = header.site.description.as_deref().unwrap_or_default();
    let mut preloads = pictures.preload("besley-roman")?;
    if source.kind == Kind::Guides {
        preloads.push_str(&pictures.preload("besley-italic")?);
        preloads.push_str(&pictures.preload("martian-mono")?);
    }
    let root = lang.map_or_else(|| "lang=\"en\"".to_owned(), |tag| format!("lang=\"{tag}\" dir=\"ltr\""));
    let mut out = format!("<!DOCTYPE html>\n<html {root} {MARK}>\n<head>\n{}</head>\n<body>\n", frame.head(&title, description, &preloads));
    out.push_str(&frame.opening);
    out.push_str(&frame.masthead);
    out.push_str("  <main id=\"main\">\n");
    if behind {
        let notice = escape(cx.words.row(BEHIND_CONTEXT, BEHIND));
        let _ = writeln!(out, "    <p class=\"translation-behind\">{notice}</p>");
    }
    out.push_str(&main_of(source, tree, cx)?);
    out.push_str(&frame.closing);
    out.push_str("  </main>\n");
    out.push_str(&frame.footer);
    out.push_str("</body>\n</html>\n");
    Ok(out)
}

/// The stops of a section of an index: a list whose every item is a link followed by words.
fn stops(section: &Section<'_>, cx: &Context<'_>) -> Result<Vec<Stop>, String> {
    let wrong = || format!("the section `{}` of an index is one list, each item a link and then words about it", section.anchor);
    let [Block::List(list)] = section.blocks else { return Err(wrong()) };
    list.items
        .iter()
        .map(|item| {
            let (first, rest) = item.text.spans.split_first().ok_or_else(wrong)?;
            let Span::Link { target, text } = first else { return Err(wrong()) };
            // The link's address as the same words would read it, from the markup of an empty link.
            let linked = cx.inlines(&[Span::Link { target: target.clone(), text: Vec::new() }]);
            let href = linked.split("href=\"").nth(1).and_then(|s| s.split('"').next()).ok_or_else(wrong)?.to_owned();
            Ok(Stop { href, name: cx.inlines(text), text: cx.inlines(rest).trim().to_owned() })
        })
        .collect()
}

/// A section of stops: the route of the guides, or a list of places.
fn route(out: &mut String, id: &str, heading: &str, nav: &str, stops: &[Stop], first: &str, read: &str) {
    let _ = writeln!(out, "    <section class=\"wrap lost-way\" aria-labelledby=\"{}\">", attribute(id));
    let _ = writeln!(out, "      <h2 id=\"{}\">{heading}</h2>", attribute(id));
    let count = if stops.len() == 5 { String::new() } else { format!(" route-{}", stops.len()) };
    let _ = writeln!(out, "      <nav class=\"route{count}\" aria-label=\"{}\">", attribute(nav));
    for (n, stop) in stops.iter().enumerate() {
        let go = if n == 0 { first } else { read };
        let _ = writeln!(
            out,
            "          <a class=\"stop\" href=\"{}\"><span class=\"stop-name\">{}</span><span class=\"stop-text\">{}</span><span class=\"stop-go\">{go} <span class=\"arrow\" aria-hidden=\"true\"></span></span></a>",
            stop.href, stop.name, stop.text
        );
    }
    let _ = writeln!(out, "      </nav>");
    let _ = writeln!(out, "    </section>");
}

/// The head of a page: where it is, its heading, its lead, and for a guide the route of the guides.
fn page_head(out: &mut String, crumb: &str, h1: &str, lead: Option<&str>, route: &str) {
    let _ = writeln!(out, "    <header class=\"page-head\">");
    let _ = writeln!(out, "      <div class=\"wrap page-head-inner\">");
    let _ = writeln!(out, "        <div class=\"page-title\">");
    let _ = writeln!(out, "          <p class=\"label label-wire crumb\">{crumb}</p>");
    let _ = writeln!(out, "          <h1>{h1}</h1>");
    if let Some(lead) = lead {
        let _ = writeln!(out, "          <p class=\"lead\">{lead}</p>");
    }
    let _ = writeln!(out, "        </div>");
    out.push_str(route);
    let _ = writeln!(out, "      </div>");
    let _ = writeln!(out, "    </header>");
}

fn crumb(href: &str, name: &str, here: &str) -> String {
    format!("<a href=\"{href}\">{name}</a><i aria-hidden=\"true\">/</i><span>{here}</span>")
}

/// A title with its last word kept with the arrow that follows it.
fn arrowed(title: &str) -> String {
    let arrow = "<span class=\"arrow\" aria-hidden=\"true\"></span>";
    match title.rsplit_once(' ') {
        Some((head, last)) => format!("{} <span class=\"nowrap\">{} {arrow}</span>", escape(head), escape(last)),
        None => format!("<span class=\"nowrap\">{} {arrow}</span>", escape(title)),
    }
}

/// The heading of a page: `h1` of the header with its emphasis, else the title.
fn h1(topic: &Topic, cx: &Context<'_>) -> Result<String, String> {
    let Some(source) = &topic.header.site.h1 else { return Ok(escape(&topic.header.title)) };
    let mut problems = Vec::new();
    let spans = md::parse_inlines(source, 0, &mut problems);
    let plain = spans.iter().all(|s| match s {
        Span::Text(_) => true,
        Span::Em(inner) => inner.iter().all(|s| matches!(s, Span::Text(_))),
        _ => false,
    });
    if !problems.is_empty() || !plain {
        return Err("`h1` holds words and `*emphasis*` only".to_owned());
    }
    Ok(cx.inlines(&spans))
}

/// The inside of `<main>` for a page, before its closing section.
fn main_of(source: &Source, tree: &Tree<'_>, cx: &Context<'_>) -> Result<String, String> {
    let topic = &source.topic;
    let parts = body(topic);
    let lead = parts.lead.map(|t| cx.inlines(&t.spans));
    let heading = h1(topic, cx)?;
    let mut out = String::new();
    match source.kind {
        Kind::Guides => {
            page_head(&mut out, &crumb("/", "DiaCraft", &said(cx, phrases::GUIDES)), &heading, lead.as_deref(), "");
            let read = said(cx, phrases::READ);
            for (n, section) in parts.sections.iter().enumerate() {
                let heading = cx.inlines(&section.heading.spans);
                let label = if n == 0 { cx.words.phrase(phrases::DRAWING_GUIDES).to_owned() } else { words(&section.heading.spans) };
                let first = if n == 0 { said(cx, phrases::START_HERE) } else { read.clone() };
                route(&mut out, section.anchor, &heading, &label, &stops(section, cx)?, &first, &read);
            }
        }
        Kind::Home => home(&mut out, source, tree, cx, &parts, &heading, lead.as_deref())?,
        Kind::Guide | Kind::Topic => article(&mut out, source, tree, cx, &parts, &heading, lead.as_deref())?,
    }
    Ok(out)
}

/// The help home: its words, then each section of the help with the published topics it lists, and the sections beside them as the page's contents.
fn home(
    out: &mut String,
    source: &Source,
    tree: &Tree<'_>,
    cx: &Context<'_>,
    parts: &Body<'_>,
    heading: &str,
    lead: Option<&str>,
) -> Result<(), String> {
    page_head(out, &crumb("/", "DiaCraft", &said(cx, phrases::HELP)), heading, lead, "");
    let listed: Vec<_> = tree
        .sections
        .sections()
        .iter()
        .map(|s| (md::slug(&s.title), s.title.as_str(), s.topics.iter().filter_map(|id| tree.sources.get(id)).collect::<Vec<_>>()))
        .filter(|(.., topics)| !topics.is_empty())
        .collect();
    out.push_str("    <div class=\"wrap doc\">\n      <article class=\"prose\">\n");
    if !parts.before.is_empty() {
        before(out, cx, parts.before, &source.topic.header.title)?;
    }
    for (anchor, title, topics) in &listed {
        let _ =
            writeln!(out, "        <section id=\"{}\">\n          <h2>{}</h2>\n          <ul>", attribute(anchor), escape(cx.words.window(title)));
        for topic in topics {
            let header = &topic.topic.header;
            let _ = writeln!(out, "            <li><a href=\"{}\">{}</a>: {}</li>", topic.address, escape(&header.title), escape(&header.summary));
        }
        out.push_str("          </ul>\n        </section>\n");
    }
    out.push_str("      </article>\n");
    contents(out, cx, listed.iter().map(|(anchor, title, _)| (anchor.as_str(), escape(cx.words.window(title)))));
    out.push_str("    </div>\n");
    Ok(())
}

/// The blocks before a page's first section. They are no section: the numbers of the sections are those of the list beside them.
fn before(out: &mut String, cx: &Context<'_>, blocks: &[Block], label: &str) -> Result<(), String> {
    out.push_str("        <div class=\"intro\">\n");
    cx.blocks(blocks, "          ", label, out)?;
    out.push_str("        </div>\n");
    Ok(())
}

/// The list of a page's sections beside them: each its anchor and its heading, already markup.
fn contents<'a>(out: &mut String, cx: &Context<'_>, sections: impl Iterator<Item = (&'a str, String)>) {
    let items: String =
        sections.map(|(anchor, heading)| format!("            <li><a href=\"#{}\"><span>{heading}</span></a></li>\n", attribute(anchor))).collect();
    if !items.is_empty() {
        let on_this_page = cx.words.phrase(phrases::ON_THIS_PAGE);
        let _ = writeln!(
            out,
            "      <aside class=\"rail\">\n        <nav class=\"toc\" aria-label=\"{}\">\n          <p class=\"label\">{}</p>\n          <ol>",
            attribute(on_this_page),
            escape(on_this_page)
        );
        out.push_str(&items);
        out.push_str("          </ol>\n        </nav>\n      </aside>\n");
    }
}

/// A guide or a help topic: its head, its sections with their contents beside them, and for a guide the next one.
fn article(
    out: &mut String,
    source: &Source,
    tree: &Tree<'_>,
    cx: &Context<'_>,
    parts: &Body<'_>,
    heading: &str,
    lead: Option<&str>,
) -> Result<(), String> {
    let topic = &source.topic;
    let id = topic.header.id.as_str();
    let place = tree.guides.iter().position(|g| g == id);
    let count = tree.guides.len();
    match (source.kind, place) {
        (Kind::Guide, Some(n)) => {
            let label = attribute(cx.words.phrase(phrases::DRAWING_GUIDES));
            let mut nav = format!("        <nav class=\"head-route\" aria-label=\"{label}\">\n          <ol>\n");
            for guide in tree.guides.iter().filter_map(|g| tree.sources.get(g)) {
                let current = if guide.topic.header.id == id { " aria-current=\"page\"" } else { "" };
                let _ = writeln!(
                    nav,
                    "            <li><a href=\"{}\"{current}><span>{}</span></a></li>",
                    guide.address,
                    escape(&guide.topic.header.title)
                );
            }
            nav.push_str("          </ol>\n        </nav>\n");
            let place = escape(&numbered(cx.words.phrase(phrases::PLACE), n + 1, count));
            page_head(out, &crumb("/guides/", &said(cx, phrases::GUIDES), &place), heading, lead, &nav);
        }
        _ => {
            let section =
                tree.sections.sections().iter().find(|s| s.topics.iter().any(|t| t == id)).map_or(topic.header.title.as_str(), |s| &s.title);
            page_head(out, &crumb("/help/", &said(cx, phrases::HELP), &escape(cx.words.window(section))), heading, lead, "");
        }
    }
    out.push_str("    <div class=\"wrap doc\">\n      <article class=\"prose\">\n");
    if !parts.before.is_empty() {
        before(out, cx, parts.before, &topic.header.title)?;
    }
    for section in &parts.sections {
        let label = TABLE_NAMES
            .iter()
            .find(|(topic, anchor, _)| *topic == id && *anchor == section.anchor)
            .map_or_else(|| words(&section.heading.spans), |(.., name)| cx.words.phrase(name).to_owned());
        let _ = writeln!(out, "        <section id=\"{}\">", attribute(section.anchor));
        let _ = writeln!(out, "          <h2>{}</h2>", cx.inlines(&section.heading.spans));
        cx.blocks(section.blocks, "          ", &label, out)?;
        out.push_str("        </section>\n");
    }
    out.push_str("      </article>\n");
    contents(out, cx, parts.sections.iter().map(|s| (s.anchor, cx.inlines(&s.heading.spans))));
    out.push_str("    </div>\n");
    if let (Kind::Guide, Some(n)) = (source.kind, place) {
        pager(out, tree, cx, n);
    }
    Ok(())
}

/// The next guide after the `n`th one, and the way back to all of them.
fn pager(out: &mut String, tree: &Tree<'_>, cx: &Context<'_>, n: usize) {
    let count = tree.guides.len();
    let (href, label, title) = match tree.guides.get(n + 1).and_then(|g| tree.sources.get(g)) {
        Some(next) => (next.address.clone(), numbered(cx.words.phrase(phrases::NEXT_GUIDE), n + 2, count), next.topic.header.title.clone()),
        None => {
            // A small number is a word in English, and a figure in a language whose words the pages do not know.
            let word = NUMBERS.get(count).filter(|_| cx.words.is_english());
            let all = word.map_or_else(|| count.to_string(), |word| (*word).to_owned());
            let label = cx.words.phrase(phrases::READ_ALL).replace("{all}", &all);
            ("/#download".to_owned(), label, cx.words.phrase(phrases::DOWNLOAD).to_owned())
        }
    };
    let more = attribute(cx.words.phrase(phrases::MORE_GUIDES));
    let _ = writeln!(out, "    <nav class=\"pager\" aria-label=\"{more}\">\n      <div class=\"wrap\">");
    let _ = writeln!(out, "        <a href=\"{href}\"><span class=\"label\">{}</span><b>{}</b></a>", escape(&label), arrowed(&title));
    let overview = said(cx, phrases::OVERVIEW);
    let all = arrowed(cx.words.phrase(phrases::ALL_GUIDES));
    let _ = writeln!(out, "        <a href=\"/guides/\"><span class=\"label\">{overview}</span><b>{all}</b></a>");
    out.push_str("      </div>\n    </nav>\n");
}

/// A phrase of the page's language, as the content of an element.
fn said(cx: &Context<'_>, phrase: &str) -> String {
    escape(cx.words.phrase(phrase))
}

/// A phrase with its places filled.
fn numbered(phrase: &str, n: usize, count: usize) -> String {
    phrase.replace("{n}", &n.to_string()).replace("{count}", &count.to_string())
}
