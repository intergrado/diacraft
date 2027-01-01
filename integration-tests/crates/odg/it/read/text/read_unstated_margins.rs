//! The margins of a shape with words whose styles leave a padding out: 0 where the chain of the shape comes to a common
//! graphic style, and 0.25 cm left and right and 0.125 cm top and bottom where it comes to none. The default graphic style counts only in the first case.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, ShapeRef, SheetRef};

use crate::support::drawing::{Drawing, only};

const SIDE: f64 = 0.25 / 2.54;
const END: f64 = 0.125 / 2.54;
const HALF: f64 = 0.5 / 2.54;
const ONE: f64 = 1.0 / 2.54;
/// The margin of a new drawing of DiaCraft's own.
const DIACRAFT: f64 = 4.0 / 72.0;

/// `TopMargin`, `BottomMargin`, `LeftMargin` and `RightMargin` of a shape whose chain reaches no common style.
const NONE_REACHED: [f64; 4] = [END, END, SIDE, SIDE];
const REACHED: [f64; 4] = [0.0; 4];

const AT: &str = r#"svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="6cm""#;
const BOX: &str = r#"svg:viewBox="0 0 4000 6000""#;
const WORDS: &str = "<text:p>Alpha beta</text:p>";

const DEFAULT: &str = r#"<style:default-style style:family="graphic"><style:graphic-properties/></style:default-style>"#;
const DEFAULT_TOP: &str = r#"<style:default-style style:family="graphic"><style:graphic-properties fo:padding-top="0.5cm"/></style:default-style>"#;
const STANDARD: &str = r#"<style:style style:name="standard" style:family="graphic"><style:graphic-properties draw:stroke="solid"/></style:style>"#;
const OTHER: &str = r#"<style:style style:name="Other" style:family="graphic"><style:graphic-properties draw:stroke="solid"/></style:style>"#;

const B: &str = r#"draw:style-name="B""#;

