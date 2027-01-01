//! The blocks and inlines of a topic as the website's HTML, in the classes `site/styles.css` styles.
//!
//! What Help Markdown cannot say is said by the template: a paragraph of emphasis alone after a picture is its caption; a note that starts with `**words**` is a note with
//! that label, and one that starts with `*words*` a quoted request with that label; a code span that is a key (`Esc`, `Ctrl+…`) is a key cap; a code block is a terminal
//! or a settings box by its language; and the accessible name of a table is its section's heading.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use diacraft_help::chord::Platform;
use diacraft_help::{Block, CodeLang, List, Span, Target, Text, Topic, host, sheet};

use super::keys::{Keys, Shown};
use super::site::{Pictures, Wording, phrases};
use crate::generators::stencils::INDEX;
use crate::generators::stencils::names::{self, Named};

/// The longest line of a code block, and the longest code in a sentence, that stays on one line on a narrow screen: a longer one wraps.
const KEEP_COLUMNS: usize = 40;

/// What rendering a topic needs to know of the rest of the tree.
pub struct Context<'a> {
    /// The labels and keys of the window.
    pub keys: &'a Keys,
    /// The address of each published topic's page, by id.
    pub links: &'a BTreeMap<String, String>,
    /// The site's pictures.
    pub pictures: &'a Pictures,
    /// The title and the shapes' names of each stencil a page may show, by id.
    pub(crate) shapes: &'a BTreeMap<String, Named>,
    /// The words the page says beside the topic's, in the page's language.
    pub words: &'a Wording,
}

