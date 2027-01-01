//! A picture that comes from a master holds no picture data of its own: it shows the master's. Select by Type takes it as the picture it shows, and Convert to Group reads it, asking
//! for `break_master` as for any shape it would take from its master. Every file is built in code.

use diacraft_doc::{Shape, ShapeType, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::convert_group::breaks_a_master;
use diacraft_testkit::package::{DIR, MasterSpec, OD, PageSpec, Pkg, VsdxBuilder, shape_with};
use serde_json::{Value, json};

use crate::draw::group::metafile_convert::{convert, group_id, insert_at, refused, shape_of, v30_emf};
use crate::draw::pictures::pictures::real_png;
use crate::draw::shapeops::shapeops::ids;
use crate::draw::shapes::edit::doc;
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

/// The cells that say where a picture's image stands in its box.
const IMAGE: &str =
    r#"<Cell N="ImgOffsetX" V="0"/><Cell N="ImgOffsetY" V="0"/><Cell N="ImgWidth" V="2" F="Width*1"/><Cell N="ImgHeight" V="1" F="Height*1"/>"#;

/// How the words for a bitmap, which does not convert, end.
pub(crate) const PNG_WORDS: &str = " is a PNG: Convert to Group converts only SVG, EMF, WMF and StarView pictures";

/// The cells of a picture 2 inches wide and 1 tall with its pin at (`x`, 4).
fn placed(x: f64) -> String {
    format!(
        r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="4"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/>"#
    )
}

/// The element that makes a shape a picture of `kind`, read from the part `rel` names.
fn foreign(kind: &str, rel: &str) -> String {
    format!(r#"<ForeignData ForeignType="{kind}"><Rel r:id="{rel}"/></ForeignData>"#)
}

/// Page 1 holds a metafile (shape 1) and a bitmap (shape 2) with data of their own, and the same two from masters (shapes 3 and 4). The metafile's master has a text.
fn drawing() -> Vec<u8> {
    let page = r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#;
    let picture = r#" Type="Foreign""#;
    let metafile = shape_with(5, picture, &format!("{}{IMAGE}<Text>Caption</Text>{}", placed(1.0), foreign("EnhMetaFile", "rId1")));
    let bitmap = shape_with(5, picture, &format!("{}{IMAGE}{}", placed(1.0), foreign("Bitmap", "rId1")));
    let shapes = [
        shape_with(1, picture, &format!("{}{IMAGE}{}", placed(2.0), foreign("EnhMetaFile", "rId1"))),
        shape_with(2, picture, &format!("{}{IMAGE}{}", placed(4.5), foreign("Bitmap", "rId2"))),
        shape_with(3, r#" Type="Foreign" Master="1""#, &placed(7.0)),
        shape_with(4, r#" Type="Foreign" Master="2""#, &placed(9.5)),
    ]
    .concat();
    let image = format!("{OD}image");
    let media =
        Pkg::new().part(&format!("{DIR}/media/own.emf"), "image/x-emf", v30_emf()).part(&format!("{DIR}/media/own.png"), "image/png", real_png(4, 2));
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Metafile").shapes(&metafile).rel("rId1", &image, "../media/own.emf"))
        .master(MasterSpec::new(2, "Bitmap").shapes(&bitmap).rel("rId1", &image, "../media/own.png"))
        .page(PageSpec::new(1, "P").sheet(page).shapes(&shapes).rel("rId1", &image, "../media/own.emf").rel("rId2", &image, "../media/own.png"))
        .with(media)
        .build()
}

pub(crate) fn opened() -> (Session, Dir) {
    let dir = Dir::new();
    let path = dir.write("stencil-pictures.vsdx", &drawing());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    (s, dir)
}

fn of_type(s: &mut Session, word: &str) -> Vec<u32> {
    ids(&run(s, "select.by_type", json!({ "types": [word] })), "ids")
}

fn convert_and_break(s: &mut Session, ids: &[u32]) -> Value {
    run(s, "shape.convert_to_group", json!({ "ids": ids, "break_master": true }))
}

fn words_of(shape: &Shape) -> Option<String> {
    let text = shape.text.as_ref()?;
    Some(text.parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(&**c) } else { None }).collect())
}

#[test]
fn select_by_type_takes_a_picture_of_a_master_as_the_picture_it_shows() {
    let (mut s, _dir) = opened();
    assert_eq!(of_type(&mut s, "metafile"), [1, 3]);
    assert_eq!(of_type(&mut s, "bitmap"), [2, 4]);
    let choices = run(&mut s, "select.choices", json!({}));
    let counted: Vec<(&str, u64)> = choices["types"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| (t["word"].as_str().unwrap(), t["count"].as_u64().unwrap()))
        .filter(|(_, count)| *count > 0)
        .collect();
    assert_eq!(counted, [("metafile", 2), ("bitmap", 2)]);
}

#[test]
fn a_metafile_of_a_master_is_converted_with_break_master_as_one_with_its_own_data_is() {
    let (mut s, _dir) = opened();
    let words = refused(&mut s, &[3]);
    assert!(words.contains("made from a master") && words.contains("break_master true"), "{words}");
    let own = convert(&mut s, &[1]);
    let answer = convert_and_break(&mut s, &[3]);
    assert_eq!(answer["converted"][0]["shapes"], own["converted"][0]["shapes"], "{answer}");
    check_session(&s).unwrap();
    let group = shape_of(doc(&s), group_id(&answer, 0));
    assert_eq!(group.kind, ShapeType::Group);
    assert!(group.master.is_none() && group.master_shape.is_none(), "the link to the master is gone");
    assert_eq!(words_of(&group).as_deref(), Some("Caption"), "the text the master gave it stays");
}

#[test]
fn without_break_master_a_metafile_of_a_master_is_listed_while_the_others_are_converted() {
    let (mut s, _dir) = opened();
    let answer = convert(&mut s, &[1, 3]);
    assert_eq!(answer["converted"].as_array().unwrap().len(), 1, "{answer}");
    assert_eq!(answer["skipped"][0]["id"], 3, "{answer}");
    assert!(answer["skipped"][0]["says"].as_str().unwrap().contains("made from a master"), "{answer}");
}

#[test]
fn a_bitmap_of_a_master_is_refused_in_the_words_of_one_with_its_own_data() {
    let (mut s, _dir) = opened();
    for id in [2, 4] {
        let words = refused(&mut s, &[id]);
        assert!(words.ends_with(PNG_WORDS), "shape {id}: {words}");
        assert!(s.execute("shape.convert_to_group", &json!({ "ids": [id], "break_master": true })).is_err(), "shape {id}");
    }
}

#[test]
fn the_person_is_asked_before_a_metafile_of_a_master_is_converted() {
    let (s, _dir) = opened();
    for (named, asks) in [(&[1][..], false), (&[3], true), (&[1, 3], true), (&[4], false)] {
        assert_eq!(breaks_a_master(doc(&s), 1, named), asks, "{named:?}");
    }
}

/// The whole of it through the commands alone: a picture is inserted, put into a stencil and dropped from there.
#[test]
fn a_picture_dropped_from_a_stencil_is_found_by_its_type_and_converted() {
    let dir = Dir::new();
    let mut s = blank_session();
    let own = insert_at(&mut s, &dir, "own.emf", &v30_emf(), (3.0, 5.0));
    let stencil = run(&mut s, "stencil.new", json!({ "units": "us" }))["id"].clone();
    let name = run(&mut s, "master.from_shapes", json!({ "stencil": stencil, "page": 1, "shapes": [own] }))["name"].clone();
    let answer = run(&mut s, "shape.drop", json!({ "master": name, "stencil": stencil, "page": 1, "x": 3.0, "y": 2.0 }));
    let dropped = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    assert!(shape_of(doc(&s), dropped).foreign.is_none(), "the picture is the master's");
    assert_eq!(of_type(&mut s, "metafile"), [own, dropped]);
    let answer = convert_and_break(&mut s, &[dropped]);
    check_session(&s).unwrap();
    assert_eq!(answer["converted"][0]["shapes"], 2, "{answer}");
}
