use diacraft_report::Style as Marks;

use super::*;
use crate::prose::Paper;

fn letter(margin: f64) -> ProseOptions {
    ProseOptions { paper: Paper::Letter, margin, ..ProseOptions::default() }
}

#[test]
fn a_turned_sheet_has_the_paper_and_the_room_the_other_way_round() {
    let db = FontDb::bundled();
    let style = Style::of(&db, &letter(1.0));
    assert_eq!(style.area(false), Area { paper: Size::new(8.5, 11.0), text: Rect::new(1.0, 1.0, 7.5, 10.0) });
    assert_eq!(style.area(true), Area { paper: Size::new(11.0, 8.5), text: Rect::new(1.0, 1.0, 10.0, 7.5) });
    assert_eq!(style.rooms(), Rooms { upright: 9 * 72_000, turned: 468_000 });
    assert_eq!(style.down(false, 36_000), 1.5);
}

#[test]
fn the_line_at_the_foot_keeps_its_room_under_a_text_without_a_margin() {
    let db = FontDb::bundled();
    assert_eq!(Style::of(&db, &letter(0.0)).area(false).text, Rect::new(0.0, 0.0, 8.5, 10.5));
}

#[test]
fn code_is_set_in_the_face_of_one_width_and_text_in_the_default_one() {
    let db = FontDb::bundled();
    let style = Style::of(&db, &ProseOptions::default());
    let code = Marks { code: true, ..Marks::default() };
    let fixed = db.resolve("monospace", FontStyle::default()).face.family().to_owned();
    assert_eq!(style.letters(Role::Body, code, false).font, fixed);
    assert_eq!(style.letters(Role::Code, Marks::default(), false).font, fixed);
    let text = style.letters(Role::Body, Marks::default(), false);
    assert_eq!((Some(text.font), text.asian_font.as_str(), text.complex_font.as_str()), (db.default_family(), "", ""));
    assert_ne!(Some(fixed), db.default_family());
}

#[test]
fn a_bold_run_is_bold_in_every_script_and_a_link_has_two_signs() {
    let db = FontDb::bundled();
    let style = Style::of(&db, &ProseOptions::default());
    let bold = Marks { bold: true, ..Marks::default() };
    assert_eq!(style.letters(Role::Body, bold, false).style, 1 | 16);
    assert_eq!(style.letters(Role::Heading(2), Marks::default(), false).style, 1 | 16, "a heading is bold by itself");
    let link = style.letters(Role::Body, Marks::default(), true);
    assert_eq!((link.style & style::UNDERLINE, link.color), (style::UNDERLINE, LINK));
    assert!((link.size - 10.5 / 72.0).abs() < 1e-12, "the text is of 10.5 points: {}", link.size * 72.0);
}

#[test]
fn heights_and_inches_turn_into_each_other() {
    assert_eq!(inches(72_000), 1.0);
    assert_eq!((units(1.0), units(0.000_001), units(-3.0), units(f64::NAN)), (72_000, 1, 0, 0));
}
