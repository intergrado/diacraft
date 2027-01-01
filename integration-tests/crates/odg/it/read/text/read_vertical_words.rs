//! Words that run from top to bottom: where a file says it, how the paddings and alignments turn with the words, and the
//! cells `TxtHeight`, `TxtPinY` and `TxtLocPinY` of the block. The pictures of the same vectors are tested through the engine.

use diacraft_doc::{Document, Shape};

use crate::support::drawing::{Drawing, cell, close, cm, formula, num, only};

/// The height a column needs: the words as they run across, with the top and the bottom margin in place of the left and the right one.
const T: &str = "TEXTWIDTH(TheText)+(TopMargin+BottomMargin-LeftMargin-RightMargin)*ThePage!DrawingScale/ThePage!PageScale";

/// The paddings of the style.
const PADDINGS: &str = r#"fo:padding-top="0.5cm" fo:padding-bottom="0.2cm" fo:padding-left="0.3cm" fo:padding-right="0.4cm""#;

/// The paragraph properties that turn the words.
const DOWN: &str = r#"style:writing-mode="tb-rl""#;

/// The text style and a paragraph style that says the words run across.
const TEXT_STYLES: &str = r#"<style:style style:name="T" style:family="text"><style:text-properties fo:font-family="'Liberation Sans'" fo:font-size="12pt"/></style:style><style:style style:name="LR" style:family="paragraph"><style:paragraph-properties style:writing-mode="lr-tb"/></style:style><style:style style:name="TB" style:family="paragraph"><style:paragraph-properties style:writing-mode="tb-rl"/></style:style>"#;

/// The names of the cells that say how long the block is along the columns and where it stands.
const ALONG: [&str; 3] = ["TxtHeight", "TxtPinY", "TxtLocPinY"];

/// The names of the four margins, in the order top, bottom, left, right.
const MARGINS: [&str; 4] = ["TopMargin", "BottomMargin", "LeftMargin", "RightMargin"];

const KINDS: [Kind; 3] = [Kind::Custom, Kind::Rect, Kind::TextBox];

/// The elements that have words.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Custom,
    Rect,
    TextBox,
}

/// The `graphic-properties` of the `S`, with `more` beside them.
fn graphic(more: &str) -> String {
    format!(
        r#"draw:stroke="none" draw:fill="none" fo:wrap-option="wrap" {PADDINGS} draw:auto-grow-height="false" draw:auto-grow-width="false" {more}"#
    )
}

/// The automatic graphic style `S` with `parent` (an attribute or nothing), and its graphic and paragraph properties.
fn style(parent: &str, graphic: &str, paragraph: &str) -> String {
    format!(
        r#"<style:style style:name="S" style:family="graphic"{parent}><style:graphic-properties {graphic}/><style:paragraph-properties {paragraph}/></style:style>"#
    )
}

