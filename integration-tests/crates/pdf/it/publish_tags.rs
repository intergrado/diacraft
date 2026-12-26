//! The structure tree of a published file: what a reader that reads aloud is given of each page, and what it passes over.

use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, RowKey};
use diacraft_pdf::{ExportError, LinkTo, LinkWords, Links, PublishOptions, Published, publish};
use diacraft_render::Renderer;
use diacraft_render::export::TextMode;
use diacraft_testkit::build::ShapeBuilder;

use crate::catalog::Catalog;
use crate::publish::{options, publishes, three_pages, whole};
use crate::readback::{Mark, Seen, read_page};
use crate::support::{base, geometry_of, one_page, page, rect, rect_rows, shape_at};

const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const VIOLET: [u8; 3] = [255, 0, 255];
const CYAN: [u8; 3] = [0, 255, 255];

fn tagged() -> PublishOptions {
    PublishOptions { tags: true, ..options() }
}

fn titled(shape: ShapeBuilder, title: &str) -> ShapeBuilder {
    shape.row_cell("User", None, RowKey::name("visAltText"), "Value", title)
}

fn described(shape: ShapeBuilder, description: &str) -> ShapeBuilder {
    shape.row_cell("User", None, RowKey::name("visAltDescription"), "Value", description)
}

/// A filled box with no line, one inch each way.
fn filled(id: u32, x: f64, y: f64, colour: &str) -> ShapeBuilder {
    rect(id, x, y, 1.0, 1.0).cell("FillForegnd", colour).cell("LinePattern", "0")
}

/// The parts of the tree, one a page, each in one line.
fn parts(bytes: &[u8]) -> Vec<String> {
    Catalog::open(bytes).structure().named("Part").iter().map(|part| part.told()).collect()
}

/// The parts of `doc`, a drawing of one page, published with tags.
fn part_of(doc: &Document) -> String {
    let found = parts(&publishes(doc, &whole(doc, &[1]), &tagged()).bytes);
    assert_eq!(found.len(), 1, "{found:?}");
    found.concat()
}

/// The mark of the only thing painted in `colour`.
fn mark_of(seen: &Seen, colour: [u8; 3]) -> Mark {
    let found = seen.with_colour(colour);
    assert_eq!(found.len(), 1, "{found:?}");
    found[0].mark
}

/// Whether every mark of page `n` ends and none is in another.
fn marks_are_whole(bytes: &[u8], n: usize) {
    let seen = read_page(bytes, n);
    assert_eq!((seen.marks_left_open(), seen.marks_at_once), (0, 1));
}

/// A picture of a pump with alt text, a box with words, a plain line, and a group with alt text whose second member has words.
fn plant() -> Document {
    let pump = described(titled(filled(1, 0.5, 2.5, "#FF0000"), "Pump"), "Feeds the boiler");
    let start = filled(2, 2.5, 2.5, "#0000FF").text("Start");
    let line = geometry_of(shape_at(3, 0.5, 2.0, 3.0, 0.0), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 3.0), ("Y", 0.0)])])
        .cell("FillPattern", "0")
        .cell("LineColor", "#00FF00");
    let group = titled(shape_at(4, 0.5, 0.5, 3.0, 1.0).group(), "Boiler house")
        .child(filled(5, 0.0, 0.0, "#FF00FF"))
        .child(filled(6, 2.0, 0.0, "#00FFFF").text("Boiler"));
    one_page(vec![pump, start, line, group])
}

