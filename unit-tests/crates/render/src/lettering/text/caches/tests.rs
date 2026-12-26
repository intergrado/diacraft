//! What the caches count a layout for, and the parts they are cut into.

use diacraft_doc::RowKey;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_text::BlockFormat;

use super::*;

/// The layout of `letters` letters on one line.
fn laid(renderer: &mut crate::Renderer, letters: usize) -> Arc<Laid> {
    let shape = ShapeBuilder::new(1).cell("Width", "1000").text(&"a".repeat(letters)).row_cell("Character", None, RowKey::Ix(0), "Size", "0.01");
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    renderer.shape_text(&doc, 1, 1).expect("the text is laid out").laid
}

/// A label takes some hundreds of bytes and a letter some tens, which is what the numbers beside `MAX_LAYOUT_BYTES` are worked out from.
#[test]
fn a_layout_counts_for_the_glyphs_it_holds() {
    let mut renderer = crate::Renderer::new();
    let (ten, many) = (laid_bytes(&laid(&mut renderer, 10)), laid_bytes(&laid(&mut renderer, 10_010)));
    let glyph = size_of::<diacraft_text::PlacedGlyph>();
    assert!(many - ten >= 10_000 * glyph, "ten thousand letters more: {ten} and {many} bytes");
    assert!(many <= 3 * 10_010 * glyph, "a list has at most twice the room it needs: {many} bytes");
    assert!((10 * glyph..=4_096).contains(&ten), "a label of ten letters: {ten} bytes");
}

/// The input of a layout of these runs.
fn input(runs: Vec<Run>) -> LayoutInput {
    LayoutInput { runs: Arc::new(runs), block: BlockFormat::default(), width: 1.0 }
}

#[test]
fn a_kept_layout_takes_the_bytes_of_its_text_beside_its_glyphs() {
    const LETTERS: usize = 100_000;
    let mut renderer = crate::Renderer::new();
    let laid = laid(&mut renderer, 10);
    let input = input(vec![Run::new("a".repeat(LETTERS), Arc::default(), Arc::default())]);
    // Room for the glyphs, for the place in the table and for most of the text, but not for all of it.
    let room = laid_bytes(&laid) + LETTERS;
    let mut tight = Caches::within(0, room);
    tight.keep_layout(input.clone(), &laid);
    assert!(tight.layout(&input).is_none(), "the text counts beside the glyphs");
    let mut wide = Caches::within(0, room + 4_096);
    wide.keep_layout(input.clone(), &laid);
    assert!(wide.layout(&input).is_some(), "there is room for both");
}

/// A run keeps its formats behind an `Arc`, which other runs of the input may share: the key holds each once.
#[test]
fn a_format_that_two_runs_name_counts_once() {
    const LONG: usize = 1_000;
    let chars = Arc::new(CharFormat { font: "f".repeat(LONG), ..CharFormat::default() });
    let para = Arc::new(ParaFormat { bullet_string: "b".repeat(LONG), ..ParaFormat::default() });
    let run = |chars: &Arc<CharFormat>, para: &Arc<ParaFormat>| Run::new("a", Arc::clone(chars), Arc::clone(para));
    let shared = input_bytes(&input(vec![run(&chars, &para), run(&chars, &para)]));
    let own = input_bytes(&input(vec![run(&chars, &para), run(&Arc::new((*chars).clone()), &Arc::new((*para).clone()))]));
    assert!(shared >= 2 * LONG, "the names of the formats count: {shared} bytes");
    let formats = size_of::<CharFormat>() + size_of::<ParaFormat>() + 2 * LONG;
    assert!(own >= shared + formats && own < shared + 2 * formats, "once for each format: {shared} and {own} bytes");
}

#[test]
fn the_caches_of_the_shares_keep_together_what_one_cache_does() {
    for parts in [1, 2, 12, 31] {
        let each = part_of(MAX_LAYOUT_BYTES, parts);
        assert!(each * parts <= MAX_LAYOUT_BYTES && each * parts > MAX_LAYOUT_BYTES - parts, "{parts} parts of {each} bytes");
    }
    assert_eq!(part_of(MAX_LAYOUT_BYTES, 0), MAX_LAYOUT_BYTES);
    // However many shares there are, each keeps the letters and the labels it draws.
    assert_eq!(part_of(MAX_LAYOUT_BYTES, 1_000_000), MIN_SHARE_BYTES);
}