impl Context<'_> {
    /// `spans` as HTML.
    pub fn inlines(&self, spans: &[Span]) -> String {
        let mut out = String::new();
        for span in spans {
            match span {
                Span::Text(t) => out.push_str(&escape(t)),
                Span::Strong(inner) => {
                    let _ = write!(out, "<strong>{}</strong>", self.inlines(inner));
                }
                Span::Em(inner) => {
                    let _ = write!(out, "<em>{}</em>", self.inlines(inner));
                }
                Span::Code(t) => {
                    let tag = if is_key_cap(t) { "kbd" } else { "code" };
                    let class = if tag == "code" && t.chars().count() > KEEP_COLUMNS { " class=\"code-long\"" } else { "" };
                    let _ = write!(out, "<{tag}{class}>{}</{tag}>", escape(t));
                }
                Span::Link { target, text } => out.push_str(&self.link(target, text)),
            }
        }
        out
    }

    /// A link. A topic with no page, a command, a key and a stencil are words: nothing a browser could run.
    fn link(&self, target: &Target, text: &[Span]) -> String {
        let inner = self.inlines(text);
        match target {
            Target::Topic { id, anchor } => match self.links.get(id) {
                Some(href) => {
                    let place = anchor.as_ref().map(|a| format!("#{a}")).unwrap_or_default();
                    format!("<a href=\"{}{}\">{inner}</a>", attribute(href), attribute(&place))
                }
                None => inner,
            },
            Target::Anchor(anchor) => format!("<a href=\"#{}\">{inner}</a>", attribute(anchor)),
            Target::Control(id) => named(&self.keys.control(id), text, self.words),
            Target::Command(id) => named(&self.keys.command(id), text, self.words),
            Target::Stencil(_) => inner,
            Target::Key(chord) => {
                let (pc, mac) = (chord.display(Platform::Windows), chord.display(Platform::Mac));
                if pc == mac { escape(&pc) } else { escape(&format!("{pc} ({})", self.words.mac_keys(&mac))) }
            }
            Target::Web(url) => web(url, &inner),
        }
    }

    /// The blocks of a section (everything but the headings of level 2, which start one), indented by `pad`. `label` names a table of the section.
    pub fn blocks(&self, blocks: &[Block], pad: &str, label: &str, out: &mut String) -> Result<(), String> {
        let mut at = 0;
        while let Some(block) = blocks.get(at) {
            at += 1;
            match block {
                Block::Heading { level, text, anchor } => {
                    let _ = writeln!(out, "{pad}<h{level} id=\"{}\">{}</h{level}>", attribute(anchor), self.inlines(&text.spans));
                }
                Block::Para(text) => {
                    // A link that opens a stencil whose picture the section has is no words on a page: the page links the web app once.
                    let spans: Vec<Span> = text.spans.iter().filter(|span| !opens_shown(span, blocks)).cloned().collect();
                    let _ = writeln!(out, "{pad}<p>{}</p>", self.inlines(&spans).trim_end());
                }
                Block::List(list) => self.list(list, pad, out),
                Block::Note(text) => self.note(text, pad, out),
                Block::Code { lang, text } => console(*lang, text, self.words, pad, out),
                Block::Table { header, rows } => self.table(header, rows, pad, label, out),
                Block::Shapes { stencil, .. } => self.shapes_of(stencil, pad, out)?,
                Block::Picture { alt, name, .. } => {
                    let caption = match blocks.get(at) {
                        Some(Block::Para(t)) => match t.spans.as_slice() {
                            [Span::Em(inner)] => Some(inner.as_slice()),
                            _ => None,
                        },
                        _ => None,
                    };
                    if caption.is_some() {
                        at += 1;
                    }
                    self.picture(name, alt, caption, pad, out)?;
                }
            }
        }
        Ok(())
    }

    /// The picture of the shapes of `stencil`, and their names in words under it. `cargo xtask stencils --sheets` draws the picture, and
    /// `cargo xtask site --web` puts it at `/shapes/`.
    fn shapes_of(&self, stencil: &str, pad: &str, out: &mut String) -> Result<(), String> {
        let named = self.shapes.get(stencil).filter(|named| !named.names.is_empty());
        let named = named.ok_or_else(|| format!("the stencil index has no shape of the stencil `{stencil}`"))?;
        let count = named.names.len();
        let phrase = if count == 1 { phrases::SHAPE_OF } else { phrases::SHAPES_OF };
        let alt = attribute(&self.words.phrase(phrase).replace("{count}", &count.to_string()).replace("{stencil}", &named.title));
        let (width, height) = sheet::first_size(count);
        let _ = writeln!(
            out,
            "{pad}<p><img class=\"shape-sheet\" src=\"/shapes/{}.png\" alt=\"{alt}\" width=\"{width}\" height=\"{height}\" loading=\"lazy\" /></p>",
            attribute(stencil)
        );
        let names: Vec<String> = named.names.iter().map(|name| escape(name)).collect();
        let _ = writeln!(out, "{pad}<p class=\"shape-names\">{}</p>", names.join(" · "));
        Ok(())
    }

    fn list(&self, list: &List, pad: &str, out: &mut String) {
        let tag = if list.ordered { "ol" } else { "ul" };
        let _ = writeln!(out, "{pad}<{tag}>");
        for item in &list.items {
            let _ = write!(out, "{pad}  <li>{}", self.inlines(&item.text.spans));
            if let Some(sub) = &item.sub {
                out.push('\n');
                self.list(sub, &format!("{pad}    "), out);
                let _ = write!(out, "{pad}  ");
            }
            out.push_str("</li>\n");
        }
        let _ = writeln!(out, "{pad}</{tag}>");
    }

    fn note(&self, text: &Text, pad: &str, out: &mut String) {
        let (open, close, label, rest) = match text.spans.split_first() {
            Some((Span::Strong(label), rest)) => ("<div class=\"note\">", "</div>", Some(label), rest),
            Some((Span::Em(label), rest)) => ("<blockquote class=\"ask\">", "</blockquote>", Some(label), rest),
            _ => ("<div class=\"note\">", "</div>", None, text.spans.as_slice()),
        };
        let _ = writeln!(out, "{pad}{open}");
        if let Some(label) = label {
            let _ = writeln!(out, "{pad}  <p class=\"label\">{}</p>", self.inlines(label));
        }
        let _ = writeln!(out, "{pad}  <p>{}</p>", self.inlines(rest).trim_start());
        let _ = writeln!(out, "{pad}{close}");
    }

    fn table(&self, header: &[Text], rows: &[Vec<Text>], pad: &str, label: &str, out: &mut String) {
        let _ = writeln!(out, "{pad}<div class=\"table-scroll\" tabindex=\"0\" role=\"group\" aria-label=\"{}\">", attribute(label));
        let _ = writeln!(out, "{pad}  <table>");
        let _ = writeln!(out, "{pad}    <thead>");
        let head: String = header.iter().map(|c| format!("<th scope=\"col\">{}</th>", self.inlines(&c.spans))).collect();
        let _ = writeln!(out, "{pad}      <tr>{head}</tr>");
        let _ = writeln!(out, "{pad}    </thead>");
        let _ = writeln!(out, "{pad}    <tbody>");
        for row in rows {
            let cells: String = row
                .iter()
                .enumerate()
                .map(|(n, c)| {
                    if n == 0 { format!("<th scope=\"row\">{}</th>", self.inlines(&c.spans)) } else { format!("<td>{}</td>", self.inlines(&c.spans)) }
                })
                .collect();
            let _ = writeln!(out, "{pad}      <tr>{cells}</tr>");
        }
        let _ = writeln!(out, "{pad}    </tbody>");
        let _ = writeln!(out, "{pad}  </table>");
        let _ = writeln!(out, "{pad}</div>");
    }

    /// The site's picture `name`: with a light and a dark version, a picture that follows the reader's colours (and a closer cut on a narrow screen where there is one);
    /// else a sheet of paper. Its caption is under it.
    fn picture(&self, name: &str, alt: &str, caption: Option<&[Span]>, pad: &str, out: &mut String) -> Result<(), String> {
        let alt = attribute(alt);
        let caption = caption.map(|c| self.inlines(c));
        let light = self.pictures.get(&format!("{name}-light"));
        let dark = self.pictures.get(&format!("{name}-dark"));
        if let (Some(light), Some(dark)) = (light, dark) {
            let _ = writeln!(out, "{pad}<figure class=\"shot\">");
            let _ = writeln!(out, "{pad}  <picture>");
            let narrow_dark = "(max-width: 46rem) and (prefers-color-scheme: dark)";
            for (media, picture) in [
                (narrow_dark, self.pictures.get(&format!("{name}-detail-dark"))),
                ("(max-width: 46rem)", self.pictures.get(&format!("{name}-detail-light"))),
                ("(prefers-color-scheme: dark)", Some(dark)),
            ] {
                if let Some(p) = picture {
                    let _ =
                        writeln!(out, "{pad}    <source media=\"{media}\" srcset=\"{}\" width=\"{}\" height=\"{}\" />", p.address, p.width, p.height);
                }
            }
            let _ = writeln!(
                out,
                "{pad}    <img src=\"{}\" alt=\"{alt}\" width=\"{}\" height=\"{}\" loading=\"lazy\" />",
                light.address, light.width, light.height
            );
            let _ = writeln!(out, "{pad}  </picture>");
        } else if let Some(sheet) = self.pictures.get(name) {
            let _ = writeln!(out, "{pad}<figure class=\"sheet-fig\">");
            let _ = writeln!(
                out,
                "{pad}  <img class=\"sheet-paper\" src=\"{}\" alt=\"{alt}\" width=\"{}\" height=\"{}\" loading=\"lazy\" />",
                sheet.address, sheet.width, sheet.height
            );
        } else {
            return Err(format!("the site has no picture `{name}` (site/assets/hashed/{name}.<hash>.webp, or {name}-light and {name}-dark)"));
        }
        if let Some(caption) = caption {
            let _ = writeln!(out, "{pad}  <figcaption>{caption}</figcaption>");
        }
        let _ = writeln!(out, "{pad}</figure>");
        Ok(())
    }
}

