//! **A master from a stencil brings the masters its formulas name by `USE()`**: a line pattern, a fill pattern, a line end and a pattern that a pattern
//! names, by every command that brings a master.
//!
//! Every stencil is built in code.

use std::sync::Arc;

use diacraft_doc::FormulaSlot;
use diacraft_engine::Session;
use diacraft_engine::prefs::{MemoryStore, MyShapesName, MyShapesStore};
use diacraft_testkit::package::{DIR, MasterSpec, OD, Pkg, VsdxBuilder, shape, shape_with};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::io::disk::vsdx_master_pictures::{drawn, shows};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

use super::stencil_open::{CT_STENCIL, box_cells, guid, ids, open, refusal};

/// The colour the fill pattern paints: nothing else of a page is this colour.
const MAGENTA: [u8; 3] = [255, 0, 255];

/// The cells of a tile that paints magenta, and of one that is a line.
const SOLID: &str = r##"<Cell N="LinePattern" V="0"/><Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="#FF00FF"/>"##;
const LINE: &str = r##"<Cell N="LinePattern" V="1"/><Cell N="LineColor" V="#000000"/><Cell N="LineWeight" V="0.01"/>"##;

/// The patterns of `framed_stencil` and the shape, in the order a drop brings them.
const BROUGHT: [&str; 4] = ["Waves", "Bricks", "Head", "Inner"];
const MASTERS: [&str; 5] = ["Waves", "Bricks", "Head", "Inner", "Framed"];

/// A style sheet whose fill pattern is a name, and one above it that takes its fill style.
const STYLED_STYLES: &str = r##"<StyleSheet ID="2" NameU="Pattern Fill" Name="Pattern Fill" LineStyle="0" FillStyle="0" TextStyle="0"><Cell N="FillPattern" V="254" F="USE(&quot;Bricks&quot;)"/></StyleSheet><StyleSheet ID="3" NameU="Pattern Above" Name="Pattern Above" LineStyle="2" FillStyle="2" TextStyle="2"/>"##;

