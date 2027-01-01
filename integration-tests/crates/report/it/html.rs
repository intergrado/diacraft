//! The web page of a report, byte for byte.

use diacraft_report::html::{self, Headings, Options, Pictures};
use diacraft_report::{Align, Anchor, Block, Cell, Column, Link, Picture, Report, Run, Style, Table, TextKind};
use diacraft_testkit_base::base64::base64;

/// An inline drawing for slot 0, a `data:` picture for slot 1, and no picture for any other.
struct Slots;

impl Pictures for Slots {
    fn markup(&mut self, slot: u32, _room: usize) -> Result<String, String> {
        match slot {
            0 => Ok("<svg viewBox=\"0 0 1 1\"></svg>".to_owned()),
            1 => Ok(format!("<img src=\"data:image/png;base64,{}\" alt=\"\">", base64(&[0x89, 0x50, 0x4e]))),
            _ => Err("no such picture".to_owned()),
        }
    }
}

fn run(text: &str, style: Style, link: Option<Link>) -> Run {
    Run { text: text.to_owned(), style, link }
}

fn text(kind: TextKind, content: &str) -> Block {
    Block::Text { kind, runs: vec![Run::plain(content)] }
}

fn listed(level: u8, anchor: Option<Anchor>, content: &str) -> Block {
    text(TextKind::Heading { level, anchor, listed: true }, content)
}

fn cell(content: &str) -> Cell {
    Cell { runs: vec![Run::plain(content)] }
}

/// The blocks of a report with every kind of block.
fn blocks() -> Vec<Block> {
    let bold = Style { bold: true, ..Style::default() };
    let italic = Style { italic: true, ..Style::default() };
    let strike = Style { strike: true, ..Style::default() };
    let code = Style { code: true, ..Style::default() };
    let site = Link::address("https://example.org/?a=1&b=2");
    let rules = Some(Link::anchor(Anchor::new("r", &[3])));
    vec![
        listed(1, None, "Ground floor"),
        Block::Text { kind: TextKind::Paragraph, runs: vec![Run::plain("Check the "), run("total", bold, None), Run::plain(".\nThen:")] },
        text(TextKind::ListItem { level: 0, number: None }, "sign"),
        text(TextKind::ListItem { level: 1, number: None }, "twice"),
        text(TextKind::ListItem { level: 0, number: Some(1) }, "file"),
        text(TextKind::ListMore { level: 0 }, "and keep it"),
        listed(2, Some(Anchor::new("r", &[3])), "Rules"),
        text(TextKind::Quote, "Be quick"),
        text(TextKind::Code, "a < b\n  c"),
        text(TextKind::Heading { level: 2, anchor: None, listed: false }, "Note"),
        Block::Table(Table {
            columns: vec![Column { share: 1, align: Align::Left }, Column { share: 3, align: Align::Right }],
            header: vec![cell("Step"), cell("Time")],
            rows: vec![vec![cell("Pay"), cell("2 h")], vec![cell("Ship")]],
            row_heads: true,
        }),
        Block::Picture(Picture { slot: 0, alt: "The flow".to_owned(), caption: vec![Run::plain("Figure 1")], width: 4.0, height: 2.0, wide: false }),
        Block::Rule,
        listed(1, None, "Second"),
        Block::Text {
            kind: TextKind::Paragraph,
            runs: vec![
                run("the ", Style::default(), site.clone()),
                run("site", italic, site),
                Run::plain(" "),
                run("old", strike, None),
                Run::plain(" "),
                run("x", code, None),
                Run::plain(" "),
                run("rules", Style::default(), rules),
            ],
        },
        Block::Picture(Picture { slot: 1, alt: String::new(), caption: Vec::new(), width: 9.0, height: 2.0, wide: true }),
    ]
}

fn report() -> Report {
    let mut report = Report::default();
    report.title = "Order & <Pay>".to_owned();
    report.subtitle = "Process documentation".to_owned();
    report.lang = Some("en-US".to_owned());
    report.contents_title = "Contents".to_owned();
    report.facts = vec![("Author".to_owned(), "Ana".to_owned()), ("Version".to_owned(), "1.3".to_owned())];
    for block in blocks() {
        report.push(block).unwrap();
    }
    report
}

fn written(report: &Report) -> String {
    let options = Options { max_bytes: usize::MAX, go_on: &|| true };
    String::from_utf8(html::write(report, &mut Slots, &options).unwrap()).unwrap()
}