#[test]
fn a_page_is_a_part_with_a_figure_a_paragraph_and_a_group_and_the_line_is_an_artifact() {
    let doc = plant();
    let out = publishes(&doc, &whole(&doc, &[1]), &tagged());
    assert_eq!(parts(&out.bytes), ["Part(Page-1)[Figure(Pump. Feeds the boiler), P, Figure(Boiler house)[P]]"]);
    marks_are_whole(&out.bytes, 0);
    let seen = read_page(&out.bytes, 0);
    let tree = Catalog::open(&out.bytes).structure();
    let (figures, paragraphs) = (tree.named("Figure"), tree.named("P"));
    let holds = |marks: &[i32], mark: Mark| matches!(mark, Mark::Element(number) if marks.contains(&number));
    assert!(holds(&figures[0].marks, mark_of(&seen, RED)), "the pump is its figure");
    assert_eq!(mark_of(&seen, GREEN), Mark::Artifact, "the line");
    assert_eq!(mark_of(&seen, BLUE), Mark::Artifact, "the box round the words");
    assert!(holds(&figures[1].marks, mark_of(&seen, VIOLET)), "a member that says nothing is its group's");
    assert!(holds(&figures[1].marks, mark_of(&seen, CYAN)), "and so is the box round a member's words");
    assert_eq!(seen.text(), "StartBoiler");
    for (glyph, n) in seen.glyphs.iter().zip([0; 5].into_iter().chain([1; 6])) {
        assert!(holds(&paragraphs[n].marks, glyph.mark), "{glyph:?}");
    }
}

#[test]
fn without_tags_there_is_no_structure_and_the_file_is_smaller() {
    let doc = plant();
    let (with, without) = (publishes(&doc, &whole(&doc, &[1]), &tagged()), publishes(&doc, &whole(&doc, &[1]), &options()));
    assert!(Catalog::open(&with.bytes).is_tagged());
    assert!(!Catalog::open(&without.bytes).is_tagged());
    assert!(without.bytes.len() < with.bytes.len());
    let seen = read_page(&without.bytes, 0);
    assert_eq!(seen.marks_at_once, 0);
    assert_eq!(mark_of(&seen, RED), Mark::None);
}

#[test]
fn a_group_without_alt_text_leaves_its_members_to_stand_for_themselves() {
    let members =
        |group: ShapeBuilder| group.child(titled(filled(2, 0.0, 0.0, "#FF0000"), "Valve")).child(filled(3, 2.0, 0.0, "#0000FF").text("Open"));
    let group = || shape_at(1, 0.5, 0.5, 3.0, 1.0).group();
    assert_eq!(part_of(&one_page(vec![members(group())])), "Part(Page-1)[Figure(Valve), P]");
    assert_eq!(part_of(&one_page(vec![members(described(group(), "The inlet"))])), "Part(Page-1)[Figure(The inlet)[Figure(Valve), P]]");
}

#[test]
fn a_page_that_says_nothing_is_a_part_with_its_name_alone() {
    assert_eq!(part_of(&one_page(vec![filled(1, 1.0, 1.0, "#FF0000"), filled(2, 2.0, 2.0, "#0000FF").text("  ")])), "Part(Page-1)");
}

#[test]
fn what_stands_on_the_background_is_passed_over() {
    let band = titled(filled(1, 0.0, 3.0, "#0000FF").text("Draft"), "A band");
    let own = titled(filled(2, 1.0, 1.0, "#FF0000"), "Pump");
    let doc = base().page(1, page(4.0, 4.0).back_page(2).shape(own)).page(2, page(4.0, 4.0).background().shape(band)).build();
    let out = publishes(&doc, &whole(&doc, &[1]), &tagged());
    assert_eq!(parts(&out.bytes), ["Part(Page-1)[Figure(Pump)]"]);
    let seen = read_page(&out.bytes, 0);
    assert_eq!(mark_of(&seen, BLUE), Mark::Artifact);
    assert_eq!(seen.text(), "Draft");
    assert!(seen.glyphs.iter().all(|glyph| glyph.mark == Mark::Artifact));
}

#[test]
fn the_parts_are_in_the_order_of_the_pages() {
    let doc = three_pages();
    let out = publishes(&doc, &whole(&doc, &[3, 1, 2]), &tagged());
    assert_eq!(parts(&out.bytes), ["Part(Page-3)[P]", "Part(Page-1)[P, P]", "Part(Page-2)[P]"]);
}

