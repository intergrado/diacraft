use super::super::*;
use crate::write::paragraphs::runs::tests::*;
use diacraft_doc::Cell;

fn unsaid(paragraph: bool, cells: &[(&str, Cell)]) -> bool {
    row_holds_unsaid(&row(cells), paragraph)
}

/// A run's size of 0 is written as another size, and of its two strike-throughs the file says one.
#[test]
fn a_run_of_no_size_or_of_both_strikes_holds_what_its_style_does_not_give_back() {
    assert!(unsaid(false, &[("Size", number(0.0))]));
    assert!(!unsaid(false, &[("Size", number(0.25))]));
    assert!(unsaid(false, &[("Strikethru", number(1.0)), ("DoubleStrikethrough", number(1.0))]));
    assert!(!unsaid(false, &[("Strikethru", number(1.0)), ("DoubleStrikethrough", number(0.0))]));
    assert!(!unsaid(false, &[("Strikethru", number(0.0)), ("DoubleStrikethrough", number(1.0))]));
    assert!(!unsaid(false, &[("Style", number(3.0)), ("SpLine", number(0.0))]), "a paragraph's cell in a run's row is no cell of it");
}

/// Words that are not see-through have no attribute that says so, and a row with that cell reads back without it.
#[test]
fn a_run_whose_transparency_is_none_holds_what_its_style_does_not_give_back() {
    assert!(unsaid(false, &[("ColorTrans", number(0.0))]));
    assert!(!unsaid(false, &[("ColorTrans", number(0.5))]) && !unsaid(false, &[("ColorTrans", number(1.0))]) && !unsaid(false, &[]));
    assert!(!unsaid(true, &[("ColorTrans", number(0.0))]), "a run's cell in a paragraph's row is no cell of it");
}

#[test]
fn a_line_spacing_of_zero_is_said_by_no_attribute() {
    assert!(unsaid(true, &[("SpLine", number(0.0))]));
    assert!(!unsaid(true, &[("SpLine", number(-1.2))]));
    assert!(!unsaid(true, &[("SpLine", number(0.3))]));
    assert!(!unsaid(true, &[("Size", number(0.0))]), "a run's cell in a paragraph's row is no cell of it");
}

/// The reader gives a later row that says no alignment the left, and the first one what the shape gives.
#[test]
fn a_later_paragraph_row_with_no_alignment_holds_what_its_style_does_not_say() {
    let later = |cells: &[(&str, Cell)]| row_holds_unsaid(&Row { ix: Some(1), ..row(cells) }, true);
    assert!(later(&[]) && later(&[("IndLeft", number(0.5))]));
    assert!(!later(&[("HorzAlign", number(1.0)), ("SpLine", number(-1.2))]));
    assert!(!unsaid(true, &[("IndLeft", number(0.5))]), "the first row takes the shape's");
    assert!(!row_holds_unsaid(&Row { ix: Some(1), ..row(&[("Size", number(0.25))]) }, false), "a run's row has no alignment");
}

/// The reader gives a later row that says no line height a single line, so a row of the drawing that says none, and shows 1.2 lines, is carried.
#[test]
fn a_later_paragraph_row_with_no_line_spacing_holds_what_its_style_does_not_say() {
    let later = |cells: &[(&str, Cell)]| row_holds_unsaid(&Row { ix: Some(1), ..row(cells) }, true);
    assert!(later(&[("HorzAlign", number(1.0))]), "no line spacing");
    assert!(!later(&[("HorzAlign", number(1.0)), ("SpLine", number(-1.0))]));
    assert!(!unsaid(true, &[("HorzAlign", number(1.0))]), "the first row takes the shape's");
}