/// The head of every page, up to its body.
fn head(lang: &str, title: &str) -> String {
    let style = concat!(
        "body{font-family:system-ui,sans-serif;margin:0 auto;max-width:60rem;padding:1rem 1.25rem;line-height:1.5;color:#1b1b1b;background:#fff}",
        "h1{font-size:1.8rem;margin:.25rem 0 .5rem}",
        "h2{font-size:1.45rem;margin:2rem 0 .5rem}",
        "h3{font-size:1.2rem;margin:1.5rem 0 .5rem}",
        "h4,h5,h6{font-size:1rem;margin:1.25rem 0 .5rem}",
        "a{color:#0b57d0}",
        ".subtitle{margin-top:0;color:#4a4a4a}",
        "nav ul{list-style:none;padding-left:1.25rem}",
        "table{border-collapse:collapse;width:100%;margin:.75rem 0}",
        "table.facts{width:auto}",
        "th,td{border:1px solid #c8c8c8;padding:.25rem .5rem;text-align:left;vertical-align:top}",
        "th{background:#f1f1f1}",
        "blockquote{margin:.75rem 0;padding-left:1rem;border-left:4px solid #c8c8c8;color:#4a4a4a}",
        "pre{background:#f1f1f1;padding:.5rem .75rem;white-space:pre-wrap}",
        "code{font-family:ui-monospace,monospace}",
        "figure{margin:1rem 0}",
        "figure svg,figure img{max-width:100%;height:auto}",
        "figcaption{color:#4a4a4a;font-size:.9rem}",
        "@media print{body{max-width:none}section{break-before:page}h2,h3,h4,h5,h6{break-after:avoid}thead{display:table-header-group}tr,figure{break-inside:avoid}.wide{page:wide}}",
        "@page wide{size:landscape}",
    );
    format!(
        "<!DOCTYPE html>\n<html{lang}>\n<head>\n<meta charset=\"utf-8\">\n\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{title}</title>\n<style>{style}</style>\n</head>\n<body>\n"
    )
}

#[test]
fn a_report_with_every_kind_of_block_is_this_page() {
    let body = r##"<h1>Order &amp; &lt;Pay&gt;</h1>
<p class="subtitle">Process documentation</p>
<table class="facts">
<tbody>
<tr><th scope="row">Author</th><td>Ana</td></tr>
<tr><th scope="row">Version</th><td>1.3</td></tr>
</tbody>
</table>
<nav>
<h2>Contents</h2>
<ul>
<li><a href="#heading-0">1 Ground floor</a>
<ul>
<li><a href="#r-3">1.1 Rules</a></li>
</ul>
</li>
<li><a href="#heading-13">2 Second</a></li>
</ul>
</nav>
<main>
<section>
<h2 id="heading-0">1 Ground floor</h2>
<p>Check the <strong>total</strong>.<br>Then:</p>
<ul>
<li>sign
<ul>
<li>twice</li>
</ul>
</li>
</ul>
<ol>
<li>file
<p>and keep it</p>
</li>
</ol>
<h3 id="r-3">1.1 Rules</h3>
<blockquote><p>Be quick</p></blockquote>
<pre><code>a &lt; b
  c</code></pre>
<h3>Note</h3>
<table>
<colgroup><col style="width:25%"><col style="width:75%"></colgroup>
<thead>
<tr><th scope="col">Step</th><th scope="col" style="text-align:right">Time</th></tr>
</thead>
<tbody>
<tr><th scope="row">Pay</th><td style="text-align:right">2 h</td></tr>
<tr><th scope="row">Ship</th><td style="text-align:right"></td></tr>
</tbody>
</table>
<figure>
<div role="img" aria-label="The flow">
<svg viewBox="0 0 1 1"></svg>
</div>
<figcaption>Figure 1</figcaption>
</figure>
<hr>
</section>
<section>
<h2 id="heading-13">2 Second</h2>
<p><a href="https://example.org/?a=1&amp;b=2" rel="noopener noreferrer">the <em>site</em></a> <s>old</s> <code>x</code> <a href="#r-3" rel="noopener noreferrer">rules</a></p>
<figure class="wide">
<div>
<img src="data:image/png;base64,iVBO" alt="">
</div>
</figure>
</section>
</main>
</body>
</html>
"##;
    assert_eq!(written(&report()), head(" lang=\"en-US\"", "Order &amp; &lt;Pay&gt;") + body);
}

#[test]
fn a_report_with_no_heading_fact_or_language_has_none_of_their_parts() {
    let mut report = Report::default();
    report.title = "Plain".to_owned();
    report.lang = Some("not a tag".to_owned());
    report.push(text(TextKind::Paragraph, "x")).unwrap();
    assert_eq!(written(&report), head("", "Plain") + "<h1>Plain</h1>\n<main>\n<p>x</p>\n</main>\n</body>\n</html>\n");
}

/// The five lines `Check the **total**.`, `Then:`, an empty line, `- sign` and `- file`, as the blocks they are read into.
#[test]
fn a_description_of_two_lines_and_two_items_is_a_paragraph_and_a_list() {
    let blocks = [
        Block::Text {
            kind: TextKind::Paragraph,
            runs: vec![Run::plain("Check the "), run("total", Style { bold: true, ..Style::default() }, None), Run::plain(".\nThen:")],
        },
        text(TextKind::ListItem { level: 0, number: None }, "sign"),
        text(TextKind::ListItem { level: 0, number: None }, "file"),
    ];
    let mut out = String::new();
    html::write_blocks(&mut out, &blocks, Headings::Bold, 1_000).unwrap();
    assert_eq!(out, "<p>Check the <strong>total</strong>.<br>Then:</p>\n<ul>\n<li>sign</li>\n<li>file</li>\n</ul>\n");
}

#[test]
fn two_reports_built_the_same_way_give_the_same_bytes() {
    assert_eq!(written(&report()), written(&report()));
}

#[test]
fn a_report_that_asks_for_no_contents_has_none_and_its_headings_keep_their_numbers() {
    let with = written(&report());
    let mut plain = report();
    plain.without_contents = true;
    let without = written(&plain);
    let (from, to) = (with.find("<nav>").unwrap(), with.find("</nav>\n").unwrap() + "</nav>\n".len());
    assert_eq!(without, format!("{}{}", &with[..from], &with[to..]), "nothing else differs");
}