/// The automatic graphic style `B` with `parent` (an attribute or nothing) and `graphic` properties.
fn auto(parent: &str, graphic: &str) -> String {
    format!(r#"<style:style style:name="B" style:family="graphic"{parent}><style:graphic-properties {graphic}/></style:style>"#)
}

fn on(parent: &str) -> String {
    format!(r#" style:parent-style-name="{parent}""#)
}

/// A custom shape of the whole frame that names `style` (or none) and holds `body`.
fn custom(style: &str, body: &str) -> String {
    format!(
        r#"<draw:custom-shape {style} {AT}>{body}<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#
    )
}

fn read(common: &str, style: &str, shape: &str) -> Document {
    Drawing::a4().common(common).auto(style).page(shape).read().0
}

/// What the shape shows for `TopMargin`, `BottomMargin`, `LeftMargin` and `RightMargin`, its own cell or what its style sheets give.
fn margins(doc: &Document) -> [f64; 4] {
    let page = Owner::Page(doc.pages.get(0).unwrap().id);
    let path = SheetRef::Shape(ShapeRef { owner: page, path: vec![0] });
    ["TopMargin", "BottomMargin", "LeftMargin", "RightMargin"].map(|name| {
        let found = Resolver::new(doc).resolve(&path, &CellAddr::direct(name)).expect(name);
        found.value.cell.and_then(|cell| cell.value.as_ref()?.number()).expect(name)
    })
}

#[track_caller]
fn same(made: [f64; 4], expected: [f64; 4], what: &str) {
    for (i, (made_side, expected_side)) in made.iter().zip(expected).enumerate() {
        assert!((made_side - expected_side).abs() < 1e-6, "{what}: side {i}: {made:?} and not {expected:?}");
    }
}

/// The four shapes of the table: on the parent `Other`, on no parent, naming no style, and on a parent that is not in the file.
fn chains() -> [(&'static str, String, String); 4] {
    [
        ("on Other", auto(&on("Other"), ""), custom(B, WORDS)),
        ("no parent", auto("", ""), custom(B, WORDS)),
        ("no style", String::new(), custom("", WORDS)),
        ("a parent not in the file", auto(&on("Gone"), ""), custom(B, WORDS)),
    ]
}

#[test]
fn odg_unstated_margins_of_a_file_with_nothing_or_only_a_default_style_are_libreoffices() {
    for common in ["", DEFAULT] {
        for (what, style, shape) in chains() {
            same(margins(&read(common, &style, &shape)), NONE_REACHED, &format!("{common} {what}"));
        }
    }
}

#[test]
fn odg_unstated_margins_are_none_where_the_chain_reaches_standard() {
    for (what, style, shape) in chains() {
        same(margins(&read(STANDARD, &style, &shape)), REACHED, what);
    }
}

#[test]
fn odg_unstated_margins_in_a_file_with_another_common_style_are_none_only_on_it() {
    let [on_other, no_parent, no_style, missing] = chains();
    same(margins(&read(OTHER, &on_other.1, &on_other.2)), REACHED, on_other.0);
    for (what, style, shape) in [no_parent, no_style, missing] {
        same(margins(&read(OTHER, &style, &shape)), NONE_REACHED, what);
    }
}

#[test]
fn odg_unstated_margins_of_a_drawing_with_a_default_padding_take_it_only_past_a_common_style() {
    for (what, common, style) in
        [("on Other", format!("{DEFAULT_TOP}{OTHER}"), on("Other")), ("standard", format!("{DEFAULT_TOP}{STANDARD}"), String::new())]
    {
        same(margins(&read(&common, &auto(&style, ""), &custom(B, WORDS))), [HALF, 0.0, 0.0, 0.0], what);
    }
    for style in [String::new(), on("Gone")] {
        same(margins(&read(DEFAULT_TOP, &auto(&style, ""), &custom(B, WORDS))), NONE_REACHED, &style);
    }
}

#[test]
fn odg_unstated_margins_leave_the_sides_the_shape_names_and_give_the_others() {
    let one_side = auto("", r#"fo:padding-left="1cm""#);
    same(margins(&read("", &one_side, &custom(B, WORDS))), [END, END, ONE, SIDE], "left");
    same(margins(&read(STANDARD, &one_side, &custom(B, WORDS))), [0.0, 0.0, ONE, 0.0], "left, standard");
    let all = auto("", r#"fo:padding="1cm""#);
    same(margins(&read("", &all, &custom(B, WORDS))), [ONE; 4], "padding");
    let parent_names = OTHER.replace(r#"draw:stroke="solid""#, r#"draw:stroke="solid" fo:padding-top="1cm""#);
    same(margins(&read(&parent_names, &auto(&on("Other"), ""), &custom(B, WORDS))), [ONE, 0.0, 0.0, 0.0], "a parent");
}

#[test]
fn odg_unstated_margins_take_the_padding_of_standard_where_the_chain_goes_on_to_it() {
    let named = STANDARD.replace(r#"draw:stroke="solid""#, r#"fo:padding-left="1cm""#);
    for (what, style) in [("no parent", String::new()), ("a parent not in the file", on("Gone"))] {
        same(margins(&read(&named, &auto(&style, ""), &custom(B, WORDS))), [0.0, 0.0, ONE, 0.0], what);
    }
    let other = format!("{OTHER}{named}");
    same(margins(&read(&other, &auto(&on("Other"), ""), &custom(B, WORDS))), REACHED, "a chain that ends in Other");
}

/// The kinds of shape whose words have margins of their own, each holding `body` and naming `B`.
fn every_kind(body: &str) -> [(&'static str, String); 6] {
    [
        ("text box", format!(r#"<draw:frame {B} {AT}><draw:text-box>{body}</draw:text-box></draw:frame>"#)),
        ("custom", custom(B, body)),
        ("rect", format!(r#"<draw:rect {B} {AT}>{body}</draw:rect>"#)),
        ("ellipse", format!(r#"<draw:ellipse {B} {AT}>{body}</draw:ellipse>"#)),
        ("path", format!(r#"<draw:path {B} {AT} {BOX} svg:d="M0 0L4000 0 4000 6000Z">{body}</draw:path>"#)),
        ("polygon", format!(r#"<draw:polygon {B} {AT} {BOX} draw:points="0,0 4000,0 4000,6000">{body}</draw:polygon>"#)),
    ]
}

/// The margin cells that the shape holds of its own.
fn own_cells(doc: &Document) -> usize {
    only(doc).sheet.cells.keys().filter(|name| name.as_str().ends_with("Margin")).count()
}

#[test]
fn odg_unstated_margins_are_the_same_for_every_kind_of_shape_with_words() {
    for (common, expected) in [("", NONE_REACHED), (STANDARD, REACHED)] {
        for (kind, shape) in every_kind(WORDS) {
            same(margins(&read(common, &auto("", ""), &shape)), expected, &format!("{common} {kind}"));
        }
    }
}

#[test]
fn odg_unstated_margins_give_a_line_and_a_connector_no_cell_of_their_own() {
    let ends = r#"svg:x1="2cm" svg:y1="2cm" svg:x2="8cm" svg:y2="2cm""#;
    for element in ["line", "connector"] {
        let shape = format!(r#"<draw:{element} {B} {ends}>{WORDS}</draw:{element}>"#);
        assert_eq!(own_cells(&read("", &auto("", ""), &shape)), 0, "{element}");
    }
}

#[test]
fn odg_unstated_margins_of_a_chain_that_comes_to_another_common_style_do_not_go_on_to_standard() {
    let gone = OTHER.replace(r#"style:family="graphic""#, r#"style:family="graphic" style:parent-style-name="Gone""#);
    let named = STANDARD.replace(r#"draw:stroke="solid""#, r#"fo:padding-left="1cm""#);
    same(margins(&read(&format!("{gone}{named}"), &auto(&on("Other"), ""), &custom(B, WORDS))), REACHED, "Other on a parent that is not there");
}

#[test]
fn odg_unstated_margins_of_words_that_run_down_turn_with_them() {
    let down = r#"<style:style style:name="B" style:family="graphic"><style:graphic-properties/><style:paragraph-properties style:writing-mode="tb-rl"/></style:style>"#;
    let shape = custom(B, WORDS);
    same(margins(&read("", down, &shape)), [SIDE, SIDE, END, END], "no styles");
    same(margins(&read(STANDARD, down, &shape)), REACHED, "standard");
    let default_left = DEFAULT_TOP.replace("fo:padding-top=\"0.5cm\"", "fo:padding-left=\"1cm\"");
    same(margins(&read(&format!("{default_left}{STANDARD}"), down, &shape)), [ONE, 0.0, 0.0, 0.0], "a default padding");
}

#[test]
fn odg_unstated_margins_give_no_cell_to_a_shape_without_words_or_one_that_diacraft_drew() {
    let drawn =
        r#"<style:style style:name="B" style:family="graphic"><style:graphic-properties diacraft:version="1" diacraft:master="2"/></style:style>"#;
    assert_eq!(own_cells(&read("", &auto("", ""), &custom(B, "<text:p/>"))), 0, "no words");
    let ours = read("", drawn, &custom(B, WORDS));
    same(margins(&ours), [DIACRAFT; 4], "drawn");
}
