use super::*;

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

fn png(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info().unwrap();
    let mut out = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut out).unwrap();
    out.truncate(info.buffer_size());
    (info.width, info.height, out)
}

/// RFC 9649: a lossless WebP of 2 by 2 pixels decodes to its pixels, at its own size whatever the frame's.
#[test]
fn a_webp_is_its_own_pixels_at_its_own_size() {
    let made = draw(&diacraft_testkit::picture::webp_2x2(), Original::Webp, (300, 150), SAVE.frame).unwrap();
    assert_eq!(png(&made), (2, 2, diacraft_testkit::picture::WEBP_2X2_PIXELS.to_vec()));
}

#[test]
fn an_svg_is_drawn_at_the_size_given_on_a_transparent_ground() {
    let half = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 50"><rect width="50" height="50" fill="rgb(0,128,0)"/></svg>"#;
    let (w, h, px) = png(&draw(half, Original::Svg, (100, 80), SAVE.frame).unwrap());
    assert_eq!((w, h), (100, 80));
    assert_eq!(&px[(40 * 100 + 25) * 4..][..4], &[0, 128, 0, 255], "the left half is the rectangle's, stretched to the box");
    assert_eq!(px[(40 * 100 + 75) * 4 + 3], 0, "the right half is transparent");
    // A drawing of nothing is transparent, and one that is refused is not a picture.
    let (w, h, px) = png(&draw(br#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>"#, Original::Svg, (3, 2), SAVE.frame).unwrap());
    assert_eq!((w, h, px), (3, 2, vec![0; 24]));
    assert!(draw(b"<picture/>", Original::Svg, (3, 2), SAVE.frame).is_err());
    assert!(draw(b"RIFF\x16\0\0\0WEBPVP8X\x0a\0\0\0\0\0\0\0\x01\0\0\0\0\0", Original::Webp, (3, 2), SAVE.frame).is_err());
}

/// The bounds of a call: the pictures, the pixels and the bytes read are counted, and nothing past any of them is drawn.
#[test]
fn a_call_draws_within_its_bounds_and_counts_what_it_draws() {
    // A WebP that does not read costs the frame it will be a placeholder in.
    let broken = Wanted { media: png_media(b"RIFF\0\0\0\0WEBPnone".to_vec()), kind: Original::Webp, size: (20, 10), first: String::new(), more: 0 };
    let mut small = Budget::new(Bounds { pixels: 199, ..SAVE });
    assert!(!small.admit(&broken));
    let w = |n: usize, size: (u32, u32)| {
        let bytes = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1\" height=\"1\">{}</svg>", " ".repeat(n));
        Wanted { media: png_media(bytes.into_bytes()), kind: Original::Svg, size, first: String::new(), more: 0 }
    };
    let len = w(0, (1, 1)).media.bytes.len() as u64;
    let mut budget = Budget::new(Bounds { drawn: 3, pixels: 100, input: 3 * len, ..SAVE });
    let mut late = Budget::new(Bounds { total: Duration::ZERO, ..SAVE });
    assert!(!late.admit(&w(0, (1, 1))), "past the time of the call");
    assert!(budget.admit(&w(0, (10, 5))) && budget.admit(&w(0, (10, 4))));
    assert!(!budget.admit(&w(0, (10, 2))), "one pixel row past 100");
    assert!(!budget.admit(&w(usize::try_from(len).unwrap() + 1, (1, 1))), "past the bytes");
    assert!(budget.admit(&w(0, (5, 2))));
    assert!(!budget.admit(&w(0, (1, 1))), "a fourth picture");
    assert_eq!((budget.drawn, budget.pixels, budget.input), (3, 100, 3 * len));
}

/// The time of a call is read from the clock it was given, moved by hand here: a picture is admitted up to the call's total and refused at it, and a picture drawn once the total has
/// passed has no time left and is the placeholder.
#[test]
fn the_time_of_a_call_is_read_from_the_clock_it_was_given() {
    static PASSED_MS: AtomicU64 = AtomicU64::new(0);
    static START: OnceLock<Instant> = OnceLock::new();
    fn clock() -> Instant {
        *START.get_or_init(Instant::now) + Duration::from_millis(PASSED_MS.load(Ordering::SeqCst))
    }
    let many = br#"<svg xmlns="http://www.w3.org/2000/svg" width="30" height="30"><rect width="5" height="5"/><rect x="10" width="5" height="5"/><rect x="20" width="5" height="5"/><text x="1" y="20">words</text></svg>"#;
    let w = Wanted { media: png_media(many.to_vec()), kind: Original::Svg, size: (30, 30), first: String::new(), more: 0 };
    let total = u64::try_from(SAVE.total.as_millis()).unwrap();
    let mut budget = Budget::timed(SAVE, clock);
    PASSED_MS.store(total - 1, Ordering::SeqCst);
    assert!(budget.admit(&w), "a millisecond before the total");
    PASSED_MS.store(total, Ordering::SeqCst);
    assert!(!budget.admit(&w), "at the total of the call");
    assert!(matches!(budget.draw(&w), Err(NotDrawn::OutOfTime)), "no time is left to draw it with");
    PASSED_MS.store(0, Ordering::SeqCst);
    assert!(budget.draw(&w).is_ok(), "and with time left it is drawn");
}

/// A picture whose drawing the time of the call cut off is the placeholder, not a part of the picture.
#[test]
fn an_svg_cut_by_its_time_is_not_a_picture() {
    let many = br#"<svg xmlns="http://www.w3.org/2000/svg" width="30" height="30"><rect width="5" height="5"/><rect x="10" width="5" height="5"/><rect x="20" width="5" height="5"/><text x="1" y="20">words</text></svg>"#;
    assert!(draw(many, Original::Svg, (30, 30), SAVE.frame).is_ok());
    assert!(draw(many, Original::Svg, (30, 30), Duration::ZERO).is_err(), "cut by the frame's time");
}

/// A picture that many shapes show and that cannot be drawn is one note, which says how many show it.
#[test]
fn one_picture_that_cannot_be_drawn_is_one_note_however_many_shapes_show_it() {
    use diacraft_doc::ForeignData;
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let media = png_media(br#"<picture xmlns="http://www.w3.org/2000/svg"/>"#.to_vec());
    let media = Arc::new(Media { content_type: Arc::from("image/svg+xml"), ..(*media).clone() });
    let mut page = PageBuilder::new();
    for id in 1..=500 {
        let foreign = ForeignData { picture: Some(Arc::clone(&media)), ..ForeignData::default() };
        page = page.shape(ShapeBuilder::new(id).kind(diacraft_doc::ShapeType::Foreign).cell("Width", "1").cell("Height", "1").foreign(foreign));
    }
    let doc = DocBuilder::new().page(1, page).build();
    let (_, failed) = for_writer(&doc).unwrap();
    let said: Vec<String> = vsdx_words(&failed).collect();
    assert_eq!(said.len(), 1, "{} notes", said.len());
    assert!(said[0].contains("Sheet.1 and 499 more shapes"), "{}", said[0]);
    let odg: Vec<String> = odg_words(&failed).collect();
    assert!(odg.len() == 1 && odg[0].contains("and 499 more shapes"), "{odg:?}");
}

/// An encoding that failed would still give a PNG, never no bytes.
#[test]
fn a_placeholder_that_cannot_be_encoded_is_still_a_png() {
    let made = placeholder_png(2, 2, &[0; 3]);
    assert_eq!(png(&made), (1, 1, vec![232, 232, 232, 255]), "{} bytes", made.len());
}

#[test]
fn the_placeholder_is_the_size_asked_and_has_a_cross_and_an_outline() {
    let (w, h, px) = png(&placeholder((7, 5)));
    assert_eq!((w, h), (7, 5));
    let at = |x: usize, y: usize| px[(y * 7 + x) * 4];
    assert_eq!((at(0, 2), at(3, 0), at(3, 2), at(1, 2)), (150, 150, 170, 232));
    assert_eq!(png(&placeholder((0, 0))).0, 1);
}

#[test]
fn a_picture_that_lost_a_shape_to_a_bug_in_drawing_it_is_a_part_of_the_picture() {
    let lost = |kind: SkipKind| [Skipped { kind, count: 1, first: "shape 1".to_owned() }];
    assert!(drawn_in_part(&lost(SkipKind::ShapeFailed)), "a shape is missing and the picture stands for the whole drawing");
    assert!(drawn_in_part(&lost(SkipKind::Recovered)));
    assert!(!drawn_in_part(&lost(SkipKind::Guide)), "a guide is never drawn");
}

/// A drawing is searched for pictures in one pass over its masters, and not by a search from the first master for each of them.
#[test]
fn the_search_of_a_drawing_for_pictures_passes_over_its_masters_a_few_times() {
    let mut doc = Document::empty();
    for id in 1..=1_000 {
        doc.add_master(diacraft_doc::Master { id, ..diacraft_doc::Master::default() }).expect("room for the master");
    }
    diacraft_doc::work::reset();
    assert!(for_writer(&doc).is_none(), "a drawing with no such picture is written as it is");
    let read = diacraft_doc::work::list_reads();
    assert!(read <= 10_000, "1,000 masters were looked through by reading {read} elements out of the lists");
}

/// What a cell of the page's scale is read as when it is a good number, and when it is 0, negative, missing or no number at all: each bad cell is one inch on its
/// own. The renderer, `units_per_inch`, the connection points and the stand-in of a picture all give the same number of drawing units
/// to a paper inch.
#[test]
fn every_reader_of_a_pages_scale_gives_what_the_renderer_gives() {
    use diacraft_doc::ForeignData;
    use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
    let picture = || {
        let media = png_media(br#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>"#.to_vec());
        Arc::new(Media { content_type: Arc::from("image/svg+xml"), ..(*media).clone() })
    };
    let shape = |media: &Arc<Media>| {
        let foreign = ForeignData { picture: Some(Arc::clone(media)), ..ForeignData::default() };
        ShapeBuilder::new(1).kind(diacraft_doc::ShapeType::Foreign).cell("Width", "1").cell("Height", "1").foreign(foreign)
    };
    // (`PageScale`, `DrawingScale`, drawing units to a paper inch). A good cell is 0.5 and 10, so that a bad one read as one inch gives neither 1:1 nor the good ratio.
    let pairs = [
        (Some("0.5"), Some("10"), 20.0),
        (Some("0"), Some("10"), 10.0),
        (Some("-1"), Some("10"), 10.0),
        (None, Some("10"), 10.0),
        (Some("abc"), Some("10"), 10.0),
        (Some("0.5"), Some("0"), 2.0),
        (Some("0.5"), Some("-1"), 2.0),
        (Some("0.5"), None, 2.0),
        (Some("0.5"), Some("abc"), 2.0),
    ];
    for (paper, drawing, k) in pairs {
        let media = picture();
        let (mut page, mut master) = (PageBuilder::new().cell("PageWidth", "100").cell("PageHeight", "100"), MasterBuilder::new());
        for (name, value) in [("PageScale", paper), ("DrawingScale", drawing)] {
            if let Some(value) = value {
                page = page.cell(name, value);
                master = master.cell(name, value);
            }
        }
        let doc = DocBuilder::new().page(1, page.shape(shape(&media))).build();
        let (width, _) = diacraft_render::page_paper_size(&doc, 1).unwrap();
        assert!((100.0 / width - k).abs() < 1e-9, "the renderer: {paper:?}:{drawing:?}");
        assert!((crate::draw::units_per_inch(&doc, 1) - k).abs() < 1e-9, "units_per_inch: {paper:?}:{drawing:?}");
        let edges = crate::draw::conn_points::query_edges(&doc, 1, &[1], crate::draw::conn_points::DEFAULT_MIN_GAP).unwrap();
        assert!((edges.units_per_inch - k).abs() < 1e-9, "the connection points: {} for {paper:?}:{drawing:?}", edges.units_per_inch);
        let side = 1.0 / k;
        let made = wanted(&doc, &owners_of(&doc), |_, _, _| true);
        assert_eq!(made.iter().map(|w| w.size).collect::<Vec<_>>(), [stand_in_pixels(side, side)], "a picture of a page: {paper:?}:{drawing:?}");
        // The same cells on the page sheet of a master.
        let doc = DocBuilder::new().master(1, master.shape(shape(&media))).build();
        let made = wanted(&doc, &owners_of(&doc), |_, _, _| true);
        assert_eq!(made.iter().map(|w| w.size).collect::<Vec<_>>(), [stand_in_pixels(side, side)], "a picture of a master: {paper:?}:{drawing:?}");
    }
}

/// An SVG picture of its own colour, as a drawing holds one.
fn svg_media(n: usize) -> Arc<Media> {
    let media = png_media(diacraft_testkit::mxfile::svg_square(n, false).into_bytes());
    Arc::new(Media { content_type: Arc::from("image/svg+xml"), ..(*media).clone() })
}

/// A drawing of one page whose shapes 1, 2 and so on show `media` each, in a box an inch square.
fn page_of_pictures(media: &[Arc<Media>]) -> Document {
    use diacraft_doc::ForeignData;
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let mut page = PageBuilder::new();
    for (at, picture) in media.iter().enumerate() {
        let foreign = ForeignData { picture: Some(Arc::clone(picture)), ..ForeignData::default() };
        let id = u32::try_from(at).unwrap() + 1;
        page = page.shape(ShapeBuilder::new(id).kind(diacraft_doc::ShapeType::Foreign).cell("Width", "1").cell("Height", "1").foreign(foreign));
    }
    DocBuilder::new().page(1, page).build()
}

/// The pictures of `media` that `doc` holds a PNG for.
fn with_png(doc: &Document, media: &[Arc<Media>]) -> Vec<bool> {
    media.iter().map(|picture| doc.stand_ins.png(picture).is_some()).collect()
}

/// **A picture that ran out of its time has no PNG**, so that a later call draws it; the others of the call have theirs. The clock is the test's: the second picture finds the whole time of
/// the call spent as it is about to be drawn.
#[test]
fn a_picture_that_ran_out_of_its_time_has_no_png_and_a_later_call_draws_it() {
    static READS: AtomicU64 = AtomicU64::new(0);
    static START: OnceLock<Instant> = OnceLock::new();
    // The clock is read once as the call begins, and then twice for each picture: as it is admitted, and for the time it may take.
    fn clock() -> Instant {
        let start = *START.get_or_init(Instant::now);
        if READS.fetch_add(1, Ordering::SeqCst) == 4 { start + SAVE.total } else { start }
    }
    let media = [svg_media(1), svg_media(2), svg_media(3)];
    let mut doc = page_of_pictures(&media);
    let wanted = without_stand_in(&doc, &owners_of(&doc));
    draw_each(&mut doc, wanted, &mut Budget::timed(SAVE, clock));
    assert_eq!(READS.load(Ordering::SeqCst), 7, "the reads of the clock that the second picture's time is found by");
    assert_eq!(with_png(&doc, &media), [true, false, true]);
    let wanted = without_stand_in(&doc, &owners_of(&doc));
    assert_eq!(wanted.len(), 1, "only the one left out is asked for again");
    draw_each(&mut doc, wanted, &mut Budget::timed(SAVE, clock));
    assert_eq!(with_png(&doc, &media), [true, true, true]);
}

/// A picture that cannot be read keeps the placeholder as its PNG and is not tried again.
#[test]
fn a_picture_that_cannot_be_read_keeps_the_placeholder_and_is_not_tried_again() {
    let broken = png_media(br#"<svg xmlns="http://www.w3.org/2000/svg"><rect"#.to_vec());
    let broken = Arc::new(Media { content_type: Arc::from("image/svg+xml"), ..(*broken).clone() });
    let mut doc = page_of_pictures(std::slice::from_ref(&broken));
    assert_eq!(fill(&mut doc, SAVE).drawn, 1);
    assert_eq!(with_png(&doc, std::slice::from_ref(&broken)), [true], "the placeholder");
    assert_eq!(fill(&mut doc, SAVE).drawn, 0, "not tried again");
}

/// A picture that an insertion could not draw in its time shows the renderer's placeholder, as one cut by its time, and has no PNG: the next export draws it.
#[test]
fn an_inserted_picture_that_ran_out_of_its_time_is_drawn_by_the_next_export() {
    use crate::draw::pictures::{self, Where};
    let svg = diacraft_testkit::mxfile::svg_square(1, true).into_bytes();
    let mut s = crate::Session::isolated();
    s.execute("file.new", &serde_json::json!({})).unwrap();
    s.edit("Insert picture", |doc| {
        let page = doc.pages.iter().next().unwrap().id;
        let taken = pictures::read_picture(svg).unwrap();
        let inch = Where { width: Some(1.0), height: Some(1.0), ..Where::default() };
        let made = pictures::insert_picture(doc, page, &taken.info, Arc::clone(&taken.bytes), &inch, 0).unwrap();
        let shape = doc.page(page).unwrap().shapes.iter().find(|shape| shape.id == made.id).unwrap();
        let media = Arc::clone(shape.foreign.as_ref().unwrap().picture.as_ref().unwrap());
        assert_eq!(fill_one(doc, page, &media, Bounds { frame: Duration::ZERO, ..OPEN }), Some(false), "a placeholder");
        assert!(doc.stand_ins.png(&media).is_none(), "and no PNG");
        Ok(())
    })
    .unwrap();
    let out = std::env::temp_dir().join(format!("diacraft-late-insert-{}.png", std::process::id()));
    let answer = s.execute("file.export", &serde_json::json!({ "path": out.to_str().unwrap() })).unwrap();
    let written = std::fs::read(&out).unwrap();
    let _ = std::fs::remove_file(&out);
    assert!(answer["skipped"].as_array().unwrap().iter().all(|s| s["kind"] != "PictureUndecoded"), "{answer}");
    let (width, height, rgba) = png(&written);
    assert!(rgba.len() == (width * height) as usize * 4, "an RGBA picture");
    assert!(rgba.as_chunks::<4>().0.contains(&[255, 0, 255, 255]), "the picture's magenta is in the export");
}
