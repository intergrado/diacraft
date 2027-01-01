use super::*;

/// Every kind of finding with its sentence for one and for two.
const FOR_ONE_AND_TWO: &[(SkipKind, &str, &str)] = &[
    (SkipKind::MetafilePlaceholder, "1 picture not shown yet (EMF, WMF or StarView)", "2 pictures not shown yet (EMF, WMF or StarView)"),
    (SkipKind::MetafileGdiFallback, "1 EMF+ picture drawn from its older half", "2 EMF+ pictures drawn from their older halves"),
    (SkipKind::MetafileEmfPlusMisplaced, "1 picture played as a plain EMF", "2 pictures played as a plain EMF"),
    (
        SkipKind::MetafileRecordSkipped,
        "1 EMF, WMF or StarView picture drawn without some of its records",
        "2 EMF, WMF or StarView pictures drawn without some of their records",
    ),
    (
        SkipKind::MetafileGlyphIndexText,
        "1 EMF or WMF picture whose text is glyph numbers, not drawn",
        "2 EMF or WMF pictures whose text is glyph numbers, not drawn",
    ),
    (
        SkipKind::MetafileFontMissing,
        "1 EMF or WMF picture whose text is in a symbol font DiaCraft cannot find, not drawn",
        "2 EMF or WMF pictures whose text is in a symbol font DiaCraft cannot find, not drawn",
    ),
    (
        SkipKind::MetafileBitmapUndecodable,
        "1 EMF, WMF or StarView picture with a bitmap that could not be read",
        "2 EMF, WMF or StarView pictures with a bitmap that could not be read",
    ),
    (
        SkipKind::MetafileCutShort,
        "1 EMF, WMF or StarView picture cut short by a record of the wrong size",
        "2 EMF, WMF or StarView pictures cut short by a record of the wrong size",
    ),
    (
        SkipKind::MetafileCapReached,
        "1 EMF, WMF or StarView picture cut short because it is bigger than DiaCraft draws",
        "2 EMF, WMF or StarView pictures cut short because they are bigger than DiaCraft draws",
    ),
    (SkipKind::PictureUndecoded, "1 picture that could not be read, shown as a box", "2 pictures that could not be read, shown as a box"),
    (
        SkipKind::PictureAdjustment,
        "1 picture drawn without its brightness, contrast or other adjustments",
        "2 pictures drawn without their brightness, contrast or other adjustments",
    ),
    (SkipKind::InkNoPicture, "1 handwritten drawing not shown", "2 handwritten drawings not shown"),
    (SkipKind::NoPicture, "1 picture shape with no picture in them", "2 picture shapes with no picture in them"),
    (SkipKind::ObjectPlaceholder, "1 object DiaCraft cannot draw, shown as a labeled box", "2 objects DiaCraft cannot draw, shown as labeled boxes"),
    (SkipKind::FrameBudget, "1 shape left out because the page took too long to draw", "2 shapes left out because the page took too long to draw"),
    (SkipKind::Cancelled, "1 shape left out because the view moved on", "2 shapes left out because the view moved on"),
    (
        SkipKind::LineEndNoDirection,
        "1 line with no length to point along, so its line end is left off",
        "2 lines with no length to point along, so their line ends are left off",
    ),
    (
        SkipKind::ShapeLimit,
        "1 shape left out: the page has more than DiaCraft draws at once",
        "2 shapes left out: the page has more than DiaCraft draws at once",
    ),
    (
        SkipKind::RowLimit,
        "1 shape left out: their outlines are more than DiaCraft builds at once",
        "2 shapes left out: their outlines are more than DiaCraft builds at once",
    ),
    (
        SkipKind::WorkLimit,
        "1 shape left out: the page holds more than DiaCraft draws at once",
        "2 shapes left out: the page holds more than DiaCraft draws at once",
    ),
    (SkipKind::OutOfRange, "1 shape too far from the page to be drawn", "2 shapes too far from the page to be drawn"),
    (SkipKind::GeometryFailed, "1 shape whose outline could not be built", "2 shapes whose outline could not be built"),
    (SkipKind::SectionsCut, "1 shape with more outlines than DiaCraft draws", "2 shapes with more outlines than DiaCraft draws"),
    (SkipKind::InfiniteLine, "1 line that goes on without end, not drawn", "2 lines that go on without end, not drawn"),
    (
        SkipKind::TextBudget,
        "1 text block left out: the page has more text than DiaCraft lays out at once",
        "2 text blocks left out: the page has more text than DiaCraft lays out at once",
    ),
    (
        SkipKind::TextCharBudget,
        "1 text block left out: the page has more text than DiaCraft lays out at once",
        "2 text blocks left out: the page has more text than DiaCraft lays out at once",
    ),
    (SkipKind::GlyphsCut, "1 long text block cut short", "2 long text blocks cut short"),
    (SkipKind::MissingGlyphs, "1 text block with letters no installed font can draw", "2 text blocks with letters no installed font can draw"),
    (
        SkipKind::CustomLineEnd,
        "1 custom line end drawn as line end number 4, because its master cannot be drawn as a line end",
        "2 custom line ends drawn as line end number 4, because their masters cannot be drawn as line ends",
    ),
    (
        SkipKind::LineEndMissing,
        "1 line end left out, because the drawing no longer has its pattern",
        "2 line ends left out, because the drawing no longer has their patterns",
    ),
    (SkipKind::TooDeep, "1 group nested too deeply to draw", "2 groups nested too deeply to draw"),
    (SkipKind::ViewRefused, "The picture was too large to draw at this zoom", "The picture was too large to draw at this zoom"),
    (SkipKind::NoSuchPage, "The page is not in the drawing", "The page is not in the drawing"),
    (
        SkipKind::Recovered,
        "The page met an internal problem while drawing and may be incomplete",
        "The page met an internal problem while drawing and may be incomplete",
    ),
    (
        SkipKind::ShapeFailed,
        "1 shape left out because DiaCraft met an internal problem drawing it",
        "2 shapes left out because DiaCraft met an internal problem drawing it",
    ),
    (SkipKind::GeometryRow, "1 piece of an outline skipped or drawn by a fallback rule", "2 pieces of outlines skipped or drawn by a fallback rule"),
    (SkipKind::TextNote, "1 text block cut short or laid out approximately", "2 text blocks cut short or laid out approximately"),
    (
        SkipKind::FaceStandIn,
        "1 text block drawn in a stand-in font, as the font the file names is not on this machine",
        "2 text blocks drawn in a stand-in font, as the font the file names is not on this machine",
    ),
    (SkipKind::PatternApproximate, "1 patterned fill drawn approximately", "2 patterned fills drawn approximately"),
    (
        SkipKind::CustomPattern,
        "1 fill or line drawn solid where the file uses a custom pattern",
        "2 fills and lines drawn solid where the file uses a custom pattern",
    ),
    (
        SkipKind::DashesTooMany,
        "1 dashed line drawn solid because the dashes were too fine",
        "2 dashed lines drawn solid because the dashes were too fine",
    ),
    (
        SkipKind::PatternOutsideTable,
        "1 fill or line drawn solid because the pattern's number is not in the list",
        "2 fills and lines drawn solid because the pattern's number is not in the list",
    ),
    (
        SkipKind::StrokeClamped,
        "1 line wider than DiaCraft draws, drawn at the widest it can",
        "2 lines wider than DiaCraft draws, drawn at the widest it can",
    ),
    (SkipKind::LineEndApproximate, "1 line end drawn at a size DiaCraft had to estimate", "2 line ends drawn at a size DiaCraft had to estimate"),
    (SkipKind::CompoundApproximate, "1 double or triple line drawn as bands of one line", "2 double or triple lines drawn as bands of one line"),
    (SkipKind::GradientApproximate, "1 gradient drawn approximately", "2 gradients drawn approximately"),
    (SkipKind::ShadowApproximate, "1 shadow drawn approximately", "2 shadows drawn approximately"),
    (SkipKind::ShadowInner, "1 inner shadow left out or drawn narrower", "2 inner shadows left out or drawn narrower"),
    (SkipKind::BlurFlattened, "1 blurred shadow drawn with a hard edge", "2 blurred shadows drawn with a hard edge"),
    (SkipKind::Glow, "1 glow left out or drawn smaller", "2 glows left out or drawn smaller"),
    (SkipKind::SoftEdges, "1 shape whose soft edges are left out or drawn narrower", "2 shapes whose soft edges are left out or drawn narrower"),
    (SkipKind::Reflection, "1 reflection left out or drawn narrower", "2 reflections left out or drawn narrower"),
    (SkipKind::Bevel, "1 bevel not drawn quite as asked", "2 bevels not drawn quite as asked"),
    (SkipKind::Rotation3d, "1 3-D turn not shown in full yet", "2 3-D turns not shown in full yet"),
    (SkipKind::Sketch, "1 shape drawn without its hand-drawn look", "2 shapes drawn without their hand-drawn look"),
    (
        SkipKind::ThemeUnanswered,
        "1 cell left with plain colors where the file uses a theme",
        "2 cells left with plain colors where the file uses a theme",
    ),
    (
        SkipKind::UnsavedUnanswered,
        "1 cell left at their defaults: the page holds more formulas than DiaCraft works out at once",
        "2 cells left at their defaults: the page holds more formulas than DiaCraft works out at once",
    ),
    (
        SkipKind::DanglingLink,
        "1 shape drawn without the master or style the file does not have",
        "2 shapes drawn without the master or style the file does not have",
    ),
    (
        SkipKind::TextAsOutlines,
        "1 piece of text written as outlines, so it cannot be selected or searched",
        "2 pieces of text written as outlines, so it cannot be selected or searched",
    ),
];

