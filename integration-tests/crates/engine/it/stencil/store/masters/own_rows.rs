//! **A master is found again though a shape made from it has a row of its own that changes how a save writes the master**: a row of letters, paragraphs or tabs that only the words of the shape
//! name stays in the master, and a path in whose gap the shape has a row keeps its numbers. The save beside it has other reasons to change the master, so what the file holds is neither the stencil's master
//! nor what the save of a drawing without the shape would hold.
//!
//! No master here has a GUID. The drawing is a new one, whose first save writes the master as DiaCraft does: a shape comes into it by a paste from a drawing built in code, or by a drop and an edit.

use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::{Value, json};

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::shapes::edit::doc;
use crate::stencil::store::masters::dropped_again::{drop_odd, opened};
use crate::stencil::store::stencil_open::{CT_STENCIL, box_cells};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

/// How the shape gets its row.
enum Way {
    /// It is pasted from another drawing with this of its own.
    Pasted(&'static str),
    /// It is dropped, and this command is run on it.
    Edited(&'static str, Value),
}

/// What a master holds, and how a shape made from it gets a row of its own.
struct Case {
    what: &'static str,
    master: String,
    way: Way,
}

/// An open path of the two rows `first` and `last` that says nothing of `NoFill`, which a save gives it.
fn line(first: u32, last: u32) -> String {
    format!(
        r#"<Section N="Geometry" IX="1"><Row T="MoveTo" IX="{first}"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="{last}"><Cell N="X" V="1"/><Cell N="Y" V="1"/></Row></Section>"#
    )
}

fn cases() -> Vec<Case> {
    let boxed = box_cells(1.0, 1.0);
    let worded = |section: &str, row: &str, words: &str| {
        format!(r#"{boxed}{}<Section N="{section}"><Row IX="0"/><Row IX="1">{row}</Row></Section><Text>{words}</Text>"#, line(1, 2))
    };
    let letters = || worded("Character", r#"<Cell N="Style" V="1"/>"#, "ab");
    let paragraphs = || worded("Paragraph", r#"<Cell N="HorzAlign" V="0"/>"#, "a\nb");
    let gap = || format!("{boxed}{}", line(1, 4));
    vec![
        Case { what: "a pasted row of letters", master: letters(), way: Way::Pasted(r#"<Text>a<cp IX="1"/>b</Text>"#) },
        Case { what: "a pasted row of paragraphs", master: paragraphs(), way: Way::Pasted("<Text>a\n<pp IX=\"1\"/>b</Text>") },
        Case {
            what: "a pasted row of tabs",
            master: worded("Tabs", r#"<Cell N="Position0" V="0.5"/><Cell N="Alignment0" V="0"/>"#, "a\tb"),
            way: Way::Pasted("<Text>a\n<tp IX=\"1\"/>\tb</Text>"),
        },
        Case {
            what: "a pasted row in the gap of a path",
            master: gap(),
            way: Way::Pasted(r#"<Section N="Geometry" IX="1"><Row T="LineTo" IX="2"><Cell N="X" V="0.5"/><Cell N="Y" V="0"/></Row></Section>"#),
        },
        Case { what: "a letter made bold", master: letters(), way: Way::Edited("text.format", json!({"start": 1, "end": 2, "bold": true})) },
        Case {
            what: "a paragraph set right",
            master: paragraphs(),
            way: Way::Edited("text.format", json!({"start": 2, "end": 3, "align": "right"})),
        },
        Case {
            what: "a row put in the gap of a path",
            master: gap(),
            way: Way::Edited("sheet.add_row", json!({"section": "Geometry1", "type": "LineTo", "after": 1})),
        },
    ]
}

/// Puts a shape of `case` in the new drawing of `s`.
fn put_shape(s: &mut Session, dir: &Dir, case: &Case, stencil: &[u8], master: MasterSpec) {
    match &case.way {
        Way::Pasted(own) => {
            let own = shape_with(1, r#" Type="Shape" Master="1""#, &format!(r#"<Cell N="PinX" V="2"/><Cell N="PinY" V="2"/>{own}"#));
            let other = VsdxBuilder::new().master(master).page(PageSpec::new(1, "Page-1").shapes(&own)).build();
            let mut other = opened(&dir.write("other.vsdx", &other));
            run(&mut other, "edit.copy", json!({"ids": [1], "page": 1}));
            paste_from(s, &fragment_of(&other));
        }
        Way::Edited(command, params) => {
            let mut params = params.clone();
            let id = drop_odd(s, dir, stencil)["id"].clone();
            let (key, id) = if *command == "text.format" { ("ids", json!([id])) } else { ("id", id) };
            params[key] = id;
            run(s, command, params);
        }
    }
    assert_eq!(doc(s).masters.len(), 1, "{}", case.what);
}

/// The masters of a new drawing with a shape of `case` after the drawing is saved as `file` and the master is dropped again: in the session that saved, and in one that opens the file.
fn masters_after(case: &Case, file: &str) -> [usize; 2] {
    let dir = Dir::new();
    let master = || MasterSpec::new(1, "Odd").shapes(&shape(5, &case.master));
    let stencil = VsdxBuilder::new().document_type(CT_STENCIL).master(master()).build();
    let mut s = blank_session();
    put_shape(&mut s, &dir, case, &stencil, master());
    run(&mut s, "file.save_as", json!({"path": dir.path(file)}));
    let mut again = opened(&dir.path(file));
    [&mut s, &mut again].map(|s| {
        drop_odd(s, &dir, &stencil);
        assert_eq!(check_session(s), Ok(()), "{}, {file}", case.what);
        doc(s).masters.len()
    })
}

fn found_again_in(file: &str) {
    let mut wrong = Vec::new();
    for case in cases() {
        let masters = masters_after(&case, file);
        if masters != [1, 1] {
            wrong.push(format!("{}: {masters:?} masters in the session that saved and in one that opened the file", case.what));
        }
    }
    assert!(wrong.is_empty(), "{file}: {} are copied again:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_master_whose_shape_has_a_row_of_its_own_is_found_again_in_a_saved_vsdx() {
    found_again_in("out.vsdx");
}

#[test]
fn a_master_whose_shape_has_a_row_of_its_own_is_found_again_in_a_saved_vstx() {
    found_again_in("out.vstx");
}

#[test]
fn a_master_whose_shape_has_a_row_of_its_own_is_found_again_in_a_saved_native_file() {
    found_again_in("out.diacraft");
}