/// A cell whose formula names the master `name`.
fn used(cell: &str, name: &str) -> String {
    format!(r#"<Cell N="{cell}" V="254" F="USE(&quot;{name}&quot;)"/>"#)
}

/// The attributes of the row of a master that no other is taken for: the first three groups of a `UniqueID` say which master it is, and `unique` is in the first.
pub(super) fn own_ids(unique: u32, base: u32) -> String {
    format!(r#" UniqueID="{{{unique:08}-0000-4000-8000-000000000000}}" BaseID="{}""#, guid(base))
}

/// A row of a shape whose formula names the master `name` and which paints nothing.
fn named(name: &str) -> String {
    format!(r#"<Row N="Names"><Cell N="Value" V="0" F="USE(&quot;{name}&quot;)"/></Row>"#)
}

/// A pattern master `name` with `PatternFlags` `flags` and `ID` `id`, on a tile a quarter inch square, holding the cells `inner`.
fn pattern(id: u32, name: &str, flags: u32, inner: &str) -> MasterSpec {
    let mut master = MasterSpec::new(id, name)
        .attrs(&format!(r#"{} PatternFlags="{flags}""#, own_ids(2_000 + id, 4_000 + id)))
        .shapes(&shape(5, &format!("{}{inner}", box_cells(0.15, 0.15))));
    master.sheet = Some(r#"<Cell N="PageWidth" V="0.25"/><Cell N="PageHeight" V="0.25"/>"#.to_owned());
    master
}

/// A box 2 by 1 inches called `name`, with `ID` `id`, that holds `cells` beside its geometry.
fn boxed(id: u32, name: &str, cells: &str) -> MasterSpec {
    MasterSpec::new(id, name).attrs(&own_ids(600 + id, 650 + id)).shapes(&shape(5, &format!("{}{cells}", box_cells(2.0, 1.0))))
}

/// `Framed`: a box whose line pattern, fill pattern and line ends are masters of the stencil.
fn framed() -> MasterSpec {
    let cells = format!(
        r##"<Cell N="LineColor" V="#00B400"/><Cell N="LineWeight" V="0.02"/>{}{}{}{}"##,
        used("LinePattern", "Waves"),
        used("FillPattern", "Bricks"),
        used("BeginArrow", "Head"),
        used("EndArrow", "Head"),
    );
    boxed(1, "Framed", &cells)
}

/// The builder of a stencil of `Framed` and its patterns: `Waves` names a third, `Inner`, in a row that paints nothing, since a pattern in a pattern is not drawn. `bricks` is the fill pattern.
fn framed_builder(bricks: MasterSpec) -> VsdxBuilder {
    VsdxBuilder::new()
        .document_type(CT_STENCIL)
        .master(framed())
        .master(pattern(2, "Waves", 1, &format!(r#"{LINE}<Section N="User">{}</Section>"#, named("Inner"))))
        .master(bricks)
        .master(pattern(4, "Head", 2, LINE))
        .master(pattern(5, "Inner", 4, SOLID))
}

pub(super) fn framed_stencil() -> Vec<u8> {
    framed_builder(pattern(3, "Bricks", 4, SOLID)).build()
}

/// `Styled`: a box whose fill style is a style above the one that names the pattern `Bricks`.
pub(super) fn styled_stencil() -> Vec<u8> {
    let shape = shape_with(5, r#" FillStyle="3" LineStyle="0" TextStyle="0""#, &box_cells(2.0, 1.0));
    let master = MasterSpec::new(1, "Styled").attrs(&ids(601, 651)).shapes(&shape);
    VsdxBuilder::new().document_type(CT_STENCIL).master(master).master(pattern(2, "Bricks", 4, SOLID)).more_styles(STYLED_STYLES).build()
}

/// A session with a blank drawing and `bytes` open as the stencil `file-1`.
fn with(dir: &Dir, bytes: &[u8]) -> Session {
    let mut s = blank_session();
    assert_eq!(open(&mut s, &dir.write("patterns.vssx", bytes))["id"], "file-1");
    s
}

fn drop_from(s: &mut Session, stencil: &str, master: &str, x: f64) -> Value {
    let page = doc(s).pages.iter().next().unwrap().id;
    run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": page, "x": x, "y": 4.0}))
}

/// The names of the drawing's masters.
fn masters(s: &Session) -> Vec<String> {
    doc(s).masters.iter().map(|m| m.name_u.as_deref().or(m.name.as_deref()).unwrap_or_default().to_owned()).collect()
}

fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names
}

/// The names of the answer's `brought_with`.
fn brought(answer: &Value) -> Vec<String> {
    answer["brought_with"].as_array().map_or_else(Vec::new, |all| all.iter().map(|one| one["name"].as_str().unwrap().to_owned()).collect())
}

// ------------------------------------------------------------------------------------------------------------------- the drop

#[test]
fn a_shape_brings_the_patterns_it_names_and_those_they_name_and_is_drawn_with_them() {
    let dir = Dir::new();
    let mut s = with(&dir, &framed_stencil());
    assert!(!shows(&drawn(&mut s, &dir, "empty.png"), MAGENTA), "nothing of the page shows it before");
    let answer = drop_from(&mut s, "file-1", "Framed", 4.0);
    assert_eq!(brought(&answer), BROUGHT, "{answer}");
    assert_eq!(answer["notes"], json!([]), "{answer}");
    assert_eq!(masters(&s), MASTERS);
    assert!(shows(&drawn(&mut s, &dir, "drawn.png"), MAGENTA), "the fill pattern is painted");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_copy_with_a_renewed_unique_id_names_the_new_one() {
    let dir = Dir::new();
    let cells = format!(r##"<Cell N="FillPattern" V="254" F="USE({})"/>"##, guid(2_002));
    // Bricks and Clash share the first three groups of their UniqueIDs, which say which master one is.
    let bricks = pattern(2, "Bricks", 4, SOLID).attrs(&format!(r#"{} PatternFlags="4""#, ids(2_002, 4_002)));
    let bytes = VsdxBuilder::new().document_type(CT_STENCIL).master(boxed(1, "Using", &cells)).master(bricks).build();
    let mut s = with(&dir, &bytes);
    let clash = boxed(9, "Clash", "").attrs(&ids(609, 659));
    let other = VsdxBuilder::new().document_type(CT_STENCIL).master(clash).build();
    assert_eq!(open(&mut s, &dir.write("other.vssx", &other))["id"], "file-2");
    drop_from(&mut s, "file-2", "Clash", 2.0);
    let answer = drop_from(&mut s, "file-1", "Using", 5.0);
    assert_eq!(brought(&answer), ["Bricks"], "{answer}");
    let bricks = doc(&s).masters.iter().find(|m| m.name.as_deref() == Some("Bricks") || m.name_u.as_deref() == Some("Bricks")).expect("Bricks came");
    let new_id = bricks.unique_id.as_deref().expect("Bricks has a UniqueID");
    let old_id = guid(2_002);
    assert_ne!(new_id, old_id.as_str(), "the drawing's master of the same first three groups makes the copy new");
    let using = doc(&s).masters.iter().find(|m| m.name_u.as_deref() == Some("Using")).expect("Using came");
    let shape = using.shapes.get(0).expect("Using has a shape");
    let cell = shape.sheet.cells.get("FillPattern").expect("Using has FillPattern");
    let FormulaSlot::Local(formula) = &cell.formula else { panic!("FillPattern is a formula") };
    assert!(formula.source.contains(new_id), "the formula names the new UniqueID: {}", formula.source);
    assert!(!formula.source.contains(old_id.as_str()), "the formula names no old UniqueID: {}", formula.source);
    assert!(shows(&drawn(&mut s, &dir, "renewed.png"), MAGENTA), "the fill pattern is painted");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_drop_and_a_paste_follow_the_use_of_a_style_sheet() {
    let dir = Dir::new();
    let bytes = styled_stencil();
    let mut s = with(&dir, &bytes);
    let answer = drop_from(&mut s, "file-1", "Styled", 4.0);
    assert_eq!(brought(&answer), ["Bricks"], "{answer}");
    assert_eq!(masters(&s), ["Bricks", "Styled"]);
    assert!(shows(&drawn(&mut s, &dir, "styled.png"), MAGENTA), "the fill pattern of the style is painted");
    assert_eq!(check_session(&s), Ok(()));

    let mut s = with(&dir, &bytes);
    let page = doc(&s).pages.iter().next().unwrap().id;
    run(&mut s, "stencil.copy", json!({"masters": [{"master": "Styled", "stencil": "file-1"}], "page": page}));
    run(&mut s, "edit.paste", json!({"page": page}));
    assert_eq!(sorted(masters(&s)), ["Bricks", "Styled"]);
    assert!(shows(&drawn(&mut s, &dir, "pasted.png"), MAGENTA), "the fill pattern of the style is pasted");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_pattern_master_with_a_name_alone_is_drawn() {
    let dir = Dir::new();
    let bytes = framed_builder(pattern(3, "Bricks", 4, SOLID))
        .pkg()
        .map_parts(|part, bytes| {
            if part == "/visio/masters/masters.xml" {
                let mut xml = String::from_utf8(bytes.clone()).unwrap();
                xml = xml.replace(r#" Name="Bricks" NameU="Bricks""#, r#" Name="Bricks""#);
                *bytes = xml.into_bytes();
            }
        })
        .build();
    let mut s = with(&dir, &bytes);
    let answer = drop_from(&mut s, "file-1", "Framed", 4.0);
    assert_eq!(brought(&answer), BROUGHT, "{answer}");
    assert_eq!(masters(&s), MASTERS);
    assert!(shows(&drawn(&mut s, &dir, "named.png"), MAGENTA), "the fill pattern is painted");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_second_drop_adds_no_master_and_says_nothing() {
    let dir = Dir::new();
    let mut s = with(&dir, &framed_stencil());
    drop_from(&mut s, "file-1", "Framed", 3.0);
    let answer = drop_from(&mut s, "file-1", "Framed", 6.0);
    assert_eq!(answer.get("brought_with"), None, "{answer}");
    assert_eq!((answer["notes"].clone(), answer["master_added"].clone()), (json!([]), json!(false)), "{answer}");
    assert_eq!(masters(&s), MASTERS);
}

#[test]
fn undo_takes_the_patterns_away_with_the_shape() {
    let dir = Dir::new();
    let mut s = with(&dir, &framed_stencil());
    drop_from(&mut s, "file-1", "Framed", 3.0);
    run(&mut s, "edit.undo", json!({}));
    assert!(masters(&s).is_empty() && doc(&s).pages.iter().all(|page| page.shapes.is_empty()));
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(masters(&s), MASTERS);
}

#[test]
fn each_format_keeps_the_patterns_and_the_shape_is_drawn_with_them() {
    for file in ["out.vsdx", "out.odg", "out.diacraft"] {
        let dir = Dir::new();
        let mut s = with(&dir, &framed_stencil());
        drop_from(&mut s, "file-1", "Framed", 4.0);
        run(&mut s, "file.save_as", json!({"path": dir.path(file)}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": dir.path(file)}));
        assert_eq!(sorted(masters(&back)), sorted(MASTERS.map(str::to_owned).to_vec()), "{file}");
        assert!(shows(&drawn(&mut back, &dir, "back.png"), MAGENTA), "{file}: the fill pattern is painted");
        assert_eq!(check_session(&back), Ok(()), "{file}");
        // The masters of the file that was read are the stencil's: a drop adds nothing, and nothing differs.
        run(&mut back, "stencil.open", json!({"path": dir.path("patterns.vssx")}));
        let answer = drop_from(&mut back, "file-1", "Framed", 7.0);
        assert_eq!((masters(&back).len(), answer["notes"].clone()), (MASTERS.len(), json!([])), "{file}: {answer}");
    }
}

// ----------------------------------------------------------------------------------------------------- a name the drawing has

#[test]
fn a_pattern_the_drawing_holds_is_not_brought_again_and_says_nothing() {
    let dir = Dir::new();
    let mut s = with(&dir, &framed_stencil());
    let copied = run(&mut s, "master.copy_to", json!({"from": "file-1", "masters": ["Waves"], "stencil": "document"}));
    assert_eq!(brought(&copied), ["Inner"], "{copied}");
    let answer = drop_from(&mut s, "file-1", "Framed", 4.0);
    assert_eq!(brought(&answer), ["Bricks", "Head"], "{answer}");
    assert_eq!(answer["notes"], json!([]), "{answer}");
    assert_eq!(masters(&s).len(), MASTERS.len());
}

#[test]
fn the_drawings_own_pattern_of_a_name_is_used_and_told_when_it_differs() {
    let dir = Dir::new();
    let mut s = with(&dir, &framed_stencil());
    let thick = LINE.replace("0.01", "0.04");
    let other = VsdxBuilder::new()
        .document_type(CT_STENCIL)
        .master(boxed(21, "Other", &used("LinePattern", "Waves")))
        .master(pattern(22, "Waves", 1, &thick))
        .build();
    assert_eq!(open(&mut s, &dir.write("other.vssx", &other))["id"], "file-2");
    drop_from(&mut s, "file-2", "Other", 3.0);
    let answer = drop_from(&mut s, "file-1", "Framed", 6.0);
    let told = json!(["this shape uses the drawing's own pattern Waves, which differs from the stencil's"]);
    assert_eq!(answer["notes"], told, "{answer}");
    assert_eq!(brought(&answer), ["Bricks", "Head"], "{answer}");
    assert_eq!(masters(&s).iter().filter(|name| *name == "Waves").count(), 1, "the drawing's own is used");
}

/// A save numbers the shapes of a pattern anew that are numbered from 1. The pattern is still the stencil's: a drop into the drawing opened again says nothing of it.
#[test]
fn a_pattern_whose_shapes_a_save_numbered_anew_does_not_differ_from_the_stencils() {
    let dir = Dir::new();
    let mut waves = pattern(2, "Waves", 1, LINE);
    waves.shapes = shape(1, &format!("{}{LINE}", box_cells(0.15, 0.15)));
    let stencil = VsdxBuilder::new().document_type(CT_STENCIL).master(boxed(1, "Framed", &used("LinePattern", "Waves"))).master(waves).build();
    let mut s = with(&dir, &stencil);
    drop_from(&mut s, "file-1", "Framed", 3.0);
    run(&mut s, "file.save_as", json!({"path": dir.path("out.vsdx")}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": dir.path("out.vsdx")}));
    run(&mut back, "stencil.open", json!({"path": dir.path("patterns.vssx")}));
    let answer = drop_from(&mut back, "file-1", "Framed", 6.0);
    assert_eq!((masters(&back).len(), answer["notes"].clone()), (2, json!([])), "{answer}");
}

/// A save writes all seven cells of the text block of a pattern's shape that states one of them. The pattern is still the stencil's: a drop into the drawing opened
/// again says nothing of it.
#[test]
fn a_pattern_that_states_a_part_of_its_text_block_does_not_differ_from_the_stencils_after_a_save() {
    let dir = Dir::new();
    let mut waves = pattern(2, "Waves", 1, LINE);
    waves.shapes = shape(5, &format!(r#"<Cell N="TxtWidth" V="0.1"/>{}{LINE}"#, box_cells(0.15, 0.15)));
    let stencil = VsdxBuilder::new().document_type(CT_STENCIL).master(boxed(1, "Framed", &used("LinePattern", "Waves"))).master(waves).build();
    let mut s = with(&dir, &stencil);
    drop_from(&mut s, "file-1", "Framed", 3.0);
    run(&mut s, "file.save_as", json!({"path": dir.path("out.vsdx")}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": dir.path("out.vsdx")}));
    run(&mut back, "stencil.open", json!({"path": dir.path("patterns.vssx")}));
    let answer = drop_from(&mut back, "file-1", "Framed", 6.0);
    assert_eq!((masters(&back).len(), answer["notes"].clone()), (2, json!([])), "{answer}");
}

/// A save as a stencil names the default face in formatted words that name none, a face that the table of a new drawing lacks. The pattern of the drawing is still that stencil's: a drop from it says
/// nothing of it.
#[test]
fn a_pattern_with_formatted_words_does_not_differ_from_the_one_of_a_saved_stencil() {
    let dir = Dir::new();
    let looks = r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.2"/></Row><Row IX="1"><Cell N="Style" V="1"/></Row></Section>"#;
    let mut waves = pattern(2, "Waves", 1, LINE);
    waves.shapes = shape(5, &format!(r#"{LINE}{}{looks}<Text><cp IX="0"/>plain <cp IX="1"/>bold</Text>"#, box_cells(0.15, 0.15)));
    let stencil = VsdxBuilder::new().document_type(CT_STENCIL).master(boxed(1, "Framed", &used("LinePattern", "Waves"))).master(waves).build();
    let mut writer = with(&dir, &stencil);
    drop_from(&mut writer, "file-1", "Framed", 3.0);
    run(&mut writer, "file.save_as", json!({"path": dir.path("saved.vssx")}));
    let mut s = with(&dir, &stencil);
    run(&mut s, "stencil.open", json!({"path": dir.path("saved.vssx")}));
    drop_from(&mut s, "file-1", "Framed", 3.0);
    let answer = drop_from(&mut s, "file-2", "Framed", 6.0);
    assert_eq!((masters(&s).len(), answer["notes"].clone()), (2, json!([])), "{answer}");
}

// ------------------------------------------------------------------------------------------------------- what cannot come

#[test]
fn a_pattern_that_holds_an_object_is_left_out_and_named() {
    let object = format!(r#"{}<ForeignData ForeignType="Object" ObjectType="33280"><Rel r:id="rId2"/></ForeignData>"#, box_cells(0.15, 0.15));
    let mut bricks = MasterSpec::new(3, "Bricks")
        .attrs(&format!(r#"{} PatternFlags="4""#, own_ids(2_003, 4_003)))
        .shapes(&shape_with(6, r#" Type="Foreign""#, &object))
        .rel("rId2", &format!("{OD}oleObject"), "../embeddings/object1.bin");
    bricks.sheet = Some(String::new());
    let part = Pkg::new().part(&format!("{DIR}/embeddings/object1.bin"), "application/vnd.openxmlformats-officedocument.oleObject", b"an object");
    let dir = Dir::new();
    let mut s = with(&dir, &framed_builder(bricks).with(part).build());
    let answer = drop_from(&mut s, "file-1", "Framed", 4.0);
    assert_eq!(brought(&answer), ["Waves", "Head", "Inner"], "{answer}");
    let notes: Vec<&str> = answer["notes"].as_array().unwrap().iter().map(|n| n.as_str().unwrap()).collect();
    assert_eq!(notes.len(), 1, "{answer}");
    assert!(notes[0].contains("the pattern Bricks") && notes[0].contains("an object of another program"), "{answer}");
    assert_eq!(masters(&s), ["Waves", "Head", "Inner", "Framed"]);
    assert_eq!(check_session(&s), Ok(()));
}

// ------------------------------------------------------------------------------------------------------------ rings and caps

#[test]
fn patterns_that_name_each_other_come_once_each() {
    let dir = Dir::new();
    let bytes = VsdxBuilder::new()
        .document_type(CT_STENCIL)
        .master(boxed(1, "Ringed", &used("FillPattern", "A")))
        .master(pattern(2, "A", 4, &format!("{SOLID}{}", used("LineGradientEnabled", "B"))))
        .master(pattern(3, "B", 4, &format!("{SOLID}{}", used("LineGradientEnabled", "A"))))
        .build();
    let mut s = with(&dir, &bytes);
    let answer = drop_from(&mut s, "file-1", "Ringed", 4.0);
    assert_eq!(brought(&answer), ["A", "B"], "{answer}");
    let again = drop_from(&mut s, "file-1", "Ringed", 7.0);
    assert_eq!((again.get("brought_with"), again["notes"].clone()), (None, json!([])), "{again}");
    assert_eq!(masters(&s), ["A", "B", "Ringed"]);
}

/// A stencil of `Many`, a box whose `User` cells name `count` masters, and those masters.
fn many(count: u32) -> Vec<u8> {
    let rows: String = (0..count).map(|k| format!(r#"<Row N="R{k}"><Cell N="Value" V="0" F="USE(&quot;P{k}&quot;)"/></Row>"#)).collect();
    let mut builder = VsdxBuilder::new().document_type(CT_STENCIL).master(boxed(1, "Many", &format!(r#"<Section N="User">{rows}</Section>"#)));
    for k in 0..count {
        builder = builder.master(pattern(10 + k, &format!("P{k}"), 4, SOLID));
    }
    builder.build()
}

#[test]
fn as_many_patterns_as_a_copy_follows_all_come() {
    let dir = Dir::new();
    let mut s = with(&dir, &many(1_024));
    let answer = drop_from(&mut s, "file-1", "Many", 4.0);
    assert_eq!(brought(&answer).len(), 1_024);
    assert_eq!(masters(&s).len(), 1_025);
}

#[test]
fn more_patterns_than_a_copy_follows_refuse_the_shape_and_change_nothing() {
    let dir = Dir::new();
    let mut s = with(&dir, &many(1_025));
    let page = doc(&s).pages.iter().next().unwrap().id;
    let message = refusal(&mut s, "shape.drop", json!({"master": "Many", "stencil": "file-1", "page": page, "x": 4.0, "y": 4.0}));
    assert!(message.contains("Many") && message.contains("more than 1024"), "{message}");
}

// ---------------------------------------------------------------------------------------------- what else brings a master

#[test]
fn autoconnect_and_change_shape_bring_the_patterns() {
    let dir = Dir::new();
    let mut s = with(&dir, &framed_stencil());
    let from = drop_shape(&mut s, "rectangle", 2.0, 4.0);
    let joined = run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "right", "master": "Framed", "stencil": "file-1"}));
    assert_eq!(brought(&joined), BROUGHT, "{joined}");
    assert!(MASTERS.iter().all(|name| masters(&s).contains(&(*name).to_owned())), "{:?}", masters(&s));
    let mut s = with(&dir, &framed_stencil());
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let changed = run(&mut s, "shape.change", json!({"ids": [id], "master": "Framed", "stencil": "file-1"}));
    assert_eq!(brought(&changed), BROUGHT, "{changed}");
    assert!(shows(&drawn(&mut s, &dir, "changed.png"), MAGENTA), "Change Shape");
}

#[test]
fn a_paste_of_a_copied_master_brings_the_patterns() {
    let dir = Dir::new();
    let mut s = with(&dir, &framed_stencil());
    let page = doc(&s).pages.iter().next().unwrap().id;
    run(&mut s, "stencil.copy", json!({"masters": [{"master": "Framed", "stencil": "file-1"}], "page": page}));
    run(&mut s, "edit.paste", json!({"page": page}));
    assert_eq!(sorted(masters(&s)), sorted(MASTERS.map(str::to_owned).to_vec()));
}

#[test]
fn my_shapes_takes_a_master_with_its_patterns() {
    let dir = Dir::new();
    let mut s = with(&dir, &framed_stencil());
    let store = Arc::new(MemoryStore::new());
    s.set_my_shapes_store(store.clone());
    let added = run(&mut s, "master.add_to_my_shapes", json!({"stencil": "file-1", "masters": ["Framed"], "to": {"new": "Mine.vssx"}}));
    assert_eq!(brought(&added), BROUGHT, "{added}");
    let bytes = store.read(&MyShapesName::parse("Mine.vssx").unwrap(), u64::MAX).unwrap().unwrap();
    let other = Dir::new();
    let mut back = with(&other, &bytes);
    let answer = drop_from(&mut back, "file-1", "Framed", 4.0);
    assert_eq!(brought(&answer), BROUGHT, "{answer}");
}

#[test]
fn a_copy_of_the_stencil_holds_each_pattern_once_and_its_drop_brings_them() {
    let dir = Dir::new();
    let mut s = with(&dir, &framed_stencil());
    let path = dir.path("copy.diacraft-stencil");
    let saved = run(&mut s, "stencil.save_as", json!({"stencil": "file-1", "path": path}));
    assert_eq!(saved["masters"], 5, "{saved}");
    // A .diacraft-stencil keeps its bytes and reads a master when it is asked for: the patterns are read with it.
    let mut back = blank_session();
    assert_eq!(open(&mut back, &path)["id"], "file-1");
    let answer = drop_from(&mut back, "file-1", "Framed", 4.0);
    assert_eq!(brought(&answer), BROUGHT, "{answer}");
    assert_eq!(answer["notes"], json!([]), "{answer}");
    assert!(shows(&drawn(&mut back, &dir, "lazy.png"), MAGENTA), "the fill pattern is painted");
}