fn skip(kind: SkipKind, count: usize) -> Skipped {
    Skipped { kind, count, first: "shape 4: x".to_owned() }
}

#[test]
fn a_sentence_that_is_no_longer_true_leaves_the_notes_and_the_rest_stay() {
    let gone = "the stencil `Flowers` was not opened: Flowers is not loaded yet.";
    let other = "the stencil `Fruit` was not opened: Fruit is not loaded yet.";
    for (note, left) in [
        (gone.to_owned(), None),
        (format!("{gone}; {other}"), Some(other.to_owned())),
        (format!("{other}; {gone}"), Some(other.to_owned())),
        (format!("{other}; {gone}; 1 stencil name in the file was not opened"), Some(format!("{other}; 1 stencil name in the file was not opened"))),
        (other.to_owned(), Some(other.to_owned())),
    ] {
        let mut warnings = vec!["a page has no part".to_owned(), note.clone()];
        let mut total = 5;
        forget_sentence(&mut warnings, &mut total, gone);
        let expected: Vec<String> = ["a page has no part".to_owned()].into_iter().chain(left.clone()).collect();
        assert_eq!(warnings, expected, "{note}");
        assert_eq!(total, if left.is_some() { 5 } else { 4 }, "{note}");
    }
    let mut warnings = vec!["a".to_owned()];
    let mut total = 0;
    forget_sentence(&mut warnings, &mut total, "");
    assert_eq!((warnings.len(), total), (1, 0), "an empty sentence takes nothing");
}

