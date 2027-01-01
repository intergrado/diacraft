//! The words of a custom shape in a drawing of an older program: where no style says whether they break, the build id in `meta:generator` decides.

use diacraft_doc::Document;
use diacraft_odg::{Limits, read};

use crate::support::drawing::{Drawing, NS, cell, formula, meta, only};

/// The words of the vectors, wider than the shape.
pub(crate) const WORDS: &str = "Alpha beta gamma delta epsilon";

/// The default graphic style that says nothing of the words, and an empty `standard`.
pub(crate) const SILENT: &str = r#"<style:default-style style:family="graphic"><style:graphic-properties/></style:default-style><style:style style:name="standard" style:family="graphic"/>"#;

/// The attribute that keeps words on one line.
const NO_WRAP: &str = r#"fo:wrap-option="no-wrap""#;

/// The attribute that breaks words.
const WRAP: &str = r#"fo:wrap-option="wrap""#;

/// A generator of an OpenOffice.org 3.2 with the build id `id`.
pub(crate) fn old(id: &str) -> String {
    format!("OpenOffice.org/3.2$Linux OpenOffice.org_project/{id}")
}

/// The custom shape named `words`, whose style is `gr1`.
pub(crate) fn words_shape() -> String {
    format!(
        r#"<draw:custom-shape draw:name="words" draw:style-name="gr1" svg:x="2cm" svg:y="2cm" svg:width="3cm" svg:height="2cm"><text:p>{WORDS}</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#
    )
}

/// The automatic graphic style `gr1`: `parent` is an attribute or nothing, `own` its graphic properties.
pub(crate) fn style(parent: &str, own: &str) -> String {
    format!(
        r#"<style:style style:name="gr1" style:family="graphic"{parent}><style:graphic-properties draw:auto-grow-height="false" {own}/></style:style>"#
    )
}

/// A drawing of one custom shape in a file with the common styles `common`, written by `generator`.
fn drawing(generator: Option<&str>, common: &str, parent: &str, own: &str) -> Drawing {
    let mut made = Drawing::a4().common(common).auto(&style(parent, own)).page(&words_shape());
    made.meta = generator.map(meta);
    made
}

/// The attribute that names the parent `name` of `gr1`.
fn based_on(name: &str) -> String {
    format!(r#" style:parent-style-name="{name}""#)
}

/// Whether the words of the only shape stay on one line: a block as wide as the words is then a formula of the shape.
pub(crate) fn one_line(doc: &Document) -> bool {
    let shape = only(doc);
    formula(cell(shape, "TxtWidth")).is_some_and(|text| text.contains("TEXTWIDTH"))
}

/// Whether the words stay on one line in a file with `standard` that says nothing of them, written by `generator`.
fn stays(generator: Option<&str>) -> bool {
    one_line(&drawing(generator, SILENT, &based_on("standard"), "").read().0)
}

/// The flat document of `made`, with `generator` in `office:meta`.
pub(crate) fn flat(made: &Drawing, generator: &str) -> Vec<u8> {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<office:document {NS} office:version=\"1.3\" office:mimetype=\"application/vnd.oasis.opendocument.graphics\"><office:meta><meta:generator>{generator}</meta:generator></office:meta><office:styles>{}</office:styles><office:automatic-styles>{}{}</office:automatic-styles><office:master-styles>{}</office:master-styles><office:body><office:drawing>{}</office:drawing></office:body></office:document>",
        made.common, made.styles_auto, made.auto, made.masters, made.pages
    )
    .into_bytes()
}

#[test]
fn odg_older_program_words_stay_on_one_line() {
    for id in [
        "320m12$Build-9483",
        "300m1$Build-9535",
        "330m1$Build-9000",
        "301m1$Build-99999",
        "600m1$Build-9000",
        "680m18$Build-9161",
        "680m$Build-8825",
        "699m1$Build-1",
        "0320m12$Build-9483",
    ] {
        assert!(stays(Some(&old(id))), "{id}");
    }
}

#[test]
fn odg_older_program_words_break_for_other_ids() {
    for id in [
        "300m1$Build-9536",
        "299m1$Build-9000",
        "331m1$Build-9000",
        "339m1$Build-9000",
        "340m1$Build-9000",
        "341m1$Build-9000",
        "350m1$Build-9000",
        "410m1$Build-9789",
        "599m1$Build-9000",
        "700m1$Build-9000",
        "680$Build-8825",
        "100m1$Build-1",
    ] {
        assert!(!stays(Some(&old(id))), "{id}");
    }
}

#[test]
fn odg_older_program_words_break_for_other_programs() {
    // LibreOffice of today writes a hash and no `$Build-`.
    let modern = "LibreOffice/7.4.2.3$Linux_X86_64 LibreOffice_project/382eef1f22670f7f4118c8c2dd222ec7ad009daf";
    for generator in [Some(modern), Some("DiaCraft/0.3.2"), Some(""), Some("OpenOffice.org 2.0"), None] {
        assert!(!stays(generator), "{generator:?}");
    }
}

