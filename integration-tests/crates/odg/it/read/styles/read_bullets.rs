//! A list level that places its label by widths, and a bullet's size in per cent, as LibreOffice Draw shows them.

use diacraft_doc::Shape;

use crate::read::styles::read_styles::rect;
use crate::support::drawing::{Drawing, close, cm, num, only, row_cell};
use crate::write::plan::write_core::{open, real};

const LIST: &str = r#"<text:list text:style-name="L1"><text:list-item><text:p text:style-name="P1">a</text:p></text:list-item></text:list>"#;

const V75: &str = r#"text:space-before="0.3cm" text:min-label-width="0.9cm""#;

/// The first row of the shape that holds one item of the list: the level `level` (its attributes after `text:bullet-char`, and its elements), the paragraph's properties `para`.
fn read(level: &str, para: &str) -> Shape {
    read_in("", level, para)
}

/// The same in a drawing whose common styles are `common`.
fn read_in(common: &str, level: &str, para: &str) -> Shape {
    let style = format!(
        r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties {para}/></style:style>
        <text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="•">{level}</text:list-level-style-bullet><text:list-level-style-bullet text:level="2" text:bullet-char="•"/></text:list-style>"#
    );
    only(&Drawing::a4().common(common).auto(&style).page(&rect("none", LIST)).read().0).clone()
}