/// `text` as the content of an element.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// `text` as the value of an attribute in double quotes.
pub fn attribute(text: &str) -> String {
    escape(text).replace('"', "&quot;")
}

/// The plain words of `spans`, with no markup.
pub fn words(spans: &[Span]) -> String {
    let mut out = String::new();
    for span in spans {
        match span {
            Span::Text(t) | Span::Code(t) => out.push_str(t),
            Span::Strong(inner) | Span::Em(inner) => out.push_str(&words(inner)),
            Span::Link { text, .. } => out.push_str(&words(text)),
        }
    }
    out
}

/// What the stencil index of the repository `root` says of each stencil's shapes, read only where one of `topics` shows some.
pub(super) fn named_shapes<'a>(root: &Path, mut topics: impl Iterator<Item = &'a Topic>) -> Result<BTreeMap<String, Named>, String> {
    if !topics.any(|topic| topic.doc.blocks.iter().any(|block| matches!(block, Block::Shapes { .. }))) {
        return Ok(BTreeMap::new());
    }
    names::read(&root.join(INDEX)).map_err(|why| format!("help: {why}"))
}

/// Whether `span` is a link to a stencil whose shapes `blocks` show.
fn opens_shown(span: &Span, blocks: &[Block]) -> bool {
    let Span::Link { target: Target::Stencil(id), .. } = span else { return false };
    blocks.iter().any(|block| matches!(block, Block::Shapes { stencil, .. } if stencil == id))
}

/// What a `ctl:` or `cmd:` link reads as: the label the window has (the link's words where it has none), and the keys of both platforms.
fn named(shown: &Shown, text: &[Span], said: &Wording) -> String {
    let label = shown.label.as_deref().map_or_else(|| words(text), |label| said.window(label).to_owned());
    let keys = match (&shown.pc, &shown.mac) {
        (Some(pc), Some(mac)) if pc != mac => format!(" ({})", said.both_keys(pc, mac)),
        (Some(pc), _) => format!(" ({pc})"),
        (None, Some(mac)) => format!(" ({})", said.mac_keys(mac)),
        (None, None) => String::new(),
    };
    escape(&format!("{label}{keys}"))
}