#[test]
fn a_count_and_a_noun_agree_and_the_sentence_says_what_is_missing() {
    let lines = from_render(&[skip(SkipKind::MetafilePlaceholder, 12)]);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].text, "12 pictures not shown yet (EMF, WMF or StarView)");
    assert_eq!(lines[0].group, Group::NotShown);
    assert_eq!(from_render(&[skip(SkipKind::MetafilePlaceholder, 1)])[0].text, "1 picture not shown yet (EMF, WMF or StarView)");
}

/// The faces a stand-in drew are in the line itself, the count is of text blocks, and the old catch-all does not say "stand-in font".
#[test]
fn a_font_a_stand_in_drew_is_named_in_the_line_and_a_cut_is_not_called_a_stand_in() {
    let named = from_render(&[Skipped { kind: SkipKind::FaceStandIn, count: 7, first: "Liberation Sans (drawn in Ubuntu Light)".to_owned() }]);
    assert_eq!(named.len(), 1);
    assert_eq!(
        named[0].text,
        "7 text blocks drawn in a stand-in font, as the font the file names is not on this machine: Liberation Sans (drawn in Ubuntu Light)"
    );
    assert_eq!((named[0].group, named[0].detail.as_deref()), (Group::Approximate, None));
    let one = from_render(&[Skipped { kind: SkipKind::FaceStandIn, count: 1, first: String::new() }]);
    assert_eq!(one[0].text, "1 text block drawn in a stand-in font, as the font the file names is not on this machine");
    let cut = from_render(&[skip(SkipKind::TextNote, 2)]);
    assert_eq!(cut[0].text, "2 text blocks cut short or laid out approximately");
    assert!(cut[0].detail.as_deref().is_some_and(|d| d.starts_with("For example: ")));
}

#[test]
fn a_line_with_no_direction_has_its_own_sentence_and_is_not_a_stand_in() {
    let one = from_render(&[skip(SkipKind::LineEndNoDirection, 1)]);
    assert_eq!(one[0].text, "1 line with no length to point along, so its line end is left off");
    assert_eq!(one[0].group, Group::NotShown, "the line end is not drawn, which a stand-in would be");
    assert_eq!(
        from_render(&[skip(SkipKind::LineEndNoDirection, 3)])[0].text,
        "3 lines with no length to point along, so their line ends are left off"
    );
    let stand_in = from_render(&[skip(SkipKind::LineEndApproximate, 1)]);
    assert_eq!(stand_in[0].group, Group::Approximate);
    assert!(!stand_in[0].text.contains("no length"), "{stand_in:?}");
}

