//! A letter size in percent is a share of the size that stands around the words, so one style used under two sizes gives two sizes, whichever use comes first.

use diacraft_doc::Document;

use crate::support::drawing::{Drawing, num, row_cell, shape};

/// A paragraph style of letters of `size` and a text style named `name` holding `props`, under `parent` when there is one.
fn paragraph(name: &str, size: &str) -> String {
    format!(r#"<style:style style:name="{name}" style:family="paragraph"><style:text-properties fo:font-size="{size}"/></style:style>"#)
}

fn span(name: &str, parent: Option<&str>, props: &str) -> String {
    let parent = parent.map_or(String::new(), |p| format!(r#" style:parent-style-name="{p}""#));
    format!(r#"<style:style style:name="{name}" style:family="text"{parent}><style:text-properties {props}/></style:style>"#)
}

/// A drawing of one rectangle for each `(paragraph style, text style)` of `uses`, in their order, each holding one word of the text style.
fn words(styles: &str, uses: &[(&str, &str)]) -> Document {
    let shapes: String = uses
        .iter()
        .map(|(paragraph, style)| {
            format!(
                r#"<draw:rect svg:width="4cm" svg:height="2cm"><text:p text:style-name="{paragraph}"><text:span text:style-name="{style}">word</text:span></text:p></draw:rect>"#
            )
        })
        .collect();
    Drawing::a4().common(&format!("{}{}{styles}", paragraph("Par24", "24pt"), paragraph("Par12", "12pt"))).page(&shapes).read().0
}

/// The size, in points, of the run on row `row` of the letters of the rectangle at `at`, on a row that states it.
fn on_row(doc: &Document, at: usize, row: u32) -> f64 {
    num(row_cell(shape(doc, 0, at), "Character", None, row, "Size")) * 72.0
}

/// The size, in points, of the first run of the rectangle at `at`.
fn points(doc: &Document, at: usize) -> f64 {
    on_row(doc, at, 0)
}

fn close(found: f64, expected: f64) {
    assert!((found - expected).abs() < 1e-6, "{found} points, not {expected}");
}

#[test]
fn a_percent_style_is_a_share_of_the_size_of_each_paragraph_in_either_order() {
    let t = span("T75", None, r#"fo:font-size="75%""#);
    for order in [["Par24", "Par12"], ["Par12", "Par24"]] {
        let doc = words(&t, &[(order[0], "T75"), (order[1], "T75")]);
        for (at, style) in order.iter().enumerate() {
            close(points(&doc, at), if *style == "Par24" { 18.0 } else { 9.0 });
        }
    }
}

#[test]
fn a_percent_style_under_a_percent_parent_multiplies_both_under_each_size() {
    let styles = format!("{}{}", span("T75", None, r#"fo:font-size="75%""#), span("T50", Some("T75"), r#"fo:font-size="50%""#));
    let doc = words(&styles, &[("Par24", "T50"), ("Par12", "T50"), ("Par24", "T75")]);
    close(points(&doc, 0), 9.0);
    close(points(&doc, 1), 4.5);
    close(points(&doc, 2), 18.0);
}

#[test]
fn a_percent_style_whose_parent_states_a_length_is_the_same_under_every_size() {
    let styles = format!("{}{}", span("L20", None, r#"fo:font-size="20pt""#), span("Half", Some("L20"), r#"fo:font-size="50%""#));
    let doc = words(&styles, &[("Par24", "Half"), ("Par12", "Half"), ("Par24", "L20")]);
    close(points(&doc, 0), 10.0);
    close(points(&doc, 1), 10.0);
    close(points(&doc, 2), 20.0);
}

#[test]
fn a_run_with_no_size_of_its_own_takes_the_size_of_its_paragraph() {
    let doc = words(&span("Bold", None, r#"fo:font-weight="bold""#), &[("Par24", "Bold"), ("Par12", "Bold")]);
    close(points(&doc, 0), 24.0);
    close(points(&doc, 1), 12.0);
}

/// A rectangle whose graphic style is `graphic`, when there is one, and whose one paragraph of the style `paragraph` holds `inner`.
fn rect_holding(graphic: &str, paragraph: &str, inner: &str) -> String {
    format!(r#"<draw:rect{graphic} svg:width="4cm" svg:height="2cm"><text:p text:style-name="{paragraph}">{inner}</text:p></draw:rect>"#)
}

/// A share is of the size of what holds the run that states it: the outer span, else the paragraph. A span that states no size takes the one of what holds it.
#[test]
fn a_share_inside_a_span_is_a_share_of_the_size_of_that_span() {
    let styles = format!("{}{}", span("T75", None, r#"fo:font-size="75%""#), span("Bold", None, r#"fo:font-weight="bold""#));
    let inner = r#"<text:span text:style-name="T75">a <text:span text:style-name="T75">b</text:span> <text:span text:style-name="Bold">c</text:span></text:span>"#;
    let shapes = rect_holding("", "Par24", inner);
    let doc = Drawing::a4().common(&format!("{}{styles}", paragraph("Par24", "24pt"))).page(&shapes).read().0;
    close(on_row(&doc, 0, 0), 18.0);
    close(on_row(&doc, 0, 1), 13.5);
    close(on_row(&doc, 0, 2), 18.0);
}

/// The share beside a run with no style of its own is taken of exactly the size that run has, whether its paragraph states it, the paragraph's parent does, or the
/// shape does.
#[test]
fn a_plain_run_has_the_size_that_the_share_beside_it_is_taken_of() {
    let styles = format!(
        "{}{}{}{}{}",
        paragraph("Par24", "24pt"),
        r#"<style:style style:name="PChild" style:family="paragraph" style:parent-style-name="Par24"/>"#,
        r#"<style:style style:name="PNone" style:family="paragraph"/>"#,
        r#"<style:style style:name="G20" style:family="graphic"><style:text-properties fo:font-size="20pt"/></style:style>"#,
        span("T75", None, r#"fo:font-size="75%""#)
    );
    let inner = r#"<text:span text:style-name="T75">word</text:span> plain"#;
    let shapes =
        [rect_holding("", "Par24", inner), rect_holding("", "PChild", inner), rect_holding(r#" draw:style-name="G20""#, "PNone", inner)].concat();
    let doc = Drawing::a4().common(&styles).page(&shapes).read().0;
    for (at, plain) in [24.0, 24.0, 20.0].into_iter().enumerate() {
        close(on_row(&doc, at, 0), plain * 0.75);
        close(on_row(&doc, at, 1), plain);
    }
}

/// A share that the style of the shape or a default style states is taken once, of the size a shape with no style has, and a share beside it is taken of that.
#[test]
fn a_share_of_the_shape_or_of_a_default_style_is_taken_once() {
    let none = r#"<style:style style:name="PNone" style:family="paragraph"/>"#;
    let inner = r#"<text:span text:style-name="T75">word</text:span> plain"#;
    let bold = span("Bold", None, r#"fo:font-weight="bold""#);
    let unstyled = rect_holding("", "PNone", r#"<text:span text:style-name="Bold">word</text:span> plain"#);
    let root = on_row(&Drawing::a4().common(&format!("{none}{bold}")).page(&unstyled).read().0, 0, 1);
    let half = [
        (
            r#"<style:style style:name="G50" style:family="graphic"><style:text-properties fo:font-size="50%"/></style:style>"#,
            r#" draw:style-name="G50""#,
        ),
        (r#"<style:default-style style:family="graphic"><style:text-properties fo:font-size="50%"/></style:default-style>"#, ""),
    ];
    for (style, graphic) in half {
        let common = format!("{none}{style}{}", span("T75", None, r#"fo:font-size="75%""#));
        let doc = Drawing::a4().common(&common).page(&rect_holding(graphic, "PNone", inner)).read().0;
        close(on_row(&doc, 0, 0), root * 0.375);
        close(on_row(&doc, 0, 1), root * 0.5);
    }
}

/// A chain of percentages longer than the bound ends at the size of the paragraph, after as many shares as the bound allows.
#[test]
fn a_chain_of_percentages_past_the_bound_is_a_share_of_each_paragraph() {
    let chain: String = (0..70)
        .map(|at| {
            let parent = (at < 69).then(|| format!("C{}", at + 1));
            span(&format!("C{at}"), parent.as_deref(), r#"fo:font-size="101%""#)
        })
        .collect();
    let doc = words(&chain, &[("Par24", "C0"), ("Par12", "C0")]);
    close(points(&doc, 0), 24.0 * 1.01f64.powi(65));
    close(points(&doc, 1), 12.0 * 1.01f64.powi(65));
}
