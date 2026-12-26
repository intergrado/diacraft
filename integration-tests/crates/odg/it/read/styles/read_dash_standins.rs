//! The stand-in for another program's dash and the cap of a line that names none. The dash
//! stays as read, so no edit is made at the open.

use crate::support::drawing::{Drawing, cell, num, only};

/// A dash named `D` with these attributes.
fn dash(attrs: &str) -> String {
    format!(r#"<draw:stroke-dash draw:name="D" draw:style="rect" {attrs}/>"#)
}

/// The one line with these graphic properties over the common styles `common`, drawn as `element`.
fn read_as(element: &str, common: &str, props: &str) -> (diacraft_doc::Document, diacraft_odg::ReadReport) {
    let shape = if matches!(element, "line" | "measure") {
        format!(r#"<draw:{element} draw:style-name="gr1" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm"/>"#)
    } else {
        format!(r#"<draw:{element} draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"/>"#)
    };
    Drawing::a4()
        .common(common)
        .auto(&format!(r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties {props}/></style:style>"#))
        .page(&shape)
        .read()
}

/// `LinePattern` of a line of `weight` with a dash of these attributes and the cap `extra`.
fn pattern(dash_attrs: &str, weight: &str, extra: &str) -> f64 {
    let props = format!(r#"draw:stroke="dash" draw:stroke-dash="D" svg:stroke-width="{weight}"{extra}"#);
    let (doc, _) = read_as("line", &dash(dash_attrs), &props);
    num(cell(only(&doc), "LinePattern"))
}

/// One mark of `mark` and the gap `gap`.
fn one(mark: &str, gap: &str) -> String {
    format!(r#"draw:dots1="1" draw:dots1-length="{mark}" draw:distance="{gap}""#)
}

#[test]
fn odg_styles_a_dash_of_one_mark_takes_the_nearest_pattern() {
    for (mark, gap, weight, expected) in [
        ("600%", "300%", "0.05cm", 2.0),
        ("400%", "300%", "0.05cm", 9.0),
        ("197%", "197%", "0.05cm", 10.0),
        ("197%", "127%", "0.05cm", 23.0),
        ("300%", "100%", "0.05cm", 23.0),
        ("0.5cm", "0.5cm", "0.05cm", 16.0),
        ("197%", "197%", "0cm", 2.0),
    ] {
        assert_eq!(pattern(&one(mark, gap), weight, ""), expected, "{mark} {gap} {weight}");
    }
}

#[test]
fn odg_styles_two_kinds_of_one_length_are_one_and_marks_with_no_length_are_one_weight() {
    let same = r#"draw:dots1="1" draw:dots1-length="0.051cm" draw:dots2="1" draw:dots2-length="0.051cm" draw:distance="0.051cm""#;
    for (weight, expected) in [("0.05cm", 10.0), ("0.025cm", 9.0), ("0cm", 2.0)] {
        assert_eq!(pattern(same, weight, ""), expected, "{weight}");
    }
    let bare = r#"draw:dots1="2" draw:dots2="1" draw:dots2-length="0.203cm" draw:distance="0.203cm""#;
    assert_eq!(pattern(bare, "0.05cm", ""), 5.0);
    assert_eq!(pattern(bare, "0cm", ""), 19.0);
}

#[test]
fn odg_styles_two_marks_take_the_pattern_of_their_counts() {
    let long_short = r#"draw:dots1="1" draw:dots1-length="1000%" draw:dots2="1" draw:dots2-length="400%" draw:distance="300%""#;
    assert_eq!(pattern(long_short, "0.05cm", ""), 14.0);
    let two_long = r#"draw:dots1="2" draw:dots1-length="700%" draw:dots2="1" draw:dots2-length="100%" draw:distance="400%""#;
    assert_eq!(pattern(two_long, "0.05cm", ""), 6.0);
}

#[test]
fn odg_styles_a_round_cap_adds_a_weight_to_each_mark_and_takes_one_off_the_gap() {
    for (mark, gap, expected) in [("701%", "399%", 2.0), ("201%", "199%", 23.0), ("1%", "399%", 3.0)] {
        assert_eq!(pattern(&one(mark, gap), "0.05cm", r#" svg:stroke-linecap="round""#), expected, "{mark} {gap}");
    }
}

#[test]
fn odg_styles_a_dash_with_no_distance_a_length_under_the_least_and_a_missing_one_are_read_as_drawn() {
    // No distance is a fifth of the weight, and a length under 0.027 cm in centimetres is drawn 0.027 cm long.
    assert_eq!(pattern(r#"draw:dots1="1" draw:dots1-length="100%""#, "0.05cm", ""), 10.0);
    assert_eq!(pattern(&one("0.001cm", "0.001cm"), "0.027cm", ""), 10.0);
    // A dash the file has not is drawn with marks and gaps of 0.027 cm.
    let (doc, report) = read_as("line", "", r#"draw:stroke="dash" draw:stroke-dash="Gone" svg:stroke-width="0.027cm""#);
    assert_eq!(num(cell(only(&doc), "LinePattern")), 10.0);
    assert_eq!(report.kept("dash"), 1);
}

#[test]
fn odg_styles_every_form_of_a_dash_reads_without_a_fault() {
    // Counts, lengths as percentages, centimetres, none and nonsense, for both kinds and the distance.
    let lengths = [None, Some("0%"), Some("1%"), Some("250%"), Some("0.2cm"), Some("0cm"), Some("-1cm"), Some("1e999cm"), Some("x")];
    let mut seen = 0;
    for (i, a) in lengths.iter().enumerate() {
        for distance in [None, Some("0%"), Some("300%"), Some("0.1cm")] {
            let mut attrs = String::new();
            let count = ["0", "1", "1000000", "-1"][i % 4];
            attrs.push_str(&format!(r#"draw:dots1="{count}" "#));
            if let Some(a) = a {
                attrs.push_str(&format!(r#"draw:dots1-length="{a}" "#));
            }
            if i % 2 == 0 {
                attrs.push_str(r#"draw:dots2="2" draw:dots2-length="500%" "#);
            }
            if let Some(d) = distance {
                attrs.push_str(&format!(r#"draw:distance="{d}""#));
            }
            for weight in ["0cm", "0.05cm"] {
                let got = pattern(&attrs, weight, "");
                assert!((2.0..=23.0).contains(&got), "{attrs} at {weight}: {got}");
                seen += 1;
            }
        }
    }
    assert!(seen >= 58, "{seen}");
}

#[test]
fn odg_styles_a_line_a_measure_and_a_dashed_shape_that_name_no_cap_have_flat_ends() {
    // A line 1, a solid rectangle 0 and a dashed rectangle 1; the cell is the reader's own.
    let cap = |element: &str, common: &str, props: &str| {
        let (doc, _) = read_as(element, common, props);
        only(&doc).sheet.cell("LineCap").map(|c| num(Some(c)))
    };
    assert_eq!(cap("line", "", r#"draw:stroke="solid""#), Some(1.0));
    assert_eq!(cap("measure", "", r#"draw:stroke="solid""#), Some(1.0));
    assert_eq!(cap("rect", "", r#"draw:stroke="solid""#), None);
    assert_eq!(
        cap("rect", &dash(r#"draw:dots1="1" draw:dots1-length="300%" draw:distance="300%""#), r#"draw:stroke="dash" draw:stroke-dash="D""#),
        Some(1.0)
    );
    // With the round cap on the default style none is the reader's: every shape reads it from the root.
    let round = r#"<style:default-style style:family="graphic"><style:graphic-properties svg:stroke-linecap="round"/></style:default-style>"#;
    for element in ["line", "rect"] {
        assert_eq!(cap(element, round, r#"draw:stroke="solid""#), None, "{element}");
    }
}

#[test]
fn odg_styles_a_save_with_no_edit_adds_no_cap_and_keeps_the_dash() {
    let drawing = Drawing::a4()
        .common(&dash(r#"draw:dots1="1" draw:dots1-length="197%" draw:distance="197%""#))
        .auto(r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:stroke="dash" draw:stroke-dash="D" svg:stroke-width="0.05cm"/></style:style>"#)
        .page(r#"<draw:line draw:style-name="gr1" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm"/>"#);
    let o = crate::write::plan::write_core::open(&drawing);
    let saved = crate::write::plan::write_core::real(&o.doc, &o.bytes, &o.index).unwrap();
    assert!(!saved.edited && saved.bytes == o.bytes);
}