#[test]
fn odg_older_program_build_id_needs_its_form() {
    // The product's name does not matter.
    assert!(stays(Some("StarOffice/8$Solaris_Sparc Other_Name/680m5$Build-9011")));
    for generator in [
        // No blank anywhere before it.
        "OpenOffice.org_project/680m5$Build-9011",
        // No slash before the digits.
        "OpenOffice.org 680m5$Build-9011",
        // Upper and lower case differ.
        "a b/680M5$Build-9011",
        "a b/680m5$build-9011",
        // Cut off in the middle of the id.
        "a b/320m12$Build-",
        "a b/320m12$Bu",
        "a b/320m12",
        "a b/320m",
        "a b/",
        // No digits.
        "a b/m1$Build-1",
    ] {
        assert!(!stays(Some(generator)), "{generator}");
    }
}

#[test]
fn odg_older_program_id_is_found_behind_a_long_text_and_no_further() {
    let long = "x".repeat(3000);
    assert!(stays(Some(&format!("{long} p/680m1$Build-9000"))));
    let huge = "x".repeat(1 << 20);
    // The id stands at the front of a megabyte: found.
    assert!(stays(Some(&format!("a p/680m1$Build-9000 {huge}"))));
    // Past the limit of the text that is looked through: not found.
    assert!(!stays(Some(&format!("a {huge} p/680m1$Build-9000"))));
}

#[test]
fn odg_older_program_first_of_two_generators_decides() {
    let two = |first: &str, second: &str| {
        let mut made = drawing(None, SILENT, &based_on("standard"), "");
        made.meta = Some(meta(&format!("{}</meta:generator><meta:generator>{}", old(first), old(second))));
        one_line(&made.read().0)
    };
    assert!(!two("410m1$Build-9789", "320m12$Build-9483"));
    assert!(two("320m12$Build-9483", "410m1$Build-9789"));
}

#[test]
fn odg_older_program_word_on_the_chain_counts() {
    let generator = old("320m12$Build-9483");
    let default = |says: &str| {
        format!(
            r#"<style:default-style style:family="graphic"><style:graphic-properties {says}/></style:default-style><style:style style:name="standard" style:family="graphic"/>"#
        )
    };
    let standard = |says: &str| {
        format!(
            r#"<style:default-style style:family="graphic"/><style:style style:name="standard" style:family="graphic"><style:graphic-properties {says}/></style:style>"#
        )
    };
    let base =
        |says: &str| format!(r#"{SILENT}<style:style style:name="Base" style:family="graphic"><style:graphic-properties {says}/></style:style>"#);
    for (says, keeps) in [(WRAP, false), (NO_WRAP, true)] {
        // The shape's own style, its parent, `standard` and the default graphic style.
        assert_eq!(one_line(&drawing(Some(&generator), SILENT, &based_on("standard"), says).read().0), keeps, "own {says}");
        assert_eq!(one_line(&drawing(Some(&generator), &base(says), &based_on("Base"), "").read().0), keeps, "parent {says}");
        assert_eq!(one_line(&drawing(Some(&generator), &standard(says), &based_on("standard"), "").read().0), keeps, "standard {says}");
        assert_eq!(one_line(&drawing(Some(&generator), &default(says), &based_on("standard"), "").read().0), keeps, "default {says}");
    }
    // An unknown word says nothing: the build id decides.
    assert!(one_line(&drawing(Some(&generator), &default(r#"fo:wrap-option="banana""#), &based_on("standard"), "").read().0));
}

#[test]
fn odg_older_program_words_break_where_no_common_style_is_on_the_chain() {
    let generator = old("320m12$Build-9483");
    let default = r#"<style:default-style style:family="graphic"><style:graphic-properties/></style:default-style>"#;
    let base = r#"<style:style style:name="Base" style:family="graphic"/>"#;
    for silent in [default, ""] {
        let common = format!("{silent}{base}");
        // With no `standard`, LibreOffice's own takes the place of a parent that is not named or is not there, and its words break.
        assert!(!one_line(&drawing(Some(&generator), &common, "", "").read().0), "no parent {silent}");
        assert!(!one_line(&drawing(Some(&generator), &common, &based_on("Missing"), "").read().0), "missing parent {silent}");
        // A common style of the file is on the chain.
        assert!(one_line(&drawing(Some(&generator), &common, &based_on("Base"), "").read().0), "a parent {silent}");
    }
    // With `standard`, a shape with no parent comes to it.
    assert!(one_line(&drawing(Some(&generator), SILENT, "", "").read().0));
}

#[test]
fn odg_older_program_file_with_no_default_style_is_as_before() {
    let common = r#"<style:style style:name="standard" style:family="graphic"/>"#;
    for generator in [old("320m12$Build-9483"), old("410m1$Build-9789")] {
        assert!(one_line(&drawing(Some(&generator), common, &based_on("standard"), "").read().0), "{generator}");
    }
}

#[test]
fn odg_older_program_flat_file_reads_the_same() {
    let read_flat = |generator: &str| {
        let bytes = flat(&drawing(None, SILENT, &based_on("standard"), ""), generator);
        let (doc, _) = read(&bytes, &Limits::default()).unwrap_or_else(|e| panic!("{e}"));
        one_line(&doc)
    };
    assert!(read_flat(&old("320m12$Build-9483")));
    assert!(!read_flat(&old("410m1$Build-9789")));
    assert!(!read_flat(&old("680$Build-8825")));
}