#[test]
fn words_that_are_outlines_are_said() {
    let doc = one_page(vec![filled(1, 1.0, 1.0, "#FF0000").text("Start")]);
    let outlined = PublishOptions { text: TextMode::AsOutlines, ..tagged() };
    assert_eq!(parts(&publishes(&doc, &whole(&doc, &[1]), &outlined).bytes), ["Part(Page-1)[P(Start)]"]);
    // Hangul, which no bundled face has: these two letters are outlines, and the paragraph says them all.
    assert_eq!(part_of(&one_page(vec![rect(1, 0.5, 1.0, 3.0, 1.0).text("Go \u{D55C}\u{AE00}")])), "Part(Page-1)[P(Go \u{D55C}\u{AE00})]");
    // Han, which the bundled Japanese and Chinese faces have: letters like any others, which a reader finds on the page.
    assert_eq!(part_of(&one_page(vec![rect(1, 0.5, 1.0, 3.0, 1.0).text("Go \u{4E2D}\u{6587}")])), "Part(Page-1)[P]");
}

#[test]
fn a_figure_with_an_effect_or_a_clip_is_one_element_with_whole_marks() {
    let shadowed = filled(1, 0.5, 2.0, "#FF0000")
        .cell("ShdwPattern", "1")
        .cell("ShapeShdwType", "1")
        .cell("ShapeShdwOffsetX", "0.1")
        .cell("ShapeShdwOffsetY", "-0.1")
        .cell("ShdwForegnd", "#808080")
        .cell("ShapeShdwBlur", "0.05");
    let glowing = filled(2, 2.5, 2.0, "#0000FF").cell("GlowSize", "0.1").cell("GlowColor", "#00FF00").cell("GlowColorTrans", "0.4").text("Hot");
    let doc = one_page(vec![titled(shadowed, "Lamp"), glowing]);
    let out = publishes(&doc, &whole(&doc, &[1]), &tagged());
    assert_eq!(parts(&out.bytes), ["Part(Page-1)[Figure(Lamp), P]"]);
    marks_are_whole(&out.bytes, 0);
}

#[test]
fn a_link_is_in_the_element_of_its_shape_and_says_where_it_goes() {
    let pump = titled(filled(1, 0.5, 2.5, "#FF0000"), "Pump");
    let words = filled(2, 2.5, 2.5, "#0000FF").text("Start");
    let plain = filled(3, 0.5, 0.5, "#00FF00");
    let doc = base().page(1, page(4.0, 4.0).shape(pump).shape(words).shape(plain)).page(2, page(4.0, 4.0)).build();
    let links = Links::from([
        ((1, 1), LinkTo::Address("https://example.com/pump".to_owned())),
        ((1, 2), LinkTo::Address("https://example.com/start".to_owned())),
        ((1, 3), LinkTo::Page(2)),
    ]);
    let link_words = LinkWords::from([((1, 1), "The maker's page".to_owned()), ((1, 2), " ".to_owned())]);
    let out = publishes(&doc, &whole(&doc, &[1, 2]), &PublishOptions { links, link_words, ..tagged() });
    assert_eq!(out.links_written, 3);
    assert_eq!(parts(&out.bytes), ["Part(Page-1)[Figure(Pump)[Link], P[Link], Link]", "Part(Page-2)"]);
    let catalog = Catalog::open(&out.bytes);
    let said: Vec<String> = catalog.links(0).into_iter().map(|link| link.words).collect();
    assert_eq!(said, ["The maker's page", "https://example.com/start", "Page-2"]);
    assert!(catalog.structure().named("Link").iter().all(|link| link.leaves == 1), "each holds its annotation");
}

