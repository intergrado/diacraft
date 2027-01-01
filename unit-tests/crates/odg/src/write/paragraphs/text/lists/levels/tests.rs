use super::{LabelPlace, ListLevels};
use crate::limits::Limits;
use crate::read::values::label_widths::Widths;
use crate::write::WriteWork;
use crate::write::markup::scan::{Fam, StyleDef};

const PIXEL: &str =
    "<office:binary-data>iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==</office:binary-data>";

fn def(bytes: &str) -> StyleDef {
    StyleDef {
        family: Fam::List,
        qname: "text:list-style".to_owned(),
        name: "L1".to_owned(),
        name_value: (0, 0),
        lead: 0,
        open: (0, bytes.len()),
        empty: false,
        close_start: bytes.len(),
        end: bytes.len(),
        scope: 0,
        props: [None, None, None],
    }
}

fn levels(style: &str) -> ListLevels {
    let mut work = WriteWork::default();
    ListLevels::of_the_part(style.as_bytes(), &def(style), &mut work, &Limits::default())
        .unwrap_or_else(|error| panic!("the style did not read: {error}"))
}

fn place(space: f64, width: f64, distance: f64) -> LabelPlace {
    LabelPlace::Widths(Widths { space: space / 2.54, width: width / 2.54, distance: distance / 2.54 })
}

fn same_place(level: &super::Level, wanted: LabelPlace) -> bool {
    match (level.place, wanted) {
        (LabelPlace::Widths(a), LabelPlace::Widths(b)) => {
            (a.space - b.space).abs() < 1e-9 && (a.width - b.width).abs() < 1e-9 && (a.distance - b.distance).abs() < 1e-9
        }
        (LabelPlace::Aligned(a), LabelPlace::Aligned(b)) => a == b,
        _ => false,
    }
}

fn bullet(level: usize, space: f64, width: f64, mark: &str) -> String {
    format!(
        r#"<text:list-level-style-bullet text:level="{level}" text:bullet-char="{mark}"><style:list-level-properties text:space-before="{space}cm" text:min-label-width="{width}cm"/></text:list-level-style-bullet>"#
    )
}

fn picture(level: usize, space: f64, width: f64) -> String {
    format!(
        r#"<text:list-level-style-image text:level="{level}"><style:list-level-properties text:space-before="{space}cm" text:min-label-width="{width}cm"/>{PIXEL}</text:list-level-style-image>"#
    )
}

fn listed(levels: &str) -> String {
    format!(r#"<text:list-style style:name="L1">{levels}</text:list-style>"#)
}

#[test]
fn a_picture_level_keeps_its_width_and_leaves_the_level_before_its_own() {
    let style = listed(&format!("{}{}{}", bullet(1, 0.3, 0.9, "●"), picture(2, 1.6, 0.8), bullet(3, 2.3, 0.6, "–")));
    let levels = levels(&style);
    let one = levels.level(1).expect("level 1");
    assert!(same_place(one, place(0.3, 0.9, 0.0)), "level 1 keeps its width: {one:?}");
    let two = levels.level(2).expect("the picture level");
    assert!(same_place(two, place(1.6, 0.8, 0.0)), "the picture level keeps its width: {two:?}");
    let three = levels.level(3).expect("level 3");
    assert!(same_place(three, place(2.3, 0.6, 0.0)), "level 3 keeps its width: {three:?}");
    assert!(!levels.numbered, "a style without numbers is not numbered");
}

#[test]
fn a_picture_at_the_first_level_keeps_its_width_and_the_dot_after_it_its_own() {
    let style = listed(&format!("{}{}", picture(1, 1.6, 0.8), bullet(2, 0.3, 0.9, "○")));
    let levels = levels(&style);
    let one = levels.level(1).expect("the picture level");
    assert!(same_place(one, place(1.6, 0.8, 0.0)), "the picture level keeps its width: {one:?}");
    let two = levels.level(2).expect("the dot level");
    assert!(same_place(two, place(0.3, 0.9, 0.0)), "the dot level keeps its own width: {two:?}");
    assert!(!levels.numbered, "a picture and a dot are no numbers");
}

#[test]
fn a_style_of_pictures_alone_keeps_each_its_width() {
    let style = listed(&format!("{}{}", picture(1, 0.3, 0.9), picture(2, 1.6, 0.8)));
    let levels = levels(&style);
    let one = levels.level(1).expect("the first picture level");
    assert!(same_place(one, place(0.3, 0.9, 0.0)), "the first picture level keeps its width: {one:?}");
    let two = levels.level(2).expect("the second picture level");
    assert!(same_place(two, place(1.6, 0.8, 0.0)), "the second picture level keeps its width: {two:?}");
    assert!(!levels.numbered, "pictures alone are no numbers");
}

#[test]
fn a_numbered_level_after_a_picture_is_numbered_and_keeps_its_width() {
    let numbered = r#"<text:list-level-style-number text:level="2" text:num-format="1" text:num-suffix="."><style:list-level-properties text:space-before="0.3cm" text:min-label-width="0.9cm"/></text:list-level-style-number>"#;
    let style = listed(&format!("{}{numbered}", picture(1, 1.6, 0.8)));
    let levels = levels(&style);
    let two = levels.level(2).expect("the numbered level");
    assert!(!two.bullet, "the numbered level is not a bullet");
    assert!(same_place(two, place(0.3, 0.9, 0.0)), "the numbered level keeps its width: {two:?}");
    assert!(levels.numbered, "the style shows a number");
}
