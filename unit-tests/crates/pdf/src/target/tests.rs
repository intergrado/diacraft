use craft_pdf::write::backend::geom::Size;
use craft_pdf::write::{Metadata, Writer};
use diacraft_color::Rgba;

use super::*;

/// Writes `n` clipped fills on a page of a print whose budget is `budget` bytes, as plain operators, and gives the file and how the target
/// ended.
#[expect(clippy::cast_precision_loss, reason = "the clip column index of 0 to 79 is exact in f64")]
fn clipped_fills(n: usize, budget: u64) -> (Vec<u8>, Result<(), ExportError>) {
    let settings = krilla::SerializeSettings { compress_content_streams: false, ..Default::default() };
    let mut writer = Writer::new(settings, Metadata { creator: "test".to_owned(), producer: "test".to_owned(), ..Metadata::default() });
    let mut page = writer.document_mut().start_page_with(krilla::page::PageSettings::new(Size::from_wh(612.0, 792.0).unwrap()));
    let ended = {
        let mut pictures = Pictures::default();
        let mut target = PdfTarget::new(page.surface(), Affine::scale(72.0), (612.0, 792.0), TextMode::AsOutlines, &mut pictures)
            .with_print_limits(Rect::new(0.0, 0.0, 8.5, 11.0), budget);
        for i in 0..n {
            // Each shape is clipped to its own box, as a picture is to its frame.
            let x = (i % 80) as f64 * 0.1;
            let area = Rect::new(x, 1.0, x + 0.09, 2.0).to_path(0.1);
            target.push_clip(&area);
            target.fill(&area, &Paint::Solid(Rgba::rgb(255, 0, 0)), false);
            target.pop_clip();
        }
        assert!(target.scopes.is_empty(), "every clip pushed was popped");
        target.finish()
    };
    page.finish();
    (writer.finish().expect("the file is written"), ended)
}

/// How many times the operator `op` stands in the page's content: the graphics state operators `q` and `Q`, which a clip is bracketed by.
fn lines(file: &[u8], op: &str) -> usize {
    let start = file.windows(6).position(|w| w == b"stream").expect("a content stream");
    let end = file.windows(9).rposition(|w| w == b"endstream").expect("its end");
    file[start..end].split(|b| b.is_ascii_whitespace()).filter(|token| *token == op.as_bytes()).count()
}

#[test]
fn once_the_budget_is_spent_nothing_more_reaches_the_page_not_even_a_clip_and_the_states_balance() {
    // A clip and a fill cost 256 bytes each of the count, so 20,000 is spent after about 40 shapes; 100 and 5,000 shapes then write the same bytes.
    let (few, few_ended) = clipped_fills(100, 20_000);
    let (many, many_ended) = clipped_fills(5_000, 20_000);
    assert!(matches!(few_ended, Err(ExportError::TooLarge(_))) && matches!(many_ended, Err(ExportError::TooLarge(_))), "the budget was passed");
    assert_eq!(
        many.len(),
        few.len(),
        "5,000 shapes wrote {} bytes against {} for 100: what came after the budget was spent reached the page",
        many.len(),
        few.len()
    );
    // The graphics states balance, in the file that stopped and the one that did not need to: every `q` has its `Q`.
    for file in [&few, &many] {
        let (open, close) = (lines(file, "q"), lines(file, "Q"));
        assert!(open > 0, "some clips were written before the budget ran out");
        assert_eq!(open, close, "q and Q: {open} and {close}");
    }
    // And with room for all of them nothing is stopped, and every one is written.
    let (all, ended) = clipped_fills(100, 100_000_000);
    assert!(ended.is_ok());
    assert!(all.len() > 2 * few.len(), "the 100 shapes whole are {} bytes against {} for the part the small budget took", all.len(), few.len());
    assert_eq!(lines(&all, "q"), lines(&all, "Q"));
    assert!(lines(&all, "q") >= 100, "a clip for each shape: {}", lines(&all, "q"));
}

#[test]
fn an_export_past_the_bytes_it_may_hold_fails_in_words() {
    let settings = krilla::SerializeSettings { compress_content_streams: false, ..Default::default() };
    let mut writer = Writer::new(settings, Metadata { creator: "test".to_owned(), producer: "test".to_owned(), ..Metadata::default() });
    let mut page = writer.document_mut().start_page_with(krilla::page::PageSettings::new(Size::from_wh(612.0, 792.0).unwrap()));
    let mut pictures = Pictures::default();
    let mut target = PdfTarget::new(page.surface(), Affine::scale(72.0), (612.0, 792.0), TextMode::AsOutlines, &mut pictures);
    // An export has no print's budget of its own: what it may hold is the export's, and a count past it stops it.
    assert!(!target.charge(MAX_EXPORT_BYTES as u64 + 1), "an export past its limit goes on writing");
    let ended = target.finish();
    assert!(matches!(&ended, Err(ExportError::TooLarge(why)) if why.contains("the file would pass")), "{ended:?}");
}

/// A closed piece of one point, a curve whose points are all one, and two lines onto their own start.
fn nowhere() -> Vec<PathEl> {
    let p = kurbo::Point::new;
    vec![
        PathEl::MoveTo(p(2.0, 8.0)),
        PathEl::ClosePath,
        PathEl::MoveTo(p(4.0, 8.0)),
        PathEl::CurveTo(p(4.0, 8.0), p(4.0, 8.0), p(4.0, 8.0)),
        PathEl::MoveTo(p(6.0, 8.0)),
        PathEl::LineTo(p(6.0, 8.0)),
        PathEl::LineTo(p(6.0, 8.0)),
    ]
}

/// A closed triangle.
fn drawn() -> Vec<PathEl> {
    let p = kurbo::Point::new;
    vec![PathEl::MoveTo(p(1.0, 1.0)), PathEl::LineTo(p(5.0, 1.0)), PathEl::LineTo(p(5.0, 4.0)), PathEl::ClosePath]
}

/// The file of a page with a round stroke of `path`.
fn stroked(path: &BezPath) -> Vec<u8> {
    let settings = krilla::SerializeSettings { compress_content_streams: false, ..Default::default() };
    let mut writer = Writer::new(settings, Metadata { creator: "test".to_owned(), producer: "test".to_owned(), ..Metadata::default() });
    let mut page = writer.document_mut().start_page_with(krilla::page::PageSettings::new(Size::from_wh(612.0, 792.0).unwrap()));
    {
        let mut pictures = Pictures::default();
        let mut target = PdfTarget::new(page.surface(), Affine::scale(72.0), (612.0, 792.0), TextMode::AsOutlines, &mut pictures);
        target.stroke(path, &kurbo::Stroke::new(0.5).with_caps(Cap::Round), &Paint::Solid(Rgba::rgb(0, 0, 0)));
        target.finish().expect("written");
    }
    page.finish();
    writer.finish().expect("the file is written")
}

#[test]
fn a_stroke_writes_no_piece_of_no_length() {
    let nothing = stroked(&BezPath::new());
    assert!(stroked(&BezPath::from_vec(nowhere())) == nothing, "a dot");
    // After the triangle's `ClosePath`, with no `MoveTo`, a line back onto its start is a piece of no length too.
    let mut with = drawn();
    with.push(PathEl::LineTo(kurbo::Point::new(1.0, 1.0)));
    with.extend(nowhere());
    assert!(stroked(&BezPath::from_vec(with)) == stroked(&BezPath::from_vec(drawn())), "the pieces changed the file");
}