/// A custom line end (254) is drawn from its master, and the renderer notes one only when the master cannot be drawn as a line end
/// (the cell names none, it is no line end, has no geometry, is past the caps, or has no height) and line end number 4 is drawn in its place. So the sentence says what was
/// drawn and why, and it sits among the stand-ins and not among the shapes left out.
#[test]
fn a_custom_line_end_that_falls_back_says_it_is_drawn_as_number_4_and_is_a_stand_in() {
    let one = from_render(&[skip(SkipKind::CustomLineEnd, 1)]);
    assert_eq!(one[0].text, "1 custom line end drawn as line end number 4, because its master cannot be drawn as a line end");
    assert_eq!(one[0].group, Group::Approximate, "a stand-in is drawn, so it is not among what is not shown");
    let many = from_render(&[skip(SkipKind::CustomLineEnd, 3)]);
    assert_eq!(many[0].text, "3 custom line ends drawn as line end number 4, because their masters cannot be drawn as line ends");
    assert_eq!(many[0].group, Group::Approximate);
    for line in one.iter().chain(&many) {
        assert!(!line.text.contains("not drawn"), "the end is drawn: {line:?}");
    }
}

/// Every line end from 0 to 45 is drawn as its own art, so a line end the renderer notes (a size no source measures, or a size
/// class outside 0 to 6 drawn as class 2) is a size DiaCraft estimated, and the sentence must not say another kind of end was drawn in its place.
#[test]
fn a_line_end_drawn_at_an_estimated_size_says_that_and_not_that_another_kind_was_drawn() {
    let one = from_render(&[skip(SkipKind::LineEndApproximate, 1)]);
    assert_eq!(one[0].text, "1 line end drawn at a size DiaCraft had to estimate");
    assert_eq!(from_render(&[skip(SkipKind::LineEndApproximate, 4)])[0].text, "4 line ends drawn at a size DiaCraft had to estimate");
    assert_eq!(one[0].group, Group::Approximate);
    assert!(!one[0].text.contains("nearest kind"), "{}", one[0].text);
}

/// An object DiaCraft cannot draw and has no picture of is a labelled box, and the list says so, in the not-shown group, with the count and
/// in the number the nouns agree with.
#[test]
fn an_object_shown_as_a_labelled_box_says_so_in_the_not_shown_group() {
    let one = from_render(&[skip(SkipKind::ObjectPlaceholder, 1)]);
    assert_eq!(one[0].text, "1 object DiaCraft cannot draw, shown as a labeled box");
    assert_eq!(one[0].group, Group::NotShown);
    assert_eq!(from_render(&[skip(SkipKind::ObjectPlaceholder, 6)])[0].text, "6 objects DiaCraft cannot draw, shown as labeled boxes");
    assert!(one[0].detail.as_deref().is_some_and(|d| d.starts_with("For example: ")));
}

#[test]
fn what_is_not_shown_comes_before_what_is_approximate_and_a_guide_is_no_gap() {
    let lines = from_render(&[skip(SkipKind::GradientApproximate, 2), skip(SkipKind::Guide, 5), skip(SkipKind::FrameBudget, 3)]);
    assert_eq!(lines.len(), 2, "a guide is not listed: {lines:?}");
    assert_eq!(lines[0].group, Group::NotShown);
    assert_eq!(lines[1].group, Group::Approximate);
    assert!(lines[1].detail.as_deref().is_some_and(|d| d.starts_with("For example: ")));
}

