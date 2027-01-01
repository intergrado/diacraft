//! Which words of a shape are read as staying on one line, and where the line stands across: the cells `TxtWidth`, `TxtPinX` and `TxtLocPinX`, as
//! formulas with the value of the shape's own area, which the engine works out when it opens the file.

use diacraft_doc::{Shape, TextPart};

use crate::support::drawing::{Drawing, cell, close, cm, formula, num, only, shape};

/// The words of the vectors, 6.05 cm wide in Liberation Sans 12 pt.
const WORDS: &str = "Alpha beta gamma delta epsilon";

/// The width of the words on one line.
const T: &str = "TEXTWIDTH(TheText)";

/// The common graphic style `standard`, which says nothing of the words.
const STANDARD: &str = r#"<style:style style:name="standard" style:family="graphic"/>"#;

/// The padding of the vectors and the frame that does not grow.
const PADDING: &str = r#"fo:padding-left="0.3cm" fo:padding-right="0.1cm" draw:auto-grow-height="false""#;

/// The automatic graphic style `gr1` with the parent `standard`: its graphic properties, and its paragraph properties.
fn style(graphic: &str, paragraph: &str) -> String {
    style_of(r#" style:parent-style-name="standard""#, graphic, paragraph)
}

/// The automatic graphic style `gr1` with `parent`, an attribute or nothing.
fn style_of(parent: &str, graphic: &str, paragraph: &str) -> String {
    format!(
        r#"<style:style style:name="gr1" style:family="graphic"{parent}><style:graphic-properties {graphic}/><style:paragraph-properties {paragraph}/></style:style>"#
    )
}

/// A paragraph of the words, in the paragraph style `P1`.
fn words(text: &str) -> String {
    format!(r#"<text:p text:style-name="P1">{text}</text:p>"#)
}

/// A custom shape of 4 cm by 2 cm that is its frame, with `more` on its geometry and the words `text`.
fn custom(more: &str, text: &str) -> String {
    format!(
        r#"<draw:custom-shape draw:style-name="gr1" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="2cm">{}<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" {more} draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#,
        words(text)
    )
}

/// The drawing of one page with `gr1` and the shapes.
fn drawing(gr1: &str, shapes: &str) -> Drawing {
    Drawing::a4()
        .common(STANDARD)
        .auto(gr1)
        .auto(r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"#)
        .page(shapes)
}

/// The three cells of the block, as formulas.
fn block(shape: &Shape) -> [Option<&str>; 3] {
    ["TxtWidth", "TxtPinX", "TxtLocPinX"].map(|name| formula(cell(shape, name)))
}

/// The three cells of the only shape of a drawing.
fn block_of(gr1: &str, shapes: &str) -> [Option<String>; 3] {
    let (doc, _) = drawing(gr1, shapes).read();
    let read = only(&doc);
    for name in ["TxtWidth", "TxtPinX", "TxtLocPinX"] {
        assert_eq!(cell(read, name).is_some(), formula(cell(read, name)).is_some(), "{name} is a formula where it is a cell");
    }
    block(read).map(|text| text.map(str::to_owned))
}

/// The same as a list of what each cell says, "-" for no cell.
fn said(gr1: &str, shapes: &str) -> [String; 3] {
    block_of(gr1, shapes).map(|text| text.unwrap_or_else(|| "-".to_owned()))
}

/// The width of a block that is at least as wide as `area`.
fn at_least(area: &str) -> String {
    format!("MAX({area},{T})")
}

#[test]
fn odg_word_block_of_a_shape_that_does_not_wrap_starts_at_its_left() {
    let no_wrap = format!(r#"{PADDING} fo:wrap-option="no-wrap""#);
    let (doc, _) = drawing(&style(&no_wrap, ""), &custom("", WORDS)).read();
    let read = only(&doc);
    assert_eq!(block(read), [Some("MAX(Width,TEXTWIDTH(TheText))"), Some("Width*0"), Some("TxtWidth*0")]);
    // The reader has no fonts: the cells hold the values of the shape's own area.
    close(num(cell(read, "TxtWidth")), cm(4.0));
    close(num(cell(read, "TxtPinX")), 0.0);
    close(num(cell(read, "TxtLocPinX")), 0.0);
    // The height, the upright pin and the turn are not touched.
    for name in ["TxtHeight", "TxtPinY", "TxtLocPinY", "TxtAngle"] {
        assert!(cell(read, name).is_none(), "{name}");
    }
}

#[test]
fn odg_word_block_hangs_over_as_the_shapes_own_alignment_says() {
    let no_wrap = format!(r#"{PADDING} fo:wrap-option="no-wrap""#);
    // The alignment of the shape's graphic style centres the block.
    assert_eq!(said(&style(&no_wrap, r#"fo:text-align="center""#), &custom("", WORDS)), [at_least("Width").as_str(), "-", "-"]);
    // That of the paragraph's own style does not count (`P1` is centred in every drawing here).
    assert_eq!(said(&style(&no_wrap, ""), &custom("", WORDS)), [at_least("Width").as_str(), "Width*0", "TxtWidth*0"]);
    // That of the paragraph style the shape names does.
    let named = custom("", WORDS).replacen("svg:x=", r#"draw:text-style-name="P1" svg:x="#, 1);
    assert_eq!(said(&style(&no_wrap, ""), &named), [at_least("Width").as_str(), "-", "-"]);
}

/// A common paragraph style that the shape names does not place the line, nor does a common parent of an automatic one.
#[test]
fn odg_word_block_of_a_common_paragraph_style_the_shape_names_starts_at_its_left() {
    let no_wrap = format!(r#"{PADDING} fo:wrap-option="no-wrap""#);
    let centred = r#"<style:paragraph-properties fo:text-align="center"/></style:style>"#;
    let common = format!(r#"<style:style style:name="Pc" style:family="paragraph">{centred}"#);
    let child = r#"<style:style style:name="Pk" style:family="paragraph" style:parent-style-name="Pc"/>"#;
    for name in ["Pc", "Pk"] {
        let shape = custom("", WORDS).replacen("svg:x=", &format!(r#"draw:text-style-name="{name}" svg:x="#), 1);
        let (doc, _) = drawing(&style(&no_wrap, ""), &shape).common(&common).auto(child).read();
        assert_eq!(block(only(&doc)), [Some(at_least("Width").as_str()), Some("Width*0"), Some("TxtWidth*0")], "{name}");
    }
}

#[test]
fn odg_word_block_of_a_shape_that_wraps_has_no_cell() {
    assert_eq!(said(&style(&format!(r#"{PADDING} fo:wrap-option="wrap""#), ""), &custom("", WORDS)), ["-", "-", "-"]);
}

#[test]
fn odg_word_block_stands_where_the_style_places_it() {
    let placed = |wrap: &str, place: &str| style(&format!(r#"{PADDING} fo:wrap-option="{wrap}" draw:textarea-horizontal-align="{place}""#), "");
    assert_eq!(said(&placed("no-wrap", "left"), &custom("", WORDS)), [T, "Width*0", "TxtWidth*0"]);
    assert_eq!(said(&placed("no-wrap", "center"), &custom("", WORDS)), [T, "-", "-"]);
    assert_eq!(said(&placed("no-wrap", "right"), &custom("", WORDS)), [T, "Width*1", "TxtWidth*1"]);
    assert_eq!(said(&placed("no-wrap", "right"), &custom("", "Al")), [T, "Width*1", "TxtWidth*1"]);
    assert_eq!(said(&placed("no-wrap", "justify"), &custom("", WORDS)), [at_least("Width").as_str(), "Width*0", "TxtWidth*0"]);
    // Words that break are placed too, in a block no wider than their area.
    assert_eq!(said(&placed("wrap", "right"), &custom("", WORDS)), ["MIN(Width,TEXTWIDTH(TheText))", "Width*1", "TxtWidth*1"]);
    // The pins hold the values of the area.
    let (doc, _) = drawing(&placed("no-wrap", "right"), &custom("", WORDS)).read();
    close(num(cell(only(&doc), "TxtPinX")), cm(4.0));
    close(num(cell(only(&doc), "TxtLocPinX")), cm(4.0));
}

#[test]
fn odg_word_block_of_a_mirrored_shape_turns_over_with_its_area() {
    let left = style(&format!(r#"{PADDING} fo:wrap-option="no-wrap" draw:textarea-horizontal-align="left""#), "");
    let across = r#"draw:mirror-horizontal="true""#;
    let both = r#"draw:mirror-horizontal="true" draw:mirror-vertical="true""#;
    // The block is mirrored with the shape left to right, so its own pin takes the other edge then.
    assert_eq!(said(&left, &custom(across, WORDS)), [T, "Width*1", "TxtWidth*1"]);
    assert_eq!(said(&left, &custom(r#"draw:mirror-vertical="true""#, WORDS)), [T, "Width*1", "TxtWidth*0"]);
    assert_eq!(said(&left, &custom(both, WORDS)), [T, "Width*0", "TxtWidth*1"]);
}

#[test]
fn odg_word_block_of_a_shape_that_grows_hangs_over_on_both_sides() {
    let grows = style(r#"fo:wrap-option="no-wrap" draw:auto-grow-height="true""#, "");
    assert_eq!(said(&grows, &custom("", WORDS)), [T, "-", "-"]);
    // Growing is what a custom shape does that says nothing of it.
    assert_eq!(said(&style(r#"fo:wrap-option="no-wrap""#, ""), &custom("", WORDS)), [T, "-", "-"]);
}

#[test]
fn odg_word_block_is_measured_in_the_text_area() {
    let no_wrap = style(&format!(r#"{PADDING} fo:wrap-option="no-wrap""#), "");
    let areas = r#"draw:text-areas="5400 0 16200 21600""#;
    let (doc, _) = drawing(&no_wrap, &custom(areas, WORDS)).read();
    let read = only(&doc);
    assert_eq!(block(read), [Some("MAX(Width*((16200)-(5400))/21600,TEXTWIDTH(TheText))"), Some("Width*((5400)-0)/21600"), Some("TxtWidth*0")]);
    close(num(cell(read, "TxtWidth")), cm(2.0));
    close(num(cell(read, "TxtPinX")), cm(1.0));
    assert_eq!(formula(cell(read, "TxtHeight")), Some("Height*((21600)-(0))/21600"));
    assert_eq!(formula(cell(read, "TxtPinY")), Some("Height*(1-(((0)+(21600))/2-0)/21600)"));
    let mirrored = custom(&format!(r#"{areas} draw:mirror-horizontal="true""#), WORDS);
    assert_eq!(said(&no_wrap, &mirrored)[1], "Width*((16200)-0)/21600");
    // A block in the middle keeps the pin the area gives, and one that breaks and is placed nowhere is the area itself.
    let centred = style(&format!(r#"{PADDING} fo:wrap-option="no-wrap" draw:textarea-horizontal-align="center""#), "");
    assert_eq!(said(&centred, &custom(areas, WORDS)), [T, "Width*(((5400)+(16200))/2-0)/21600", "-"]);
    let wraps = style(&format!(r#"{PADDING} fo:wrap-option="wrap""#), "");
    assert_eq!(said(&wraps, &custom(areas, WORDS)), ["Width*((16200)-(5400))/21600", "Width*(((5400)+(16200))/2-0)/21600", "-"]);
}

/// The default graphic style with `graphic` as its properties.
fn default_style(graphic: &str) -> String {
    format!(r#"<style:default-style style:family="graphic"><style:graphic-properties {graphic}/></style:default-style>"#)
}

/// Whether the words of a custom shape whose style has `parent` stay on one line, with the common styles `common`.
fn stays(common: &str, parent: &str) -> bool {
    let (doc, _) = Drawing::a4().common(common).auto(&style_of(parent, PADDING, "")).page(&custom("", WORDS)).read();
    let block = block(only(&doc));
    assert!(block.iter().all(Option::is_some) || block.iter().all(Option::is_none), "all three cells or none: {block:?}");
    block[0].is_some()
}

#[test]
fn odg_word_block_follows_the_chain_of_the_wrap_option() {
    let of_standard = r#" style:parent-style-name="standard""#;
    let silent = default_style(r#"draw:stroke="none""#);
    let no_wrap = default_style(r#"fo:wrap-option="no-wrap""#);
    assert!(!stays(&format!("{silent}{STANDARD}"), of_standard), "a default style that says nothing");
    assert!(stays(&format!("{no_wrap}{STANDARD}"), of_standard), "a default style that says no-wrap");
    assert!(stays(STANDARD, of_standard), "no default style");
    let wraps = r#"<style:style style:name="standard" style:family="graphic"><style:graphic-properties fo:wrap-option="wrap"/></style:style>"#;
    let base = r#"<style:style style:name="Base" style:family="graphic"/>"#;
    let common = format!("{no_wrap}{wraps}{base}");
    assert!(!stays(&common, ""), "a style with no parent goes on to the style `standard`");
    assert!(!stays(&common, of_standard), "its parent is `standard`");
    assert!(!stays(&common, r#" style:parent-style-name="Nowhere""#), "its parent is not in the file");
    assert!(stays(&common, r#" style:parent-style-name="Base""#), "a chain that ends in another common style does not pass `standard`");
    // A file with no style `standard`: the one LibreOffice puts in its place breaks the words.
    assert!(!stays(&no_wrap, ""), "no style `standard`");
}

/// A plain shape's element with the words in it.
fn plain(element: &str, more: &str) -> String {
    format!(
        r#"<draw:{element} draw:style-name="gr1" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="2cm" {more}>{}</draw:{element}>"#,
        words(WORDS)
    )
}

#[test]
fn odg_word_block_of_a_plain_shape_never_breaks() {
    let one_line = [at_least("Width"), "Width*0".to_owned(), "TxtWidth*0".to_owned()];
    let points = r#"svg:viewBox="0 0 4000 2000" draw:points="0,0 4000,0 4000,2000 0,2000""#;
    let path = r#"svg:viewBox="0 0 4000 2000" svg:d="M0 0H4000V2000H0Z""#;
    let regular = r#"draw:corners="6" draw:concave="false""#;
    for (element, more) in
        [("rect", ""), ("ellipse", ""), ("circle", ""), ("polygon", points), ("polyline", points), ("path", path), ("regular-polygon", regular)]
    {
        assert_eq!(said(&style(r#"fo:wrap-option="wrap""#, ""), &plain(element, more)), one_line, "{element}");
        // Words that are shrunk into the shape break at its width.
        assert_eq!(said(&style(r#"draw:fit-to-size="shrink-to-fit""#, ""), &plain(element, more)), ["-", "-", "-"], "{element}, shrunk");
        // Words that are stretched over it are left as they are.
        assert_eq!(said(&style(r#"draw:fit-to-size="true""#, ""), &plain(element, more)), ["-", "-", "-"], "{element}, stretched");
        assert_eq!(said(&style(r#"draw:fit-to-size="false""#, ""), &plain(element, more)), one_line, "{element}, not fitted");
    }
}

#[test]
fn odg_word_block_of_a_text_box_asks_whether_it_grows_wide() {
    let text_box = format!(
        r#"<draw:frame draw:style-name="gr1" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="2cm"><draw:text-box>{}</draw:text-box></draw:frame>"#,
        words(WORDS)
    );
    let grows = style(r#"draw:auto-grow-width="true""#, "");
    assert_eq!(said(&grows, &text_box), [at_least("Width").as_str(), "-", "-"]);
    assert_eq!(
        said(&style(r#"draw:auto-grow-width="true" draw:fit-to-size="shrink-to-fit""#, ""), &text_box),
        [at_least("Width").as_str(), "-", "-"]
    );
    assert_eq!(said(&style(r#"fo:wrap-option="no-wrap""#, ""), &text_box), ["-", "-", "-"]);
    assert_eq!(said(&style(r#"draw:auto-grow-width="false""#, ""), &text_box), ["-", "-", "-"]);
}

#[test]
fn odg_word_block_soft_page_break_is_no_break() {
    let no_wrap = style(&format!(r#"{PADDING} fo:wrap-option="no-wrap""#), "");
    for shapes in [custom("", "Al<text:soft-page-break/>pha"), plain("rect", "").replace(WORDS, "Al<text:soft-page-break/>pha")] {
        let (doc, _) = drawing(&no_wrap, &shapes).read();
        let parts = only(&doc).text.as_deref().map(|text| text.parts.as_slice()).unwrap_or_default();
        let characters: String = parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect();
        assert_eq!(characters, "Alpha");
    }
}

/// A connector between two points on a diagonal, with the words.
fn connector(x2: f64) -> String {
    format!(
        r#"<draw:connector draw:style-name="gr1" draw:type="line" svg:x1="2cm" svg:y1="2cm" svg:x2="{x2}cm" svg:y2="5cm">{}</draw:connector>"#,
        words(WORDS)
    )
}

#[test]
fn odg_word_block_of_a_connector_is_said_by_its_local_pin() {
    let placed = |place: &str| style(&format!(r#"fo:padding="0cm" draw:textarea-horizontal-align="{place}""#), "");
    let across = "ABS(EndX-BeginX)";
    let width = |shapes: &str, gr1: &str| said(gr1, shapes)[0].clone();
    assert_eq!(width(&connector(5.0), &placed("center")), T);
    let pin = |gr1: &str, shapes: &str| {
        let (doc, _) = drawing(gr1, shapes).read();
        // The pin stays where the label stands: whatever it is, it is no formula of the block's.
        assert_ne!(formula(cell(only(&doc), "TxtPinX")), Some("Width*0"));
        formula(cell(only(&doc), "TxtLocPinX")).map(str::to_owned)
    };
    assert_eq!(pin(&placed("center"), &connector(5.0)), None);
    assert_eq!(pin(&placed("left"), &connector(5.0)).as_deref(), Some("ABS(EndX-BeginX)*0.5"));
    assert_eq!(pin(&placed("right"), &connector(5.0)).as_deref(), Some("TxtWidth-ABS(EndX-BeginX)*0.5"));
    let centred = style(r#"fo:padding="0cm""#, r#"fo:text-align="center""#);
    assert_eq!(width(&connector(5.0), &centred), at_least(across));
    assert_eq!(pin(&centred, &connector(5.0)), None);
    assert_eq!(pin(&style(r#"fo:padding="0cm""#, ""), &connector(5.0)).as_deref(), Some("ABS(EndX-BeginX)*0.5"));
    // The values are those of the box round the path, whichever way it runs.
    for x2 in [5.0, -1.0] {
        let (doc, _) = drawing(&placed("right"), &connector(x2)).read();
        close(num(cell(only(&doc), "TxtWidth")), cm(3.0));
        close(num(cell(only(&doc), "TxtLocPinX")), cm(1.5));
    }
}

#[test]
fn odg_word_block_of_a_line_is_as_long_as_the_line() {
    let line = format!(r#"<draw:line draw:style-name="gr1" svg:x1="2cm" svg:y1="2cm" svg:x2="5cm" svg:y2="5cm">{}</draw:line>"#, words(WORDS));
    let left = style(r#"draw:textarea-horizontal-align="left""#, "");
    assert_eq!(said(&left, &line), [T, "Width*0", "TxtWidth*0"]);
    let (doc, _) = drawing(&left, &line).read();
    close(num(cell(only(&doc), "TxtWidth")), cm(18f64.sqrt()));
}

#[test]
fn odg_word_block_leaves_other_words_as_they_are() {
    let no_wrap = r#"fo:wrap-option="no-wrap""#;
    let none = ["-", "-", "-"];
    // No words.
    assert_eq!(said(&style(no_wrap, ""), &custom("", "")), none);
    // Lines that run down the height.
    assert_eq!(said(&style(&format!(r#"{no_wrap} style:writing-mode="tb-rl""#), ""), &custom("", WORDS)), none);
    // Words stretched over the area.
    for fit in ["true", "all"] {
        assert_eq!(said(&style(&format!(r#"{no_wrap} draw:fit-to-size="{fit}""#), ""), &custom("", WORDS)), none, "{fit}");
    }
    assert_eq!(said(&style(&format!(r#"{no_wrap} draw:fit-to-size="shrink-to-fit""#), ""), &custom("", WORDS)), none);
}

#[test]
fn odg_word_block_of_a_member_of_a_group_is_its_own() {
    let group = format!("<draw:g>{}{}</draw:g>", custom("", WORDS), plain("rect", ""));
    let (doc, _) = drawing(&style(&format!(r#"{PADDING} fo:wrap-option="no-wrap""#), ""), &group).read();
    let read = shape(&doc, 0, 0);
    assert_eq!(read.children.len(), 2);
    for member in read.children.iter() {
        assert_eq!(block(member), [Some("MAX(Width,TEXTWIDTH(TheText))"), Some("Width*0"), Some("TxtWidth*0")]);
    }
}
