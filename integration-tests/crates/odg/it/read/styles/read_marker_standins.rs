//! The stand-in for another program's line end: a number by the marker's outline and a
//! size class by its width. The marker stays as read, so no edit is made at the open.

use crate::support::drawing::{Drawing, cell, num, only};
use diacraft_odg::ReadReport;

/// A marker named `A` of the path `d` in a box of `view`.
fn marker(view: &str, d: &str) -> String {
    format!(r#"<draw:marker draw:name="A" svg:viewBox="{view}" svg:d="{d}"/>"#)
}

/// The one line with these graphic properties, over the common styles `common`.
fn read(common: &str, props: &str) -> (diacraft_doc::Document, ReadReport) {
    Drawing::a4()
        .common(common)
        .auto(&format!(r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties {props}/></style:style>"#))
        .page(r#"<draw:line draw:style-name="gr1" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm"/>"#)
        .read()
}

/// The end of the line: its number and size class, or the number alone where no size is made.
fn end(common: &str, props: &str) -> (f64, Option<f64>) {
    let (doc, _) = read(common, props);
    let line = only(&doc);
    (num(cell(line, "EndArrow")), cell(line, "EndArrowSize").map(|c| num(Some(c))))
}

/// `EndArrow` and `EndArrowSize` of the outline `d` at 0.3 cm on a line of no width.
fn of_outline(d: &str, extra: &str) -> (f64, Option<f64>) {
    end(&marker("0 0 200 200", d), &format!(r#"svg:stroke-width="0cm" draw:marker-end="A" draw:marker-end-width="0.3cm"{extra}"#))
}

#[test]
fn odg_styles_a_marker_of_another_program_takes_the_number_its_outline_says_and_the_class_its_width_says() {
    // A triangle whose box is 20 by 30 is number 13; its class is the one whose width, 2 x (base + weight), is nearest to the marker's.
    let a = marker("0 0 20 30", "M10 0L0 30h20z");
    for (weight, width, number, class) in [("0cm", "0.3cm", 13.0, 4.0), ("0.1cm", "0.3cm", 13.0, 0.0), ("0cm", "1cm", 13.0, 6.0)] {
        let props = format!(r#"svg:stroke-width="{weight}" draw:marker-end="A" draw:marker-end-width="{width}""#);
        assert_eq!(end(&a, &props), (number, Some(class)), "{weight} {width}");
    }
    // No width and a percentage are 0.2 cm: class 2.
    assert_eq!(end(&a, r#"svg:stroke-width="0cm" draw:marker-end="A""#), (13.0, Some(2.0)));
    assert_eq!(end(&a, r#"svg:stroke-width="0cm" draw:marker-end="A" draw:marker-end-width="30%""#), (13.0, Some(2.0)));
    // A width of 0 draws no mark: no line end, and nothing is kept of its size.
    let (doc, report) = read(&a, r#"svg:stroke-width="0cm" draw:marker-end="A" draw:marker-end-width="0cm""#);
    assert_eq!(num(cell(only(&doc), "EndArrow")), 0.0);
    assert!(cell(only(&doc), "EndArrowSize").is_none());
    assert_eq!(report.kept("marker"), 1);
}

#[test]
fn odg_styles_each_number_of_the_table_is_read_from_its_outline() {
    let circle = "M100 0C155 0 200 45 200 100C200 155 155 200 100 200C45 200 0 155 0 100C0 45 45 0 100 0Z";
    let ring = format!("{circle} M100 40C133 40 160 67 160 100C160 133 133 160 100 160C67 160 40 133 40 100C40 67 67 40 100 40Z");
    let diamond = "M50 0L100 100L50 200L0 100Z M50 20L10 100L50 180L90 100Z";
    for (d, number) in [
        // A solid triangle by its length: longer than wide, square and short.
        ("M500 0L0 1000H1000Z", 4.0),
        ("M0 100L100 0L200 100Z", 2.0),
        ("M10 0L0 30h20z", 13.0),
        // The same hollow.
        ("M500 0L0 1000H1000Z M500 200L850 930H150Z", 16.0),
        // Hollowed backs.
        ("M50 0L0 100L50 75L100 100Z", 5.0),
        ("M50 0L0 100L50 90L100 100Z", 5.0),
        ("M50 0L0 100L50 60L100 100Z", 8.0),
        ("M100 0A283.1 283.1 0 0 1 0 200A223.6 223.6 0 0 1 200 200A283.1 283.1 0 0 1 100 0Z", 8.0),
        // An open head, without and with a shaft.
        ("M50 0L0 90L10 100L50 25L90 100L100 90Z", 3.0),
        // A square, a bar, a disc, a diamond and the square written another way.
        ("M0 0H10V10H0Z", 11.0),
        ("M0 0H100V10H0Z", 24.0),
        (circle, 42.0),
        ("M50 0L100 50L50 100L0 50Z", 42.0),
        ("M0 0h10v10h-10z", 11.0),
        ("M0 0l10 0l0 10l-10 0z", 11.0),
    ] {
        assert_eq!(of_outline(d, "").0, number, "{d}");
    }
    // A solid disc and diamond centred on the line's end; the ones above lie on the line, from its end back.
    assert_eq!(of_outline(circle, r#" draw:marker-end-center="true""#).0, 10.0);
    assert_eq!(of_outline("M50 0L100 50L50 100L0 50Z", r#" draw:marker-end-center="true""#).0, 10.0);
    // A hollow disc and diamond: centred on the line's end or not, and a long hollow diamond.
    assert_eq!(of_outline(&ring, "").0, 41.0);
    assert_eq!(of_outline(&ring, r#" draw:marker-end-center="true""#).0, 20.0);
    assert_eq!(of_outline(diamond, "").0, 22.0);
    // The square's class at 0.3 cm: 1.5 x base is nearest at class 4.
    assert_eq!(of_outline("M0 0H10V10H0Z", "").1, Some(4.0));
}

#[test]
fn odg_styles_a_mark_a_table_row_starts_above_the_line_is_27_and_one_with_no_middle_is_4() {
    // The middle line is outside over the first eighth and inside in the last: a bar behind the end, row 1.
    assert_eq!(of_outline("M0 0L20 0L0 20Z M80 0L100 0L100 20Z M0 90H100V100H0Z", "").0, 27.0);
    // Two parts beside the middle line, row 2.
    assert_eq!(of_outline("M0 0H20V100H0Z M80 0H100V100H80Z", "").0, 4.0);
}

#[test]
fn odg_styles_a_number_is_read_from_the_outline_turned_over_and_scaled() {
    // The square and the triangle at another size and place in the box.
    assert_eq!(of_outline("M-300 500H-100V700H-300Z", "").0, 11.0);
    assert_eq!(of_outline("M7 0L2 10h10z", "").0, 4.0);
    // Turned over, the triangle's point is at the far side: nothing of the table but a filled block of small depth.
    assert_eq!(of_outline("M0 0h10L5 10Z", "").0, 4.0);
    // Turned over, the hollowed back is a mark that starts behind the line's end: row 1.
    assert_eq!(of_outline("M0 0L50 25L100 0L50 100Z", "").0, 27.0);
}

#[test]
fn odg_styles_a_name_no_marker_has_is_no_end_and_the_attributes_are_kept() {
    let (doc, report) = read("", r#"svg:stroke-width="0cm" draw:marker-end="Gone" draw:marker-end-width="0.3cm""#);
    assert_eq!(num(cell(only(&doc), "EndArrow")), 0.0);
    assert!(cell(only(&doc), "EndArrowSize").is_none());
    assert_eq!(report.warned("marker_not_found"), 1);
}

#[test]
fn odg_styles_a_line_that_says_its_own_weight_over_a_common_marker_gets_a_class_for_it() {
    // The triangle of 20 by 30, the marker and the width on a common style and the weight on the line's own.
    let common = format!(
        r#"{}<style:style style:name="Ends" style:family="graphic"><style:graphic-properties draw:marker-end="A" draw:marker-end-width="0.3cm" svg:stroke-width="0cm"/></style:style>"#,
        marker("0 0 20 30", "M10 0L0 30h20z")
    );
    let (doc, _) = Drawing::a4()
        .common(&common)
        .auto(
            r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="Ends"><style:graphic-properties svg:stroke-width="0.1cm"/></style:style>"#,
        )
        .page(r#"<draw:line draw:style-name="gr1" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm"/>"#)
        .read();
    assert_eq!(num(cell(only(&doc), "EndArrowSize")), 0.0);
}

#[test]
fn odg_styles_a_width_of_diacraft_s_marker_no_class_is_near_takes_the_nearest_class_and_keeps_the_width() {
    // Number 4 written at class 2 on a line of 0.75 pt, then set to 0.3 cm by another program.
    let (doc, report) = read(
        &marker("0 0 200 200", "M100 0L200 200H0Z").replace(r#"draw:name="A""#, r#"draw:name="DiaCraft_20_end_20_4""#),
        r#"svg:stroke-width="0.75pt" draw:marker-end="DiaCraft_20_end_20_4" draw:marker-end-width="0.3cm""#,
    );
    assert_eq!((num(cell(only(&doc), "EndArrow")), num(cell(only(&doc), "EndArrowSize"))), (4.0, 3.0));
    assert_eq!(report.kept("marker_width"), 1);
}

#[test]
fn odg_styles_a_hostile_outline_is_the_stand_in_4_and_no_more() {
    let many = format!("M0 0{}Z", " L1 1 L2 2".repeat(100_000));
    let huge = "M-1e308 0L1e308 0L0 1e308Z";
    for d in
        ["", "M", "Z", "M5 5", "M5 5L5 5Z", "M0 0H10H0Z", "M nan 0L1 1Z", "M0 0A5 5 0 0 1 0 0Z", "M0 0Q 1e400 0 1 1Z", "x y", huge, many.as_str()]
    {
        assert_eq!(of_outline(d, "").0, 4.0, "{}", &d[..d.len().min(60)]);
    }
    // A marker with no path at all is the stand-in too.
    assert_eq!(end(r#"<draw:marker draw:name="A"/>"#, r#"svg:stroke-width="0cm" draw:marker-end="A""#).0, 4.0);
}

#[test]
fn odg_styles_another_program_s_marker_is_left_as_it_is_by_a_save_with_no_edit() {
    let a = marker("0 0 20 30", "M10 0L0 30h20z");
    let drawing = Drawing::a4()
        .common(&a)
        .auto(r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties svg:stroke-width="0cm" draw:marker-end="A" draw:marker-end-width="0.3cm"/></style:style>"#)
        .page(r#"<draw:line draw:style-name="gr1" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm"/>"#);
    let o = crate::write::plan::write_core::open(&drawing);
    let saved = crate::write::plan::write_core::real(&o.doc, &o.bytes, &o.index).unwrap();
    assert!(!saved.edited && saved.bytes == o.bytes);
}
