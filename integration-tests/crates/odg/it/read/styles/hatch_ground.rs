//! **A style that turns a hatch on over an opacity its parents state gives the ground the share too**, as one that states the opacity beside the hatch does. A solid fill gets no
//! ground cell.

use crate::read::styles::read_styles::{graphic, rect};
use crate::support::drawing::{Drawing, cell, close, num, only};

/// A drawing whose shape's style has `child` over a common style of `parent`.
fn read(parent: &str, child: &str) -> diacraft_doc::Document {
    Drawing::a4().common(&graphic("Base", None, parent)).auto(&graphic("gr1", Some("Base"), child)).page(&rect("gr1", "")).read().0
}

#[test]
fn a_hatch_turned_on_over_a_parents_opacity_gives_its_ground_the_share_and_a_solid_fill_gets_none() {
    let hatch = r##"draw:fill="hatch" draw:fill-hatch-name="H" draw:fill-hatch-solid="true" draw:fill-color="#ffcc00""##;
    let doc = read(r#"draw:opacity="25%""#, hatch);
    let shape = only(&doc);
    close(num(cell(shape, "FillBkgndTrans")), 0.75);
    // The marks' share is the parent's to say, and the shape inherits it: both cells read 0.75.
    let parent = doc.styles.iter().find(|s| s.name_u.as_deref() == Some("Base")).expect("the parent");
    close(num(parent.sheet.cell("FillForegndTrans")), 0.75);
    assert!(cell(shape, "FillForegndTrans").is_none(), "the shape holds no share of its own for the marks");
    // A style that says the ground is solid alone turns it on too, over a parent's hatch with none.
    let doc = read(r##"draw:fill="hatch" draw:fill-hatch-name="H" draw:opacity="25%""##, r##"draw:fill-hatch-solid="true""##);
    close(num(cell(only(&doc), "FillBkgndTrans")), 0.75);
    let doc = read(r#"draw:opacity="25%""#, r##"draw:fill="solid" draw:fill-color="#ffcc00""##);
    assert!(cell(only(&doc), "FillBkgndTrans").is_none(), "a solid fill draws no ground");
}
