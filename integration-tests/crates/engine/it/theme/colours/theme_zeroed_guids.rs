//! A drawing that another program saved: it writes zeros for every `schemeGUID` of the theme's part and keeps the numbers. The theme is DiaCraft's still, so words on a dark fill read
//! (`docs/commands/themes.md`).

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, SchemeId, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::formatting::{Rgb, look_of};
use diacraft_engine::theme::{SELECTORS, color_sets, offered_schemes};
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of};
use crate::run;
use crate::support::native_common::{Dir, opened};

const ZEROS: &str = "{00000000-0000-0000-0000-000000000000}";
const WHITE: Rgb = Rgb(255, 255, 255);

/// The dark colour of Tidepool, `dk1`.
const TIDEPOOL_DARK: Rgb = Rgb(0x14, 0x23, 0x2B);

/// `xml` with zeros in the place of the text of every `schemeGUID`.
fn with_zeros(xml: &str) -> String {
    let mut parts = xml.split("schemeGUID=\"");
    let mut out = parts.next().expect("the head").to_owned();
    for rest in parts {
        let (_, after) = rest.split_once('"').expect("the end of the attribute");
        out.push_str(&format!("schemeGUID=\"{ZEROS}\"{after}"));
    }
    out
}

/// A file with Tidepool on its page and a box in a dark Quick Style, as another program saves it, the theme numbered `number`.
fn saved_elsewhere(dir: &Dir, number: u32) -> (String, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let id = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0})));
    run(&mut s, "shape.set_text", json!({"id": id, "text": "Word"}));
    run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 5, "column": 1}));
    s.edit("another program", |d: &mut Document| {
        let theme = d.themes.get_mut(0).expect("the theme's part");
        let xml = std::str::from_utf8(&theme.bytes).expect("the part is XML");
        assert!(xml.contains("schemeEnum=\"1001\""), "the theme has its number: {xml}");
        let xml = with_zeros(xml).replace("schemeEnum=\"1001\"", &format!("schemeEnum=\"{number}\""));
        *theme = Arc::new(diacraft_vsdx::read_theme_part(&theme.part, xml.as_bytes()));
        for name in SELECTORS.iter().take(5) {
            let mut sheet = d.counted_mut(&SheetRef::Page(1)).expect("the page");
            let cell = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(&number.to_string()));
            sheet.set_cell(&CellAddr::direct(name), cell).expect("the cell");
        }
        Ok(())
    })
    .expect("the edit");
    let bytes = diacraft_vsdx::write(doc(&s), None).expect("the drawing is written");
    (dir.write("elsewhere.vsdx", &bytes), id)
}

/// The parts of the package `bytes` with their bytes, but for the properties, in which a save names DiaCraft.
fn parts(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let package = diacraft_opc::Package::read(bytes, &diacraft_opc::Limits::default()).expect("a package");
    let names = package.parts().filter(|name| !name.starts_with("/docProps/"));
    names.map(|name| (name.to_owned(), package.part(name).expect("the part").to_vec())).collect()
}

fn words(s: &Session, id: u32) -> Rgb {
    look_of(doc(s), 1, &[id]).expect("the look").remove(0).color
}

#[test]
fn a_theme_of_diacrafts_with_guids_of_zeros_keeps_its_words_readable() {
    let dir = Dir::new();
    let (path, id) = saved_elsewhere(&dir, 1001);
    let mut s = opened(&path);
    assert_eq!(doc(&s).themes.get(0).expect("the theme").effect_scheme_id.as_ref().and_then(|id| id.scheme_guid.as_deref()), Some(ZEROS));
    assert_eq!(words(&s, id), WHITE);
    let before = dir.read("elsewhere.vsdx");
    run(&mut s, "file.save", json!({}));
    let theme = doc(&s).themes.get(0).expect("the theme").bytes.clone();
    let read = |bytes: &[u8]| diacraft_vsdx::read(bytes, &diacraft_vsdx::Limits::default()).expect("the file reads").0;
    assert_eq!(parts(&dir.read("elsewhere.vsdx")), parts(&before), "a save with no edit");
    // An edit of the page says the colour to other programs, and leaves the theme's part as the other program wrote it.
    run(&mut s, "shape.move", json!({"ids": [id], "dx": 0.5, "dy": 0.0}));
    run(&mut s, "file.save", json!({}));
    let after = read(&dir.read("elsewhere.vsdx"));
    assert_eq!(after.themes.get(0).expect("the theme").bytes, theme);
    let at = after.find_shape(Owner::Page(1), id).expect("the shape");
    let number = after.shape(&at).and_then(|shape| shape.sheet.cell("QuickStyleFontMatrix")?.value.as_ref()?.number());
    assert_eq!(number, Some(4.0));
}

#[test]
fn a_theme_with_guids_of_zeros_and_a_number_that_is_not_diacrafts_answers_with_its_lists() {
    let dir = Dir::new();
    let (path, id) = saved_elsewhere(&dir, 1006);
    assert_eq!(words(&opened(&path), id), TIDEPOOL_DARK);
}

/// Every number that DiaCraft gives is in the list by which a scheme with zeros is known.
#[test]
fn every_scheme_that_diacraft_offers_is_known_by_its_number() {
    let sets = color_sets().iter().map(|set| set.scheme());
    let numbers: Vec<u32> = offered_schemes().iter().map(|scheme| scheme.number).chain(sets).collect();
    assert_eq!(numbers.len(), 5 + 12 + 24);
    for number in numbers {
        let zeroed = SchemeId { scheme_guid: Some(Arc::from(ZEROS)), ..SchemeId::ours(number) };
        assert!(zeroed.is_ours(), "{number}");
    }
}