#[test]
fn no_sentence_names_a_class_or_a_rust_word() {
    let kinds = [
        SkipKind::ViewRefused,
        SkipKind::NoSuchPage,
        SkipKind::FrameBudget,
        SkipKind::Cancelled,
        SkipKind::ShapeLimit,
        SkipKind::RowLimit,
        SkipKind::WorkLimit,
        SkipKind::OutOfRange,
        SkipKind::GeometryFailed,
        SkipKind::GeometryRow,
        SkipKind::SectionsCut,
        SkipKind::InfiniteLine,
        SkipKind::TextBudget,
        SkipKind::TextCharBudget,
        SkipKind::TextNote,
        SkipKind::FaceStandIn,
        SkipKind::MissingGlyphs,
        SkipKind::GlyphsCut,
        SkipKind::TextAsOutlines,
        SkipKind::InkNoPicture,
        SkipKind::MetafilePlaceholder,
        SkipKind::PictureUndecoded,
        SkipKind::PictureAdjustment,
        SkipKind::NoPicture,
        SkipKind::ObjectPlaceholder,
        SkipKind::PatternApproximate,
        SkipKind::CustomPattern,
        SkipKind::DashesTooMany,
        SkipKind::PatternOutsideTable,
        SkipKind::StrokeClamped,
        SkipKind::LineEndApproximate,
        SkipKind::LineEndNoDirection,
        SkipKind::CustomLineEnd,
        SkipKind::LineEndMissing,
        SkipKind::CompoundApproximate,
        SkipKind::GradientApproximate,
        SkipKind::ShadowApproximate,
        SkipKind::ShadowInner,
        SkipKind::BlurFlattened,
        SkipKind::Glow,
        SkipKind::SoftEdges,
        SkipKind::Reflection,
        SkipKind::Bevel,
        SkipKind::Rotation3d,
        SkipKind::Sketch,
        SkipKind::ThemeUnanswered,
        SkipKind::UnsavedUnanswered,
        SkipKind::TooDeep,
        SkipKind::DanglingLink,
        SkipKind::Recovered,
        SkipKind::ShapeFailed,
    ];
    for kind in kinds {
        let (_, text) = describe(kind, 3).unwrap_or_else(|| panic!("{kind:?} has no sentence"));
        let class = format!("{kind:?}");
        assert!(!text.contains(&class), "{text:?} names its class {class}");
        assert!(!text.contains("::") && !text.contains('_'), "{text:?}");
        assert!(text.chars().next().is_some_and(char::is_alphanumeric), "{text:?}");
    }
}

#[test]
fn a_sketch_that_was_not_drawn_says_the_shape_is_without_its_look() {
    // The row is only for a sketch that is on and drawn plain.
    let lines = from_render(&[skip(SkipKind::Sketch, 1)]);
    assert_eq!(lines[0].text, "1 shape drawn without its hand-drawn look");
    assert_eq!(lines[0].group, Group::NotShown);
    assert_eq!(from_render(&[skip(SkipKind::Sketch, 3)])[0].text, "3 shapes drawn without their hand-drawn look");
}

/// A theme that did not answer a cell leaves each cell with plain colours: the sentence counts cells and says so.
#[test]
fn a_theme_that_did_not_answer_counts_cells_left_with_plain_colours() {
    let lines = from_render(&[skip(SkipKind::ThemeUnanswered, 2)]);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].text, "2 cells left with plain colors where the file uses a theme");
    assert_eq!(lines[0].group, Group::Approximate);
    let one = from_render(&[skip(SkipKind::ThemeUnanswered, 1)]);
    assert_eq!(one[0].text, "1 cell left with plain colors where the file uses a theme");
}

#[test]
fn the_readers_notes_are_listed_and_the_rest_counted() {
    let lines = from_reading(&["a page has no part".to_owned()], 4);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[1].text, "and 3 more notes");
    assert_eq!(from_reading(&[], 0), Vec::new());
    assert_eq!(from_reading(&["x".to_owned()], 2)[1].text, "and 1 more note");
    // A control character in a note does not reach the screen as one.
    assert!(!from_reading(&["a\u{1b}[31mb".to_owned()], 1)[0].text.contains('\u{1b}'));
}

/// Each sentence as it reads for one and for two, to the letter: what the English window says stays, however the sentence is put together.
#[test]
fn each_finding_reads_as_it_did_for_one_and_for_two() {
    for &(kind, one, two) in FOR_ONE_AND_TWO {
        for (count, words) in [(1, one), (2, two)] {
            let lines = from_render(&[Skipped { kind, count, first: String::new() }]);
            assert_eq!(lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), [words], "{kind:?} {count}");
        }
    }
}

/// The joins round a sentence: the example of the detail, and the notes of the reader that were counted and not listed.
#[test]
fn the_example_and_the_count_of_more_notes_read_as_they_did() {
    let detail = from_render(&[skip(SkipKind::Bevel, 1)]).remove(0).detail;
    assert_eq!(detail.as_deref(), Some("For example: shape 4: x"));
    assert_eq!(from_reading(&[], 1)[0].text, "and 1 more note");
    assert_eq!(from_reading(&[], 2)[0].text, "and 2 more notes");
}
