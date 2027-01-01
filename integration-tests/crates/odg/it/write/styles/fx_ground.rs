//! **The ground of a hatch comes back as the drawing holds it** through a save into the file: none for a new hatch with a share for its marks alone, the one it had for a hatch
//! set or unset on a shape.

use diacraft_doc::{Document, Shape};
use diacraft_odg::{Limits, read};

use crate::support::drawing::Drawing;
use crate::write::model::plan::model_safe::rect;
use crate::write::plan::write_core::{open_bytes, real, shape_mut};
use crate::write::styles::fx_native::{SHARES, SHARES_OF_A_FILL, a_file, a_new_shape_of, lines, with_pattern, with_shares};

/// The reader gives a hatch over its ground the marks' share for both (one `draw:opacity`), so a model whose ground holds none has it taken out in DiaCraft's data.
#[test]
fn the_shares_of_a_hatch_of_a_new_shape_in_a_file_come_back_as_the_cells_they_were() {
    for pattern in [4u8, 13] {
        for shares in SHARES {
            let (_bytes, mut o) = a_file();
            let id = a_new_shape_of(&mut o, "H");
            with_pattern(&mut o.doc, id, pattern, "#a02010", "#fff0c0");
            with_shares(shape_mut(&mut o.doc, 0, id), shares);
            let shapes = |doc: &diacraft_doc::Document| {
                let page = doc.pages.iter().find(|p| !p.background).unwrap();
                let shape = page.shapes.iter().find(|s| s.name_u.as_deref() == Some("H")).unwrap();
                lines(shape, &SHARES_OF_A_FILL)
            };
            let want = shapes(&o.doc);
            let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("pattern {pattern}, shares {shares:?}: {e}"));
            let (back, _) = read(&saved.bytes, &Limits::default()).unwrap();
            assert_eq!(shapes(&back), want, "pattern {pattern}, shares {shares:?}");
        }
    }
}

/// The fill shares of the one shape of `doc`.
fn shares_of(doc: &Document) -> Vec<String> {
    let page = doc.pages.iter().find(|p| !p.background).unwrap();
    lines(page.shapes.iter().next().unwrap(), &SHARES_OF_A_FILL)
}

/// The shape named `H`.
fn shares_shape(doc: &Document) -> &Shape {
    let page = doc.pages.iter().find(|p| !p.background).unwrap();
    page.shapes.iter().find(|s| s.name_u.as_deref() == Some("H")).unwrap()
}

/// A shape of a file that is solid and half clear is set to a hatch: the one `draw:opacity` the file holds stays, and a ground the model has none of would read back half clear. It is taken out in
/// DiaCraft's data.
#[test]
fn a_hatch_set_on_a_transparent_shape_of_a_file_keeps_its_ground_as_it_was() {
    let auto = r##"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="solid" draw:fill-color="#336699" draw:opacity="50%"/></style:style>"##;
    let bytes = Drawing::a4().auto(auto).page(&rect("gr1", "2cm")).bytes();
    let mut o = open_bytes(bytes);
    let id = o.doc.pages.iter().find(|p| !p.background).unwrap().shapes.iter().next().unwrap().id;
    with_pattern(&mut o.doc, id, 4, "#202020", "#ffff00");
    let want = shares_of(&o.doc);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let (back, _) = read(&saved.bytes, &Limits::default()).unwrap();
    assert_eq!(shares_of(&back), want, "set to a hatch");
}

/// A hatch whose marks and ground are as clear as each other says both with its one `draw:opacity`. Set to solid, the file says it of the marks alone, and the ground rides in DiaCraft's data.
#[test]
fn a_hatch_of_equal_shares_set_to_solid_keeps_its_ground() {
    let (_bytes, mut o) = a_file();
    let id = a_new_shape_of(&mut o, "H");
    with_pattern(&mut o.doc, id, 4, "#202020", "#ffff00");
    with_shares(shape_mut(&mut o.doc, 0, id), (Some(0.5), Some(0.5)));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let mut again = open_bytes(saved.bytes);
    let id = shares_shape(&again.doc).id;
    with_pattern(&mut again.doc, id, 1, "#202020", "#ffff00");
    let want = lines(shares_shape(&again.doc), &SHARES_OF_A_FILL);
    let saved = real(&again.doc, &again.bytes, &again.index).unwrap_or_else(|e| panic!("{e}"));
    let (back, _) = read(&saved.bytes, &Limits::default()).unwrap();
    assert_eq!(lines(shares_shape(&back), &SHARES_OF_A_FILL), want, "set back to solid");
}