#[test]
fn the_language_is_the_one_asked_for_else_the_drawings_and_never_a_guess() {
    let mut doc = plant();
    let language = |doc: &Document, asked: Option<&str>| {
        let options = PublishOptions { language: asked.map(str::to_owned), ..tagged() };
        Catalog::open(&publishes(doc, &whole(doc, &[1]), &options).bytes).language()
    };
    assert_eq!(language(&doc, None), None);
    assert_eq!(language(&doc, Some("fr-CA")).as_deref(), Some("fr-CA"));
    Arc::make_mut(&mut doc.props).language = Some(Arc::from("de-DE"));
    assert_eq!(language(&doc, None).as_deref(), Some("de-DE"));
    assert_eq!(language(&doc, Some("fr-CA")).as_deref(), Some("fr-CA"));
}

/// `depth` groups with alt text, each a member of the one before and filled, and in the innermost a box with words.
fn nested(depth: u32) -> Document {
    let mut shape = filled(1, 1.0, 1.0, "#FF0000").text("Core");
    for level in 0..depth {
        let group = geometry_of(shape_at(level + 2, 0.0, 0.0, 4.0, 4.0), rect_rows(4.0, 4.0)).cell("LinePattern", "0").group();
        shape = titled(group, &format!("Level {level}")).child(shape);
    }
    one_page(vec![shape])
}

/// Runs `test` with a stack of its own: the builder of a test's drawing, and the drawing as it is let go, go as deep as its groups.
fn on_a_deep_stack(test: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(test).expect("a thread").join().expect("no panic");
}

#[test]
fn two_thousand_nested_groups_are_cut_where_the_drawing_is_and_leave_no_mark_open() {
    on_a_deep_stack(|| {
        let doc = nested(2_000);
        let out = publishes(&doc, &whole(&doc, &[1]), &tagged());
        marks_are_whole(&out.bytes, 0);
        let figures = Catalog::open(&out.bytes).structure().named("Figure").len();
        assert!((100..=MAX_SHAPE_DEPTH).contains(&figures), "{figures} figures, one for each group drawn");
        assert!(!out.skipped.is_empty(), "what lies deeper is said to be left out");
    });
}

#[test]
fn a_page_cut_short_at_any_byte_is_whole_or_refused_in_words() {
    on_a_deep_stack(|| {
        let doc = nested(40);
        let pages = whole(&doc, &[1]);
        let at_most = |max_bytes: usize| publish(&mut Renderer::new(), &doc, &pages, &PublishOptions { max_bytes, ..tagged() });
        let (mut refused, mut written) = (0, 0);
        for max_bytes in (0..30_000).step_by(1_500) {
            match at_most(max_bytes) {
                Ok(Published { bytes, .. }) => {
                    marks_are_whole(&bytes, 0);
                    written += 1;
                }
                Err(ExportError::TooLarge(words)) => {
                    assert!(words.contains("page 1 of 1"), "{words}");
                    refused += 1;
                }
                Err(other) => panic!("{other:?}"),
            }
        }
        assert!(refused > 3 && written > 0, "{refused} refused and {written} written");
    });
}

#[test]
fn what_shapes_and_links_say_counts_against_the_bytes_of_the_file() {
    let long = "word ".repeat(1_500);
    let doc = one_page(vec![titled(filled(1, 1.0, 1.0, "#FF0000"), &long)]);
    let few = |options: PublishOptions| publish(&mut Renderer::new(), &doc, &whole(&doc, &[1]), &PublishOptions { max_bytes: 6_000, ..options });
    assert!(few(options()).is_ok(), "the box alone is small");
    assert!(matches!(few(tagged()), Err(ExportError::TooLarge(_))), "what it says is not");
    let doc = one_page(vec![filled(1, 1.0, 1.0, "#FF0000")]);
    let few = |link_words: LinkWords| {
        let links = Links::from([((1, 1), LinkTo::Address("https://example.com".to_owned()))]);
        publish(&mut Renderer::new(), &doc, &whole(&doc, &[1]), &PublishOptions { max_bytes: 6_000, links, link_words, ..tagged() })
    };
    assert!(few(LinkWords::new()).is_ok());
    assert!(matches!(few(LinkWords::from([((1, 1), long)])), Err(ExportError::TooLarge(_))), "a link's description");
}