/// `lines` as paragraphs of the text style `T`, each in the paragraph style `p_style` (empty: none).
fn paragraphs(lines: &[&str], p_style: &str) -> String {
    let named = if p_style.is_empty() { String::new() } else { format!(r#" text:style-name="{p_style}""#) };
    lines.iter().map(|line| format!(r#"<text:p{named}><text:span text:style-name="T">{line}</text:span></text:p>"#)).collect()
}

/// The shape of `kind` of `S`, `size` cm at 2 cm from the top and left, with `more` among its attributes and `geometry` among those of a custom shape.
fn element(kind: Kind, size: (u32, u32), more: &str, geometry: &str, body: &str) -> String {
    let (width, height) = size;
    let at = format!(r#"draw:style-name="S" svg:x="2cm" svg:y="2cm" svg:width="{width}cm" svg:height="{height}cm" {more}"#);
    match kind {
        Kind::Custom => format!(
            r#"<draw:custom-shape {at}>{body}<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" {geometry} draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#
        ),
        Kind::Rect => format!(r#"<draw:rect {at}>{body}</draw:rect>"#),
        Kind::TextBox => format!(r#"<draw:frame {at}><draw:text-box>{body}</draw:text-box></draw:frame>"#),
    }
}

/// The shape, 4 cm by 6 cm.
fn v100(kind: Kind) -> String {
    element(kind, (4, 6), "", "", &paragraphs(&["Alpha beta", "gamma"], ""))
}

/// The drawing of one shape, with `common` in `office:styles` and `s` as `S`.
fn drawing(common: &str, s: &str, shape: &str) -> Drawing {
    Drawing::a4().common(common).auto(s).auto(TEXT_STYLES).page(shape)
}

/// The document of one shape.
fn read(common: &str, s: &str, shape: &str) -> Document {
    drawing(common, s, shape).read().0
}

/// The shape's own cell `name` as its formula, "-" for none.
fn said(shape: &Shape, name: &str) -> String {
    match cell(shape, name) {
        None => "-".to_owned(),
        Some(c) => formula(Some(c)).map_or_else(|| "value".to_owned(), str::to_owned),
    }
}

/// The three cells along the columns, as formulas.
fn along(shape: &Shape) -> [String; 3] {
    ALONG.map(|name| said(shape, name))
}

/// The value of the shape's own cell `name`, 0 for none.
fn value_of(shape: &Shape, name: &str) -> f64 {
    cell(shape, name).map_or(0.0, |c| num(Some(c)))
}

/// The margins of the shape's own cells, in centimetres (top, bottom, left, right).
fn margins(shape: &Shape) -> [f64; 4] {
    MARGINS.map(|name| value_of(shape, name) * 2.54)
}

/// Whether two sets of margins are the same length.
fn same_margins(actual: [f64; 4], expected: [f64; 4]) -> bool {
    actual.iter().zip(expected).all(|(a, e)| (a - e).abs() < 1e-6)
}

/// Whether no style sheet of the drawing turns words.
fn no_sheet_turns(doc: &Document) -> bool {
    doc.styles.iter().all(|s| s.sheet.cell("TextDirection").is_none_or(|c| num(Some(c)) == 0.0))
}

#[test]
fn odg_down_words_run_down_where_the_shapes_own_paragraph_properties_say() {
    for kind in KINDS {
        let doc = read("", &style("", &graphic(""), DOWN), &v100(kind));
        assert_eq!(value_of(only(&doc), "TextDirection"), 1.0, "{kind:?}");
    }
}

#[test]
fn odg_down_words_read_the_mode_from_one_place() {
    let lr_graphic = graphic(r#"style:writing-mode="lr-tb""#);
    let tb_graphic = graphic(r#"style:writing-mode="tb-rl""#);
    let parent = format!(r#"<style:style style:name="Base" style:family="graphic"><style:paragraph-properties {DOWN}/></style:style>"#);
    let standard = format!(r#"<style:style style:name="standard" style:family="graphic"><style:paragraph-properties {DOWN}/></style:style>"#);
    let default = format!(r#"<style:default-style style:family="graphic"><style:paragraph-properties {DOWN}/></style:default-style>"#);
    for kind in KINDS {
        let plain = v100(kind);
        let lr_named = element(kind, (4, 6), r#"draw:text-style-name="LR""#, "", &paragraphs(&["Alpha beta", "gamma"], "LR"));
        let tb_paragraphs = element(kind, (4, 6), "", "", &paragraphs(&["Alpha beta", "gamma"], "TB"));
        let cases: [(&str, String, String, &str, f64); 9] = [
            ("lr-tb on the graphic properties as well", String::new(), style("", &lr_graphic, DOWN), &plain, 1.0),
            ("lr-tb paragraph and tb-rl graphic", String::new(), style("", &tb_graphic, r#"style:writing-mode="lr-tb""#), &plain, 0.0),
            ("tb-rl on the graphic properties alone", String::new(), style("", &tb_graphic, ""), &plain, 1.0),
            ("a level paragraph style", String::new(), style("", &graphic(""), DOWN), &lr_named, 1.0),
            ("tb-rl on the parent", parent.clone(), style(r#" style:parent-style-name="Base""#, &graphic(""), ""), &plain, 0.0),
            ("tb-rl on standard", standard.clone(), style("", &graphic(""), ""), &plain, 0.0),
            ("tb-rl on the default style", default.clone(), style("", &graphic(""), ""), &plain, 0.0),
            ("tb-rl on the paragraph style of the words", String::new(), style("", &graphic(""), ""), &tb_paragraphs, 0.0),
            ("bt-lr", String::new(), style("", &graphic(""), r#"style:writing-mode="bt-lr""#), &plain, 0.0),
        ];
        for (name, common, s, shape, want) in &cases {
            let doc = read(common, s, shape);
            assert_eq!(value_of(only(&doc), "TextDirection"), *want, "{kind:?}: {name}");
            assert!(no_sheet_turns(&doc), "{kind:?}: {name}: a style sheet turns words");
        }
        // A common style that the shape names itself says nothing of the direction.
        let named = format!(
            r#"<style:style style:name="S" style:family="graphic"><style:graphic-properties {}/><style:paragraph-properties {DOWN}/></style:style>"#,
            graphic("")
        );
        let doc = read(&named, "", &plain);
        assert_eq!(value_of(only(&doc), "TextDirection"), 0.0, "{kind:?}: a common style");
        assert!(no_sheet_turns(&doc), "{kind:?}: a common style");
    }
}

#[test]
fn odg_down_words_turn_their_paddings_and_start_at_the_right() {
    let doc = read("", &style("", &graphic(""), DOWN), &v100(Kind::Custom));
    let shape = only(&doc);
    assert!(same_margins(margins(shape), [0.3, 0.4, 0.2, 0.5]), "{:?}", margins(shape));
    assert_eq!(num(cell(shape, "VerticalAlign")), 0.0);
    assert_eq!(along(shape), ["-", "-", "-"]);
    for name in ["TxtWidth", "TxtPinX", "TxtLocPinX"] {
        assert!(cell(shape, name).is_none(), "{name}");
    }
    // A plain shape keeps one column and grows to it, and a text box that does not grow breaks them.
    let rect = read("", &style("", &graphic(""), DOWN), &v100(Kind::Rect));
    assert_eq!(said(only(&rect), "TxtHeight"), format!("MAX(Height,{T})"));
    let boxed = read("", &style("", &graphic(""), DOWN), &v100(Kind::TextBox));
    assert_eq!(along(only(&boxed)), ["-", "-", "-"]);
    assert!(same_margins(margins(only(&boxed)), [0.3, 0.4, 0.2, 0.5]));
}

#[test]
fn odg_down_words_turn_the_paddings_they_inherit_and_the_style_sheet_keeps_its_own() {
    let base = format!(r#"<style:style style:name="Base" style:family="graphic"><style:graphic-properties {PADDINGS}/></style:style>"#);
    let inherits = r#"draw:stroke="none" draw:fill="none" fo:wrap-option="wrap" draw:auto-grow-height="false" draw:auto-grow-width="false""#;
    let doc = read(&base, &style(r#" style:parent-style-name="Base""#, inherits, DOWN), &v100(Kind::Custom));
    let shape = only(&doc);
    assert!(same_margins(margins(shape), [0.3, 0.4, 0.2, 0.5]), "{:?}", margins(shape));
    let sheet = doc.styles.iter().find(|s| s.ext.get().and_then(|d| d.odf.name.as_deref()) == Some("Base")).expect("the parent's style sheet");
    close(num(sheet.sheet.cell("TopMargin")), cm(0.5));
    close(num(sheet.sheet.cell("LeftMargin")), cm(0.3));
}

/// `VerticalAlign` and the three cells of the custom shape whose style says these alignments ("" for none), with the common styles `common`.
fn placed(common: &str, parent: &str, vertical: &str, horizontal: &str) -> (f64, [String; 3], Document) {
    let said_of = |name: &str, value: &str| if value.is_empty() { String::new() } else { format!(r#"{name}="{value}""#) };
    let more = format!("{} {}", said_of("draw:textarea-vertical-align", vertical), said_of("draw:textarea-horizontal-align", horizontal));
    let doc = read(common, &style(parent, &graphic(&more), DOWN), &v100(Kind::Custom));
    let shape = only(&doc);
    (value_of(shape, "VerticalAlign"), along(shape), doc)
}

#[test]
fn odg_down_words_read_their_own_alignments_as_they_stand_on_the_page() {
    let limited = format!("MIN(Height,{T})");
    let top = [limited.clone(), "Height*1".to_owned(), "TxtHeight*1".to_owned()];
    let middle = [limited.clone(), "-".to_owned(), "-".to_owned()];
    let bottom = [limited.clone(), "Height*0".to_owned(), "TxtHeight*0".to_owned()];
    let nothing = ["-".to_owned(), "-".to_owned(), "-".to_owned()];
    let rows = [
        ("top", "right", 0.0, &top),
        ("top", "center", 1.0, &top),
        ("top", "left", 2.0, &top),
        ("middle", "right", 0.0, &middle),
        ("bottom", "justify", 2.0, &bottom),
        ("justify", "center", 1.0, &nothing),
    ];
    for (vertical, horizontal, align, cells) in rows {
        let (got, got_cells, doc) = placed("", "", vertical, horizontal);
        assert_eq!(got, align, "{vertical}/{horizontal}");
        assert_eq!(&got_cells, cells, "{vertical}/{horizontal}");
        let shape = only(&doc);
        if cells[0] != "-" {
            // The reader has no fonts: the cells hold the values of the shape's own area.
            close(num(cell(shape, "TxtHeight")), cm(6.0));
        }
        if vertical == "top" {
            close(num(cell(shape, "TxtPinY")), cm(6.0));
            close(num(cell(shape, "TxtLocPinY")), cm(6.0));
        }
        if vertical == "bottom" {
            close(num(cell(shape, "TxtPinY")), 0.0);
            close(num(cell(shape, "TxtLocPinY")), 0.0);
        }
    }
}

#[test]
fn odg_down_words_turn_the_alignments_that_they_inherit() {
    let parent = r#"<style:style style:name="Base" style:family="graphic"><style:graphic-properties draw:textarea-vertical-align="bottom" draw:textarea-horizontal-align="left"/></style:style>"#;
    let of_base = r#" style:parent-style-name="Base""#;
    let bottom = [format!("MIN(Height,{T})"), "Height*0".to_owned(), "TxtHeight*0".to_owned()];
    let (align, cells, _) = placed(parent, of_base, "", "");
    assert_eq!((align, cells), (2.0, bottom.clone()));
    let (align, cells, _) = placed(parent, of_base, "", "center");
    assert_eq!((align, cells), (1.0, bottom.clone()));
    // Each of the two is looked up by itself.
    let top = [format!("MIN(Height,{T})"), "Height*1".to_owned(), "TxtHeight*1".to_owned()];
    let (align, cells, _) = placed(parent, of_base, "top", "");
    assert_eq!((align, cells), (2.0, top));
    // Said nowhere, the columns start at the right and no place is stated.
    let (align, cells, _) = placed("", "", "", "");
    assert_eq!((align, cells), (0.0, ["-".to_owned(), "-".to_owned(), "-".to_owned()]));
    let middle =
        r#"<style:default-style style:family="graphic"><style:graphic-properties draw:textarea-vertical-align="middle"/></style:default-style>"#;
    let (align, _, _) = placed(middle, "", "", "");
    assert_eq!(align, 1.0, "a default style that says middle");
}

#[test]
fn odg_down_words_pass_over_the_default_styles_horizontal_alignment_in_a_file_with_no_standard_style() {
    let left = r#"<style:default-style style:family="graphic"><style:graphic-properties draw:textarea-horizontal-align="left" draw:textarea-vertical-align="bottom"/></style:default-style>"#;
    let (align, cells, _) = placed(left, "", "", "");
    assert_eq!(align, 2.0, "the vertical one counts");
    assert_eq!(cells, ["-", "-", "-"].map(str::to_owned), "the horizontal one does not");
    let standard = format!(r#"{left}<style:style style:name="standard" style:family="graphic"/>"#);
    let (_, cells, _) = placed(&standard, "", "", "");
    assert_eq!(cells[1], "Height*0", "with a style `standard` it counts");
}

/// What the three cells of a 3 cm by 4 cm shape of `kind` say, whose style has `graphic` in place of the wrap and grow attributes and says `vertical` for the
/// alignment along the columns, with the words of V104.
fn one_column(kind: Kind, flags: &str, vertical: &str) -> [String; 3] {
    let along_said = if vertical.is_empty() { String::new() } else { format!(r#"draw:textarea-vertical-align="{vertical}""#) };
    let s = format!(r#"draw:stroke="none" draw:fill="none" {PADDINGS} draw:textarea-horizontal-align="right" {flags} {along_said}"#);
    let shape = element(kind, (3, 4), "", "", &paragraphs(&["Alpha beta gamma delta epsilon"], ""));
    let doc = read("", &style("", &s, DOWN), &shape);
    along(only(&doc))
}

#[test]
fn odg_down_words_that_keep_to_one_column_are_as_long_as_they_are() {
    let off = r#"draw:auto-grow-height="false" draw:auto-grow-width="false""#;
    let wrap = format!(r#"fo:wrap-option="wrap" {off}"#);
    let no_wrap = format!(r#"fo:wrap-option="no-wrap" {off}"#);
    let shrink = format!(r#"fo:wrap-option="wrap" draw:fit-to-size="shrink-to-fit" {off}"#);
    let fitted = format!(r#"fo:wrap-option="wrap" draw:fit-to-size="true" {off}"#);
    let grows_high = r#"fo:wrap-option="wrap" draw:auto-grow-height="true" draw:auto-grow-width="false""#.to_owned();
    let grows_wide = r#"fo:wrap-option="wrap" draw:auto-grow-height="false" draw:auto-grow-width="true""#.to_owned();
    let limited = format!("MIN(Height,{T})");
    let at_least = format!("MAX(Height,{T})");
    let height = "MIN(MAX(Height,TEXTWIDTH(TheText)),".to_owned() + T + ")";
    let rows: [(Kind, &str, &str, &str); 12] = [
        (Kind::Custom, &wrap, "", "-"),
        (Kind::Custom, &wrap, "top", &limited),
        (Kind::Custom, &no_wrap, "", &at_least),
        (Kind::Custom, &no_wrap, "top", T),
        (Kind::Custom, &no_wrap, "bottom", T),
        (Kind::Rect, &wrap, "", &at_least),
        (Kind::Rect, &shrink, "", "-"),
        (Kind::Custom, &fitted, "top", "-"),
        (Kind::TextBox, &wrap, "top", &limited),
        (Kind::TextBox, &grows_high, "top", &height),
        (Kind::TextBox, &grows_high, "", "MAX(Height,TEXTWIDTH(TheText))"),
        (Kind::TextBox, &grows_wide, "top", &limited),
    ];
    for (kind, flags, vertical, height) in rows {
        assert_eq!(one_column(kind, flags, vertical)[0], height, "{kind:?} {flags} {vertical}");
    }
}

#[test]
fn odg_down_words_of_a_shape_with_uneven_paddings_are_measured_with_its_own_margins() {
    let paddings = r#"fo:padding-top="0.5cm" fo:padding-bottom="0.3cm" fo:padding-left="0.1cm" fo:padding-right="0.2cm""#;
    let s = format!(
        r#"draw:stroke="none" draw:fill="none" fo:wrap-option="no-wrap" {paddings} draw:textarea-horizontal-align="right" draw:textarea-vertical-align="middle""#
    );
    let shape = element(Kind::Custom, (3, 4), "", "", &paragraphs(&["Alpha beta"], ""));
    let doc = read("", &style("", &s, DOWN), &shape);
    let read = only(&doc);
    assert!(same_margins(margins(read), [0.1, 0.2, 0.3, 0.5]), "{:?}", margins(read));
    assert_eq!(along(read), [T.to_owned(), "-".to_owned(), "-".to_owned()]);
}

/// The shape placed `vertical`/`horizontal`, with `geometry` on a custom shape's geometry and `more` on the element.
fn framed(geometry: &str, more: &str, vertical: &str, horizontal: &str) -> Document {
    let aligned = format!(r#"draw:textarea-vertical-align="{vertical}" draw:textarea-horizontal-align="{horizontal}""#);
    let shape = element(Kind::Custom, (4, 6), more, geometry, &paragraphs(&["Alpha beta", "gamma"], ""));
    read("", &style("", &graphic(&aligned), DOWN), &shape)
}

#[test]
fn odg_down_words_are_measured_in_the_text_area_and_mirrors_change_nothing_in_the_formulas() {
    let area = r#"draw:text-areas="5400 5400 16200 21600""#;
    let doc = framed(area, "", "top", "right");
    let read = only(&doc);
    let limited = format!("MIN(Height*((21600)-(5400))/21600,{T})");
    assert_eq!(along(read), [limited, "Height*(1-((5400)-0)/21600)".to_owned(), "TxtHeight*1".to_owned()]);
    close(num(cell(read, "TxtHeight")), cm(4.5));
    close(num(cell(read, "TxtPinY")), cm(4.5));
    close(num(cell(read, "TxtLocPinY")), cm(4.5));
    let low = framed(r#"draw:text-areas="5400 0 16200 16200""#, "", "bottom", "left");
    assert_eq!(said(only(&low), "TxtPinY"), "Height*(1-((16200)-0)/21600)");
    assert_eq!(said(only(&low), "TxtLocPinY"), "TxtHeight*0");
    let first_row = [format!("MIN(Height,{T})"), "Height*1".to_owned(), "TxtHeight*1".to_owned()];
    for (name, geometry, turned, local) in [
        ("upright", "", false, "TxtHeight*1"),
        // A mirror up and down mirrors the whole block with the shape, so its own pin is at the block's other edge: the pin on the shape stays.
        ("mirrored up", r#"draw:mirror-vertical="true""#, true, "TxtHeight*0"),
        ("mirrored across", r#"draw:mirror-horizontal="true""#, false, "TxtHeight*1"),
    ] {
        let doc = framed(geometry, "", "top", "right");
        let read = only(&doc);
        assert_eq!(along(read), [first_row[0].clone(), first_row[1].clone(), local.to_owned()], "{name}");
        let angle = cell(read, "TxtAngle").map_or(0.0, |c| num(Some(c)));
        assert_eq!((angle - std::f64::consts::PI).abs() < 1e-9, turned, "{name}: {angle}");
    }
    let rotated = framed("", r#"draw:transform="rotate(0.523598775598299) translate(2cm 2cm)""#, "top", "right");
    assert_eq!(along(only(&rotated)), first_row, "turned by 30 degrees");
}

#[test]
fn odg_down_words_of_a_line_and_a_connector_get_the_direction_alone() {
    let s = style("", &graphic(""), DOWN);
    let words = paragraphs(&["Alpha beta"], "");
    for element in [
        format!(r#"<draw:line draw:style-name="S" svg:x1="2cm" svg:y1="2cm" svg:x2="8cm" svg:y2="2cm">{words}</draw:line>"#),
        format!(
            r#"<draw:connector draw:style-name="S" draw:type="line" svg:x1="2cm" svg:y1="3cm" svg:x2="8cm" svg:y2="3cm">{words}</draw:connector>"#
        ),
    ] {
        let doc = read("", &s, &element);
        let shape = only(&doc);
        assert_eq!(value_of(shape, "TextDirection"), 1.0);
        assert!(same_margins(margins(shape), [0.5, 0.2, 0.3, 0.4]), "{:?}", margins(shape));
        assert_eq!(along(shape), ["-", "-", "-"]);
    }
}

#[test]
fn odg_down_words_beside_them_a_level_shape_of_the_same_style_keeps_every_cell() {
    let level = style("", &graphic(r#"draw:textarea-vertical-align="middle""#), r#"style:writing-mode="lr-tb""#);
    for kind in KINDS {
        let doc = read("", &level, &v100(kind));
        let shape = only(&doc);
        assert!(same_margins(margins(shape), [0.5, 0.2, 0.3, 0.4]), "{kind:?}: {:?}", margins(shape));
        assert_eq!(num(cell(shape, "VerticalAlign")), 1.0, "{kind:?}");
        assert!(cell(shape, "TextDirection").is_none(), "{kind:?}");
        assert_eq!(along(shape), ["-", "-", "-"], "{kind:?}");
    }
}
