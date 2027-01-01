use super::*;

fn heading() -> Block {
    Block::Text { kind: TextKind::Heading { level: 1, anchor: None, listed: true }, runs: Vec::new() }
}

fn paragraph() -> Block {
    Block::Text { kind: TextKind::Paragraph, runs: Vec::new() }
}

fn picture(wide: bool) -> Block {
    Block::Picture(Picture { slot: 0, alt: String::new(), caption: Vec::new(), width: 1.0, height: 1.0, wide })
}

#[test]
fn a_wide_picture_and_the_headings_right_above_it_stand_on_a_turned_page() {
    let blocks = [heading(), paragraph(), heading(), heading(), picture(true), paragraph(), picture(false)];
    assert_eq!(turned(&blocks), [false, false, true, true, true, false, false]);
}

#[test]
fn headings_above_a_picture_that_is_not_wide_stay_upright() {
    assert_eq!(turned(&[heading(), picture(false), heading()]), [false, false, false]);
}