/// What a paragraph says of its bullet is the list style's, and one that shows no bullet is in no list. A cell that holds its default is no loss.
#[test]
fn the_cells_of_a_bullet_beside_no_bullet_have_no_place_in_the_file() {
    for (name, cell, default) in [
        ("BulletFontSize", number(-0.5), number(-1.0)),
        ("BulletStr", words("*"), words("")),
        ("BulletFont", words("Courier"), words("0")),
        ("BulletFont", number(4.0), number(0.0)),
    ] {
        assert!(unsaid(true, &[(name, cell.clone())]), "{name}, and no word of a bullet");
        assert!(unsaid(true, &[(name, cell.clone()), ("Bullet", number(0.0))]), "{name} beside a bullet of 0");
        assert!(!unsaid(true, &[(name, cell), ("Bullet", number(1.0))]), "{name} beside a bullet");
        assert!(!unsaid(true, &[(name, default)]), "{name} of its default");
    }
    assert!(!unsaid(true, &[("BulletFont", words("")), ("BulletFontSize", Cell::default())]), "cells that say nothing");
}

/// The cells that a style has an attribute for are the ones the writer makes a group or a list of, in each kind of row; the size of complex scripts needs none at its default alone.
#[test]
fn a_cell_that_no_attribute_says_is_told_from_the_ones_a_style_says() {
    for name in ["Size", "Style", "Color", "FontScale", "ComplexScriptFont", "LangID"] {
        assert!(!has_no_attribute(name, &number(1.0), false) && has_no_attribute(name, &number(1.0), true), "{name} is a run's");
    }
    for name in ["HorzAlign", "Flags", "SpLine", "IndFirst", "Bullet", "BulletFontSize"] {
        assert!(!has_no_attribute(name, &number(1.0), true) && has_no_attribute(name, &number(1.0), false), "{name} is a paragraph's");
    }
    for name in ["Locale", "TextPosAfterBullet"] {
        assert!(has_no_attribute(name, &number(0.5), true) && has_no_attribute(name, &number(0.5), false), "{name}");
    }
    // A transparency is a run's, when it is a share from 0 to 1.
    for share in [0.0, 0.5, 1.0] {
        assert!(!has_no_attribute("ColorTrans", &number(share), false) && has_no_attribute("ColorTrans", &number(share), true), "{share}");
    }
    for no_share in [1.5, -0.5] {
        assert!(has_no_attribute("ColorTrans", &number(no_share), false), "{no_share}");
    }
    assert!(!has_no_attribute("ComplexScriptSize", &number(-1.0), false) && has_no_attribute("ComplexScriptSize", &number(0.2), false));
}

/// A list style gives back no gap of 0 or that the stops give, no size in inches, no share that LibreOffice does not draw and no indents that its widths cannot say.
#[test]
fn a_bulleted_row_holds_what_its_list_style_does_not_give_back() {
    let bulleted = |cells: &[(&str, f64)]| {
        let mut all = vec![("Bullet", number(1.0))];
        all.extend(cells.iter().map(|(name, value)| (*name, number(*value))));
        unsaid(true, &all)
    };
    assert!(bulleted(&[("TextPosAfterBullet", 0.0)]) && bulleted(&[("TextPosAfterBullet", 0.5)]), "a gap of nothing, and the one the stops give");
    assert!(!bulleted(&[("TextPosAfterBullet", 0.25)]) && !bulleted(&[("TextPosAfterBullet", 0.4)]));
    assert!(bulleted(&[("BulletFontSize", -5.0)]) && bulleted(&[("BulletFontSize", -0.1)]));
    assert!(!bulleted(&[("BulletFontSize", -0.8)]) && !bulleted(&[("BulletFontSize", -1.0)]) && !bulleted(&[("BulletFontSize", -4.0)]));
    assert!(bulleted(&[("IndFirst", -0.25)]), "the bullet left of the text's edge");
    assert!(bulleted(&[("BulletFontSize", 0.2)]) && bulleted(&[("BulletFontSize", 0.0)]), "a size in inches, and one of 0");
    assert!(!bulleted(&[("BulletFontSize", -0.8), ("IndLeft", 0.25), ("IndFirst", -0.25)]));
    assert!(!unsaid(true, &[("TextPosAfterBullet", number(0.0))]), "a line with no bullet is in no list");
}