/// A web address: the site's own is a path of it, the web app is `app_url` of the site, and the repository follows `repository`.
fn web(url: &str, inner: &str) -> String {
    let [site, app, repository] = host::WEB_PREFIXES;
    let under = |prefix: &str| url.strip_prefix(prefix).filter(|rest| rest.is_empty() || rest.starts_with(['/', '?', '#']));
    if let Some(rest) = under(site) {
        // One slash at the start: `//host` would be an address of another host.
        let path = format!("/{}", rest.trim_start_matches('/'));
        return format!("<a href=\"{}\">{inner}</a>", attribute(&path));
    }
    if under(app).is_some_and(|rest| rest.is_empty() || rest == "/") {
        return format!("<a data-app=\"\" href=\"\">{inner}</a>");
    }
    if let Some(rest) = under(repository)
        && (rest.is_empty()
            || rest
                .strip_prefix('/')
                .is_some_and(|p| p.split('/').all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"._+-".contains(&b)))))
    {
        return format!("<a data-repo=\"{}\" href=\"{}\">{inner}</a>", attribute(rest), attribute(url));
    }
    format!("<a href=\"{}\">{inner}</a>", attribute(url))
}

/// Whether a code span is a key to press, which the site shows as a key cap.
fn is_key_cap(text: &str) -> bool {
    text == "Esc" || ["Ctrl+", "Shift+", "Alt+"].iter().any(|m| text.starts_with(m))
}

/// A code block: a terminal (`sh`), a client's settings (`json`) or plain text.
fn console(lang: CodeLang, text: &str, said: &Wording, pad: &str, out: &mut String) {
    let lines: Vec<&str> = text.lines().collect();
    let keep = lines.iter().all(|l| l.chars().count() <= KEEP_COLUMNS);
    let caption = match lang {
        CodeLang::Sh => Some(escape(said.phrase(phrases::TERMINAL))),
        CodeLang::Json if text.contains("\"mcpServers\"") || text.trim_start().starts_with("\"args\"") => {
            Some(escape(said.phrase(phrases::CLIENT_SETTINGS)))
        }
        CodeLang::Json => Some("JSON".to_owned()),
        CodeLang::Text => None,
    };
    let body = match lang {
        CodeLang::Sh => terminal(&lines),
        CodeLang::Json => lines.iter().map(|l| json_line(l, !keep)).collect::<Vec<_>>().join("\n"),
        CodeLang::Text => escape(&lines.join("\n")),
    };
    let class = if keep { "term term-keep" } else { "term" };
    let _ = writeln!(out, "{pad}<figure class=\"console\">");
    if let Some(caption) = caption {
        let _ = writeln!(out, "{pad}  <figcaption class=\"console-bar\">{caption}</figcaption>");
    }
    let _ = writeln!(out, "{pad}  <pre class=\"{class}\"><code>{body}</code></pre>");
    let _ = writeln!(out, "{pad}</figure>");
}

/// A shell session: a line that starts with `$ ` is a command (its program in bold, its long options each kept on one line), and the lines between are its output, whose
/// JSON may break after a comma before a quoted word.
fn terminal(lines: &[&str]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut printed: Vec<String> = Vec::new();
    let flush = |printed: &mut Vec<String>, out: &mut Vec<String>| {
        if !printed.is_empty() {
            out.push(format!("<span class=\"out\">{}</span>", printed.join("\n")));
            printed.clear();
        }
    };
    for line in lines {
        if let Some(command) = line.strip_prefix("$ ") {
            flush(&mut printed, &mut out);
            let (program, rest) = command.split_once(' ').unwrap_or((command, ""));
            let mut text = format!("<i>$ </i><b>{}</b>", escape(program));
            for token in rest.split(' ').filter(|_| !rest.is_empty()) {
                text.push(' ');
                if token.starts_with("--") {
                    let _ = write!(text, "<span class=\"nowrap\">{}</span>", escape(token));
                } else {
                    text.push_str(&escape(token));
                }
            }
            out.push(text);
        } else {
            let mut text = escape(line);
            if line.starts_with(['{', '[']) {
                text = text.replace(",\"", ",<wbr />\"");
            }
            printed.push(text);
        }
    }
    flush(&mut printed, &mut out);
    out.join("\n")
}

/// A line of JSON: its keys in bold, and in a block that wraps, each value with a dash or a full stop in it kept on one line.
fn json_line(line: &str, wraps: bool) -> String {
    line.split(' ')
        .map(|token| {
            let shown = match token.strip_suffix(':') {
                Some(key) if key.len() > 1 && key.starts_with('"') && key.ends_with('"') => format!("<b>{}</b>:", escape(key)),
                _ => escape(token),
            };
            if wraps && token.contains(['-', '.']) { format!("<span class=\"nowrap\">{shown}</span>") } else { shown }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