/// A level by widths that places the words of the first line `gap` inches after the bullet, in a paragraph with the indents `left` and `first` inches, in a drawing whose default paragraph style
/// states the tab distance `tab`.
fn after_the_bullet(left: f64, first: f64, gap: f64, tab: Option<&str>) -> Shape {
    let common = tab.map_or(String::new(), |tab| {
        format!(
            r#"<style:default-style style:family="paragraph"><style:paragraph-properties style:tab-stop-distance="{tab}"/></style:default-style>"#
        )
    });
    let widths = format!(r#"text:space-before="{}in" text:min-label-width="{gap}in""#, -gap);
    read_in(&common, &level(&widths, ""), &format!(r#"fo:margin-left="{left}in" fo:text-indent="{}in""#, first + gap))
}

/// A level with the widths `widths` on its properties and `size` on its text properties.
fn level(widths: &str, size: &str) -> String {
    format!(r#"<style:list-level-properties {widths}/><style:text-properties {size}/>"#)
}

/// The value of the row's cell `name`, or `None` when the row holds none.
fn of(shape: &Shape, name: &str) -> Option<f64> {
    row_cell(shape, "Paragraph", None, 0, name).map(|cell| num(Some(cell)))
}

#[track_caller]
fn places(shape: &Shape, left: f64, first: f64, gap: f64) {
    for (name, wanted) in [("IndLeft", left), ("IndFirst", first), ("TextPosAfterBullet", gap)] {
        match of(shape, name) {
            Some(value) => close(value, cm(wanted)),
            None => close(0.0, cm(wanted)),
        }
    }
}

#[test]
fn odg_bullets_v75_a_level_by_widths_gives_the_indents_the_gap_and_the_size() {
    let shape = read(&level(V75, r#"fo:font-size="45%""#), "");
    // The words stand at `IndLeft`, the first stop right of the bullet: no cell says so.
    places(&shape, 1.2, -0.9, 0.0);
    assert_eq!(of(&shape, "TextPosAfterBullet"), None);
    close(of(&shape, "BulletFontSize").unwrap(), -0.45);
    let margined = read(&level(V75, r#"fo:font-size="45%""#), r#"fo:margin-left="0.5cm""#);
    places(&margined, 1.7, -0.9, 0.9);
    assert_eq!(of(&read(&level(V75, r#"fo:font-size="100%""#), ""), "BulletFontSize"), None);
    close(of(&read(&level(V75, ""), ""), "BulletFontSize").unwrap(), -0.45);
}

#[test]
fn odg_bullets_v115_the_paragraph_s_indent_moves_the_bullet_and_the_first_line() {
    places(&read(&level(V75, r#"fo:font-size="45%""#), r#"fo:text-indent="0.4cm""#), 1.2, -0.5, 0.9);
}

#[test]
fn odg_bullets_v115_a_level_with_empty_properties_has_no_gap_but_a_thousandth_of_a_centimetre() {
    let shape = read("<style:list-level-properties/>", "");
    assert_eq!((of(&shape, "IndLeft"), of(&shape, "IndFirst")), (None, None));
    close(of(&shape, "TextPosAfterBullet").unwrap(), cm(0.001));
    close(of(&shape, "BulletFontSize").unwrap(), -0.45);
}

#[test]
fn odg_bullets_v115_a_size_is_held_to_the_limits_and_a_relative_size_is_not_looked_at() {
    let size = |props: &str| of(&read(&level(V75, props), ""), "BulletFontSize");
    assert_eq!(size(r#"fo:font-size="20%""#), Some(-0.25));
    assert_eq!(size(r#"fo:font-size="25%""#), Some(-0.25));
    assert_eq!(size(r#"fo:font-size="400%""#), Some(-4.0));
    assert_eq!(size(r#"fo:font-size="500%""#), None);
    assert_eq!(size(r#"text:bullet-relative-size="80%""#), Some(-0.45));
    close(size(r#"fo:font-size="12pt""#).unwrap(), 12.0 / 72.0);
}

#[test]
fn odg_bullets_a_distance_moves_the_bullet_and_the_words_never_start_inside_it() {
    // The bullet stands the distance further left.
    let far = read(&level(&format!(r#"{V75} text:min-label-distance="0.2cm""#), ""), "");
    places(&far, 1.2, -1.1, 0.0);
    // A first line that would start left of the bullet's place: the bullet stands at the left edge and the gap is the least.
    let clipped = read(&level(V75, ""), r#"fo:text-indent="-2cm""#);
    places(&clipped, 1.2, -1.2, 0.001);
}

#[test]
fn odg_bullets_the_widths_count_in_the_mode_label_alignment_and_without_them_the_alignment_does() {
    let aligned = r#"<style:list-level-label-alignment fo:margin-left="0.8cm" fo:text-indent="-0.8cm"/>"#;
    let both = format!(
        r#"<style:list-level-properties text:list-level-position-and-space-mode="label-alignment" {V75}>{aligned}</style:list-level-properties>"#
    );
    places(&read(&both, ""), 1.2, -0.9, 0.0);
    // The default mode, with the alignment and no width: read by the alignment, with no size and no gap made of it.
    let alignment = format!("<style:list-level-properties>{aligned}</style:list-level-properties>");
    let shape = read(&alignment, "");
    places(&shape, 0.8, -0.8, 0.0);
    assert_eq!(of(&shape, "BulletFontSize"), None);
    // Stated to place by widths, the alignment is not looked at.
    let stated = format!(
        r#"<style:list-level-properties text:list-level-position-and-space-mode="label-width-and-position">{aligned}</style:list-level-properties>"#
    );
    let shape = read(&stated, "");
    assert_eq!((of(&shape, "IndLeft"), of(&shape, "IndFirst")), (None, None));
}

/// StarOffice, OpenOffice.org and programs made from them leave the properties out of the first of their ten levels: the number of levels counts, not the missing element, so that level is read by widths.
#[test]
fn odg_bullets_v115_the_first_of_ten_levels_with_no_properties_is_read_by_widths() {
    let levels: String = (1..=10)
        .map(|n| {
            let properties = if n == 1 { "" } else { "<style:list-level-properties/>" };
            format!(r#"<text:list-level-style-bullet text:level="{n}" text:bullet-char="•">{properties}</text:list-level-style-bullet>"#)
        })
        .collect();
    let style = format!(r#"<text:list-style style:name="L1">{levels}</text:list-style>"#);
    let shape = only(&Drawing::a4().auto(&style).page(&rect("none", LIST)).read().0).clone();
    close(of(&shape, "TextPosAfterBullet").unwrap(), cm(0.001));
    close(of(&shape, "BulletFontSize").unwrap(), -0.45);
}

/// A list of one level with no `style:list-level-properties` is what DiaCraft 0.3.0 wrote for a bulleted line with no indents, and only DiaCraft writes it (LibreOffice writes all ten levels, each with its
/// properties): it is read as before, and the widths rule does not count for it.
#[test]
fn odg_bullets_v115_a_list_of_one_level_with_no_properties_is_read_as_diacraft_wrote_it() {
    let bare = r#"<text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="•"/></text:list-style>"#;
    let drawing = Drawing::a4().auto(bare).page(&rect("none", LIST));
    let shape = only(&drawing.read().0).clone();
    close(of(&shape, "Bullet").unwrap(), 1.0);
    for name in ["BulletStr", "BulletFont", "IndLeft", "IndFirst", "TextPosAfterBullet", "BulletFontSize"] {
        assert_eq!(of(&shape, name), None, "{name}");
    }
    let file = open(&drawing);
    let saved = real(&file.doc, &file.bytes, &file.index).unwrap();
    assert!(!saved.edited && saved.bytes == file.bytes, "opening is no edit");
    let sized = r#"<style:text-properties fo:font-size="0.35277777778cm" style:font-size-asian="0.35277777778cm" style:font-size-complex="0.35277777778cm"/>"#;
    let style = format!(
        r#"<text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="•">{sized}</text:list-level-style-bullet></text:list-style>"#
    );
    let shape = only(&Drawing::a4().auto(&style).page(&rect("none", LIST)).read().0).clone();
    for name in ["IndLeft", "IndFirst", "TextPosAfterBullet"] {
        assert_eq!(of(&shape, name), None, "{name}");
    }
    close(of(&shape, "BulletFontSize").unwrap(), cm(0.35277777778));
}

/// The same list of one level with an empty properties element is a level by widths: DiaCraft wrote no such element.
#[test]
fn odg_bullets_v115_a_list_of_one_level_with_empty_properties_is_read_by_widths() {
    let empty = r#"<text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="•"><style:list-level-properties/></text:list-level-style-bullet></text:list-style>"#;
    let shape = only(&Drawing::a4().auto(empty).page(&rect("none", LIST)).read().0).clone();
    close(of(&shape, "TextPosAfterBullet").unwrap(), cm(0.001));
    close(of(&shape, "BulletFontSize").unwrap(), -0.45);
}

/// The reader makes a `TextPosAfterBullet` cell for every gap that a row with none would not show, a quarter of an inch among them, and none for the gap that the stops give.
#[test]
fn odg_bullets_bul_r4_a_gap_that_the_stops_give_is_no_cell_and_every_other_gap_is_one() {
    // `IndLeft`, `IndFirst`, the gap the level gives, the drawing's tab distance and the cell, all in inches.
    for (left, first, gap, tab, cell) in [
        (0.0, 0.0, 0.5, None, None),
        (0.0, 0.0, 0.25, None, Some(0.25)),
        (0.0, 0.0, 0.3, None, Some(0.3)),
        (0.0, 0.0, 0.3, Some("0.3in"), None),
        (0.0, 0.0, 0.5, Some("0.3in"), Some(0.5)),
        (0.25, -0.25, 0.25, None, None),
        (0.3, 0.0, 0.2, None, None),
        (0.3, 0.0, 0.3, None, Some(0.3)),
        (0.5, -0.4, 0.4, None, None),
        (0.5, -0.1, 0.1, None, None),
        (0.5, -0.1, 0.4, None, Some(0.4)),
    ] {
        let shape = after_the_bullet(left, first, gap, tab);
        close(of(&shape, "IndLeft").unwrap_or(0.0), left);
        close(of(&shape, "IndFirst").unwrap_or(0.0), first);
        let made = of(&shape, "TextPosAfterBullet");
        match cell {
            Some(wanted) => close(made.unwrap_or_else(|| panic!("({left}, {first}, {gap}, {tab:?}): no cell")), wanted),
            None => assert_eq!(made, None, "({left}, {first}, {gap}, {tab:?})"),
        }
    }
}
