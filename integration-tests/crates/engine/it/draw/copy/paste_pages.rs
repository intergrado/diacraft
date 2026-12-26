//! **A paste on another page of the drawing** keeps pictures and layers: a picture gets a relationship of its own on that page, and each shape is put on the layer of that page that
//! stands for its own, made where the page has none. The same rule holds for a paste from another drawing and for a move or copy to a page's tab.

use diacraft_doc::{Document, Owner, RowKey, Shape};
use diacraft_engine::{ClipboardOffer, Session};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::package::{DIR, OD, PageSpec, Pkg, VsdxBuilder, shape};
use serde_json::{Value as Json, json};

use crate::draw::copy::clip_shapes::fragment_of;
use crate::draw::shapes::edit::{doc, id_of};
use crate::draw::shapes::edit_foreign::Dir;
use crate::support::odg_build::{self, Drawing, part_names};
use crate::support::sheet_files_world;
use crate::{blank_session, check_session, run, snapshot};

const RED: &[(&str, &str)] =
    &[("Color", "#ff0000"), ("Visible", "0"), ("Print", "0"), ("Active", "1"), ("Snap", "0"), ("Glue", "0"), ("ColorTrans", "0.5")];

const WAYS: [Way; 3] = [Way::Paste, Way::Drawing, Way::Tab];

/// The ways a shape goes to another page.
#[derive(Clone, Copy, Debug)]
enum Way {
    /// Copy on page 1, paste on page 2 of the same drawing.
    Paste,
    /// Copy on page 1, paste on page 2 of another drawing with the layers of this one's page 2.
    Drawing,
    /// `shape.transfer_page`, a copy to the tab of page 2.
    Tab,
}

/// A layer of a page as the test makes it: the shown name, the universal name and the cells that differ from a new layer's.
type Row<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)]);

fn with_layers(mut page: PageBuilder, rows: &[Row<'_>]) -> PageBuilder {
    for (ix, (name, universal, cells)) in rows.iter().enumerate() {
        let key = RowKey::Ix(u32::try_from(ix).unwrap());
        let plain = [("Name", *name), ("NameUniv", *universal), ("Status", "0"), ("Visible", "1"), ("Print", "1"), ("Snap", "1"), ("Glue", "1")];
        for (cell, value) in plain.iter().chain(cells.iter()) {
            page = page.row_cell("Layer", None, key.clone(), cell, value);
        }
    }
    page
}

/// A box of one inch at (`x`, 4) on the layers `lists` of its page.
fn boxed(id: u32, x: f64, lists: &str) -> ShapeBuilder {
    let at = x.to_string();
    let cells = [("PinX", at.as_str()), ("PinY", "4"), ("Width", "1"), ("Height", "1"), ("LocPinX", "0.5"), ("LocPinY", "0.5")];
    let shape = cells.iter().fold(ShapeBuilder::new(id), |shape, (name, value)| shape.cell(name, value));
    if lists.is_empty() { shape } else { shape.cell("LayerMember", lists) }
}

/// A drawing of two pages: page 1 holds the layers `source` and one box for each of `shapes` (its list), page 2 holds the layers `there` and nothing.
fn two_pages(source: &[Row<'_>], there: &[Row<'_>], shapes: &[&str]) -> Session {
    let size = |page: PageBuilder| page.cell("PageWidth", "11").cell("PageHeight", "8.5");
    let mut first = with_layers(size(PageBuilder::new()), source);
    for (place, lists) in shapes.iter().enumerate() {
        first = first.shape(boxed(u32::try_from(place + 1).unwrap(), 2.0 + place as f64 * 2.0, lists));
    }
    session_of(first, with_layers(size(PageBuilder::new()), there))
}

/// A drawing of the two pages.
fn session_of(first: PageBuilder, second: PageBuilder) -> Session {
    let built: Document = DocBuilder::new().page(1, first).page(2, second).build();
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = built;
        Ok(())
    })
    .unwrap();
    s
}

fn ids_of(result: &Json) -> Vec<u32> {
    result["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

fn layers_of(s: &mut Session, page: u32) -> Vec<Json> {
    run(s, "layer.list", json!({"page": page}))["layers"].as_array().unwrap().clone()
}

fn named<'a>(layers: &'a [Json], name: &str) -> &'a Json {
    layers.iter().find(|l| l["name"] == name).unwrap_or_else(|| panic!("no layer {name} in {layers:?}"))
}

fn list_of(s: &mut Session, page: u32, id: u32) -> String {
    run(s, "sheet.cell", json!({"page": page, "id": id, "cell": "LayerMember"}))["shown"].as_str().unwrap_or_default().to_owned()
}

/// The names of the layers the shape `id` of page `page` is on, in the order of its list.
fn on(s: &mut Session, page: u32, id: u32) -> Vec<String> {
    let numbers: Vec<u64> = list_of(s, page, id).split(';').filter_map(|n| n.parse().ok()).collect();
    let layers = layers_of(s, page);
    numbers.iter().map(|ix| layers.iter().find(|l| l["id"] == *ix).unwrap()["name"].as_str().unwrap().to_owned()).collect()
}

/// The shapes `ids` of page 1 of `source` to page 2 by `way`: the session they arrived in, their ids there, and the answer.
fn arrive(way: Way, source: &[Row<'_>], there: &[Row<'_>], shapes: &[&str]) -> (Session, Vec<u32>, Json) {
    let ids: Vec<u32> = (1..=u32::try_from(shapes.len()).unwrap()).collect();
    go(two_pages(source, there, shapes), &ids, way, there)
}

/// The shapes `ids` of page 1 of `s` to page 2 by `way`, as [`arrive`]. `there` is what page 2 of another drawing holds.
fn go(mut s: Session, ids: &[u32], way: Way, there: &[Row<'_>]) -> (Session, Vec<u32>, Json) {
    let answer = match way {
        Way::Paste => {
            run(&mut s, "edit.copy", json!({"ids": ids, "page": 1}));
            run(&mut s, "edit.paste", json!({"page": 2}))
        }
        Way::Tab => run(&mut s, "shape.transfer_page", json!({"page": 1, "to": 2, "ids": ids, "copy": true})),
        Way::Drawing => {
            run(&mut s, "edit.copy", json!({"ids": ids, "page": 1}));
            let bytes = fragment_of(&s);
            s = two_pages(&[], there, &[]);
            s.receive_clipboard(ClipboardOffer::Shapes(&bytes)).unwrap();
            run(&mut s, "edit.paste", json!({"page": 2}))
        }
    };
    check_session(&s).unwrap();
    let made = ids_of(&answer);
    (s, made, answer)
}

#[test]
fn a_layer_the_page_lacks_is_made_with_every_setting_of_the_one_the_shape_was_on() {
    for way in WAYS {
        let source: &[Row<'_>] = &[("Notes", "Notizen", RED), ("Extra", "Extra", &[]), ("Unused", "Unused", &[])];
        let (mut s, made, answer) = arrive(way, source, &[], &["0", "1", "0;1"]);
        assert!(answer["notes"].to_string().contains("\\\"Notes\\\" of the page is hidden"), "{way:?}: {answer}");
        let layers = layers_of(&mut s, 2);
        assert_eq!(layers.len(), 2, "{way:?}: only those needed, {layers:?}");
        let notes = named(&layers, "Notes");
        assert_eq!(notes["name_univ"], "Notizen", "{way:?}: {notes}");
        let flags = ["visible", "print", "active", "snap", "glue", "lock"].map(|k| notes[k].as_bool().unwrap());
        assert_eq!(flags, [false, false, true, false, false, false], "{way:?}: {notes}");
        assert_eq!((notes["color"].as_str(), notes["transparency"].as_f64()), (Some("#ff0000"), Some(0.5)), "{way:?}: {notes}");
        assert_eq!(on(&mut s, 2, made[0]), ["Notes"], "{way:?}");
        assert_eq!(on(&mut s, 2, made[1]), ["Extra"], "{way:?}");
        assert_eq!(on(&mut s, 2, made[2]), ["Notes", "Extra"], "{way:?}: a shape on several layers is put on each");
    }
}

#[test]
fn equal_universal_names_are_one_layer_whatever_the_shown_names() {
    for way in WAYS {
        let there: &[Row<'_>] = &[("Walls", "Walls", &[]), ("Pipes", "Pipes", &[])];
        let (mut s, made, _) = arrive(way, &[("Rohre", "Pipes", &[])], there, &["0"]);
        assert_eq!(layers_of(&mut s, 2).len(), 2, "{way:?}");
        assert_eq!(on(&mut s, 2, made[0]), ["Pipes"], "{way:?}");
    }
}

#[test]
fn a_universal_name_the_page_holds_twice_leaves_the_names_to_decide() {
    for way in WAYS {
        let there: &[Row<'_>] = &[("A", "Pipes", &[]), ("B", "Pipes", &[])];
        let (mut s, made, _) = arrive(way, &[("b", "Pipes", &[])], there, &["0"]);
        assert_eq!(layers_of(&mut s, 2).len(), 2, "{way:?}");
        assert_eq!(on(&mut s, 2, made[0]), ["B"], "{way:?}");
        let (mut s, made, _) = arrive(way, &[("C", "Pipes", &[])], there, &["0"]);
        let layers = layers_of(&mut s, 2);
        assert_eq!((layers.len(), named(&layers, "C")["name_univ"].as_str()), (3, Some("Pipes")), "{way:?}: {layers:?}");
        assert_eq!(on(&mut s, 2, made[0]), ["C"], "{way:?}");
    }
}

#[test]
fn a_layer_that_says_no_universal_name_is_found_by_its_name_in_any_letter_case() {
    for way in WAYS {
        for (source, there) in [(("Notes", ""), ("NOTES", "")), (("Notes", "Notes"), ("notes", "")), (("Notes", ""), ("NOTES", "Memo"))] {
            let (mut s, made, _) = arrive(way, &[(source.0, source.1, &[])], &[(there.0, there.1, &[])], &["0"]);
            assert_eq!(layers_of(&mut s, 2).len(), 1, "{way:?} {source:?} {there:?}");
            assert_eq!(on(&mut s, 2, made[0]), [there.0], "{way:?} {source:?} {there:?}");
        }
        // Two layers that each say a universal name of their own are two layers, though the names differ in letter case alone.
        let (mut s, made, _) = arrive(way, &[("Notes", "Notes", &[])], &[("notes", "Memo", &[])], &["0"]);
        assert_eq!(layers_of(&mut s, 2).len(), 2, "{way:?}");
        assert_eq!(on(&mut s, 2, made[0]), ["Notes"], "{way:?}");
    }
}

#[test]
fn a_locked_layer_of_the_page_takes_no_pasted_shape_and_the_paste_says_so() {
    for way in [Way::Paste, Way::Drawing] {
        let source: &[Row<'_>] = &[("Notes", "Notes", &[]), ("Free", "Free", &[])];
        let (mut s, made, answer) = arrive(way, source, &[("Notes", "Notes", &[("Lock", "1")])], &["0", "0;1"]);
        assert_eq!(on(&mut s, 2, made[0]), Vec::<String>::new(), "{way:?}");
        assert_eq!(on(&mut s, 2, made[1]), ["Free"], "{way:?}");
        assert!(answer["notes"].to_string().contains("\\\"Notes\\\" of the page is locked"), "{way:?}: {answer}");
    }
}

#[test]
fn a_shape_that_arrives_on_a_hidden_layer_of_the_page_is_put_there_and_the_answer_says_so() {
    for way in WAYS {
        let (mut s, made, answer) = arrive(way, &[("Notes", "Notes", &[])], &[("Notes", "Notes", &[("Visible", "0")])], &["0"]);
        assert_eq!(on(&mut s, 2, made[0]), ["Notes"], "{way:?}");
        assert!(answer["notes"].to_string().contains("\\\"Notes\\\" of the page is hidden"), "{way:?}: {answer}");
        let (_, _, answer) = arrive(way, &[("Notes", "Notes", &[])], &[("Notes", "Notes", &[])], &["0"]);
        assert!(!answer["notes"].to_string().contains("hidden"), "{way:?}: {answer}");
    }
}

/// A drawing of two pages with a group (3) on page 1 that is on no layer. Its member 1 is on a layer `Kept` that is locked and active, and its member 2 on none. Page 2 is empty.
fn with_a_locked_member() -> Session {
    let frame = [("PinX", "3"), ("PinY", "4"), ("Width", "4"), ("Height", "2"), ("LocPinX", "2"), ("LocPinY", "1")];
    let group = frame.iter().fold(ShapeBuilder::new(3).group(), |shape, (name, value)| shape.cell(name, value));
    let group = group.child(boxed(1, 1.0, "0")).child(boxed(2, 3.0, ""));
    session_of(with_layers(PageBuilder::new(), &[("Kept", "Kept", &[("Lock", "1"), ("Active", "1")])]).shape(group), PageBuilder::new())
}

/// The ids of the members of the group `id` of page `page`.
fn members_of(s: &Session, page: u32, id: u32) -> Vec<u32> {
    let d = doc(s);
    d.shape(&d.find_shape(Owner::Page(page), id).unwrap()).unwrap().children.iter().map(|m| m.id).collect()
}

/// A shape on a locked layer is not copied by itself. It goes with its group.
#[test]
fn a_layer_made_locked_for_a_paste_is_not_made_active_and_holds_the_shapes() {
    for way in WAYS {
        let (mut s, made, _) = go(with_a_locked_member(), &[3], way, &[]);
        let layers = layers_of(&mut s, 2);
        let kept = named(&layers, "Kept");
        assert_eq!((layers.len(), kept["lock"].as_bool(), kept["active"].as_bool()), (1, Some(true), Some(false)), "{way:?}: {kept}");
        let members = members_of(&s, 2, made[0]);
        assert_eq!((on(&mut s, 2, members[0]), on(&mut s, 2, members[1])), (vec!["Kept".to_owned()], Vec::new()), "{way:?}");
    }
}

#[test]
fn the_members_of_a_pasted_group_keep_their_own_layers() {
    let mut s = two_pages(&[("Low", "Low", &[]), ("High", "High", &[])], &[], &["0", "1"]);
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [1, 2], "page": 1})));
    run(&mut s, "edit.copy", json!({"ids": [group], "page": 1}));
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({"page": 2})))[0];
    let members = members_of(&s, 2, pasted);
    let lists: Vec<Vec<String>> = members.iter().map(|&id| on(&mut s, 2, id)).collect();
    assert_eq!(lists, [["Low"], ["High"]]);
    check_session(&s).unwrap();
}

#[test]
fn a_paste_on_the_same_page_keeps_the_list_a_shape_has() {
    let mut s = two_pages(&[("Notes", "Notes", &[]), ("Extra", "Extra", &[])], &[], &["0;1"]);
    run(&mut s, "edit.copy", json!({"ids": [1], "page": 1}));
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    assert_eq!((on(&mut s, 1, pasted), layers_of(&mut s, 1).len()), (vec!["Notes".to_owned(), "Extra".to_owned()], 2));
    // A locked layer too, which a member of a group is on.
    let mut s = with_a_locked_member();
    run(&mut s, "edit.copy", json!({"ids": [3], "page": 1}));
    let pasted = ids_of(&run(&mut s, "edit.paste", json!({"page": 1})))[0];
    let member = members_of(&s, 1, pasted)[0];
    assert_eq!((on(&mut s, 1, member), layers_of(&mut s, 1).len()), (vec!["Kept".to_owned()], 1));
}

// ---- pictures ---------------------------------------------------------------------------------------------------------------------

fn png() -> &'static [u8] {
    b"\x89PNG a picture for the tests"
}

/// Page 1 holds a box (6), a cropped and turned picture (7), a second picture of the same part (8) and an embedded object (9); page 2 is empty.
fn with_pictures() -> Vec<u8> {
    let pin = |x: &str| format!(r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="3"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/>"#);
    let foreign = |id: u32, x: &str, cells: &str, kind: &str, rel: &str| {
        let data = format!(r#"<ForeignData ForeignType="{kind}" CompressionType="PNG"><Rel r:id="{rel}"/></ForeignData>"#);
        format!(r#"<Shape ID="{id}" Type="Foreign">{}{cells}{data}</Shape>"#, pin(x))
    };
    let cut = r#"<Cell N="Angle" V="0.5"/><Cell N="ImgOffsetX" V="-0.5"/><Cell N="ImgWidth" V="2.5"/>"#;
    let shapes =
        [shape(6, &pin("1")), foreign(7, "4", cut, "Bitmap", "rId1"), foreign(8, "7", "", "Bitmap", "rId1"), foreign(9, "9", "", "Object", "rId2")]
            .concat();
    let first = PageSpec::new(1, "P").shapes(&shapes).rel("rId1", &format!("{OD}image"), "../media/image1.png").rel(
        "rId2",
        &format!("{OD}oleObject"),
        "../embeddings/oleObject1.bin",
    );
    let object = "application/vnd.openxmlformats-officedocument.oleObject";
    let parts = Pkg::new().part(&format!("{DIR}/media/image1.png"), "image/png", png()).part(
        &format!("{DIR}/embeddings/oleObject1.bin"),
        object,
        b"an object",
    );
    VsdxBuilder::new().page(first).page(PageSpec::new(2, "Q")).with(parts).build()
}

fn opened_pictures(dir: &Dir) -> Session {
    let path = dir.path("pictures.vsdx");
    std::fs::write(&path, with_pictures()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

fn shape_on(d: &Document, page: u32, id: u32) -> &Shape {
    d.shape(&d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"))).unwrap()
}

fn bytes_of(shape: &Shape) -> Option<&[u8]> {
    shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).map(|media| &*media.bytes)
}

fn cell_of(shape: &Shape, name: &str) -> Option<String> {
    shape.sheet.cell(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

#[test]
fn a_cropped_and_turned_picture_and_two_of_one_file_are_pasted_on_another_page_and_saved_in_each_format() {
    let dir = Dir::new();
    let mut s = opened_pictures(&dir);
    run(&mut s, "layer.add", json!({"page": 1, "name": "Photos"}));
    run(&mut s, "layer.assign", json!({"page": 1, "ids": [7], "layers": ["Photos"]}));
    run(&mut s, "edit.copy", json!({"page": 1, "ids": [6, 7, 8]}));
    let made = ids_of(&run(&mut s, "edit.paste", json!({"page": 2})));
    assert_eq!(made.len(), 3);
    // The object stays where it is: an .odg holds no object of a VSDX file.
    run(&mut s, "shape.delete", json!({"page": 1, "ids": [9]}));
    for name in ["out.vsdx", "out.odg", "out.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        let d = doc(&t);
        let second = d.pages.iter().nth(1).unwrap().id;
        let ids: Vec<u32> = d.page(second).unwrap().shapes.iter().map(|x| x.id).collect();
        assert_eq!(ids.len(), 3, "{name}");
        let (cropped, plain) = (shape_on(d, second, ids[1]), shape_on(d, second, ids[2]));
        assert_eq!((bytes_of(cropped), bytes_of(plain)), (Some(png()), Some(png())), "{name}");
        assert_eq!(cell_of(cropped, "Angle").and_then(|a| a.parse::<f64>().ok()).map(|a| (a * 1000.0).round()), Some(500.0), "{name}");
        assert_eq!(on(&mut t, second, ids[1]), ["Photos"], "{name}");
        if name != "out.diacraft" {
            let saved = std::fs::read(&path).unwrap();
            let names: Vec<String> = if name == "out.vsdx" { sheet_files_world::parts_of(&saved).into_keys().collect() } else { part_names(&saved) };
            let held = names.iter().filter(|p| p.ends_with(".png") && !p.to_ascii_lowercase().contains("thumbnail")).count();
            assert_eq!(held, 1, "{name}: the picture is held once, {names:?}");
        }
    }
}

#[test]
fn a_picture_copied_and_then_deleted_is_pasted_on_another_page_and_after_its_page_is_gone() {
    let dir = Dir::new();
    let mut s = opened_pictures(&dir);
    run(&mut s, "edit.cut", json!({"page": 1, "ids": [7]}));
    let id = ids_of(&run(&mut s, "edit.paste", json!({"page": 2})))[0];
    assert_eq!(bytes_of(shape_on(doc(&s), 2, id)), Some(png()));
    run(&mut s, "page.delete", json!({"id": 1}));
    let again = ids_of(&run(&mut s, "edit.paste", json!({"page": 2})))[0];
    assert_eq!(bytes_of(shape_on(doc(&s), 2, again)), Some(png()));
    check_session(&s).unwrap();
}

#[test]
fn an_embedded_object_in_a_selection_of_three_goes_along_with_the_others() {
    let dir = Dir::new();
    let mut s = opened_pictures(&dir);
    run(&mut s, "edit.copy", json!({"page": 1, "ids": [6, 7, 9]}));
    let answer = run(&mut s, "edit.paste", json!({"page": 2}));
    assert_eq!(ids_of(&answer).len(), 3, "{answer}");
    assert!(answer.get("notes").is_none(), "{answer}");
    check_session(&s).unwrap();
}

#[test]
fn a_paste_on_another_page_is_one_step_that_takes_the_pictures_and_the_layers_back() {
    let dir = Dir::new();
    let mut s = opened_pictures(&dir);
    run(&mut s, "layer.add", json!({"page": 1, "name": "Photos"}));
    run(&mut s, "layer.assign", json!({"page": 1, "ids": [7], "layers": ["Photos"]}));
    run(&mut s, "edit.copy", json!({"page": 1, "ids": [7]}));
    let before = snapshot(&s);
    let id = ids_of(&run(&mut s, "edit.paste", json!({"page": 2})))[0];
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Paste"));
    assert_eq!(layers_of(&mut s, 2).len(), 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "the shapes and the layers made are gone");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(bytes_of(shape_on(doc(&s), 2, id)), Some(png()));
    assert_eq!(on(&mut s, 2, id), ["Photos"]);
    check_session(&s).unwrap();
}

/// A flat drawing of two pages: the first holds a frame whose picture is linked (`../photo.png`) and not held.
fn linked_picture() -> Vec<u8> {
    let frame = r#"<draw:frame draw:style-name="gr1" draw:layer="layout" draw:name="linked" svg:width="2cm" svg:height="2cm" svg:x="1cm" svg:y="1cm"><draw:image xlink:href="../photo.png" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#;
    Drawing::new().page(frame).page("").flat_bytes()
}

/// Where the picture of a shape read from an `.odg` is linked to, by what the shape keeps of the picture's element.
fn link_of(shape: &Shape) -> Option<String> {
    shape.foreign.as_ref()?.ext.get()?.odf.raw.get("xlink:href").map(str::to_owned)
}

#[test]
fn a_linked_picture_that_is_not_held_keeps_its_link_on_the_other_page() {
    let dir = odg_build::Dir::new();
    let mut s = odg_build::open_bytes_in(&dir, "linked.fodg", &linked_picture());
    let pages: Vec<u32> = doc(&s).pages.iter().map(|p| p.id).collect();
    let linked = odg_build::id_of(doc(&s), 0, "linked");
    run(&mut s, "edit.copy", json!({"page": pages[0], "ids": [linked]}));
    let id = ids_of(&run(&mut s, "edit.paste", json!({"page": pages[1]})))[0];
    let links = |d: &Document| d.pages.iter().flat_map(|page| page.shapes.iter()).map(|shape| link_of(shape)).collect::<Vec<_>>();
    let link = Some("../photo.png".to_owned());
    assert_eq!(link_of(shape_on(doc(&s), pages[1], id)), link, "the pasted one, in the drawing");
    // A flat drawing is no type of Save As: the types that are hold both links.
    for name in ["out.odg", "out.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": path}));
        assert_eq!(links(doc(&back)), [link.clone(), link.clone()], "{name}: both frames keep the link");
    }
}

// ---- a dropped master -------------------------------------------------------------------------------------------------------------

/// A drawing whose page 1 shape on the layer `source` is the master `Pipe` of a new stencil, and whose page 2 holds the layers `there`. → the session and the stencil.
fn with_master(source: Row<'_>, there: &[Row<'_>]) -> (Session, String) {
    let mut s = two_pages(&[source], there, &["0"]);
    let stencil = run(&mut s, "stencil.new", json!({}))["id"].as_str().unwrap().to_owned();
    run(&mut s, "master.from_shapes", json!({"stencil": stencil, "page": 1, "shapes": [1], "name": "Pipe"}));
    (s, stencil)
}

fn drop_pipe(s: &mut Session, stencil: &str, page: u32) -> u32 {
    id_of(&run(s, "shape.drop", json!({"stencil": stencil, "master": "Pipe", "page": page, "x": 2.0, "y": 2.0})))
}

#[test]
fn a_dropped_master_joins_the_layer_of_its_universal_name_and_else_brings_its_layer_with_every_setting() {
    let (mut s, stencil) = with_master(("Rohre", "Pipes", RED), &[("Walls", "Walls", &[]), ("Pipes", "Pipes", &[])]);
    let there = drop_pipe(&mut s, &stencil, 2);
    assert_eq!((on(&mut s, 2, there), layers_of(&mut s, 2).len()), (vec!["Pipes".to_owned()], 2));
    let bare = u32::try_from(run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap()).unwrap();
    let before = snapshot(&s);
    let made = drop_pipe(&mut s, &stencil, bare);
    let layers = layers_of(&mut s, bare);
    let pipes = named(&layers, "Rohre");
    assert_eq!(pipes["name_univ"], "Pipes", "{pipes}");
    let flags = ["visible", "print", "active", "snap", "glue"].map(|k| pipes[k].as_bool().unwrap());
    assert_eq!((flags, pipes["color"].as_str()), ([false, false, true, false, false], Some("#ff0000")), "{pipes}");
    assert_eq!(on(&mut s, bare, made), ["Rohre"]);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "the shape and the layer it brought are gone");
    check_session(&s).unwrap();
}

#[test]
fn a_dropped_master_with_a_universal_name_the_page_holds_twice_or_none_is_joined_by_its_name() {
    let (mut s, stencil) = with_master(("B", "Pipes", &[]), &[("A", "Pipes", &[]), ("B", "Pipes", &[])]);
    let there = drop_pipe(&mut s, &stencil, 2);
    assert_eq!((on(&mut s, 2, there), layers_of(&mut s, 2).len()), (vec!["B".to_owned()], 2));
    let (mut s, stencil) = with_master(("Notes", "", &[]), &[("NOTES", "", &[])]);
    let there = drop_pipe(&mut s, &stencil, 2);
    assert_eq!((on(&mut s, 2, there), layers_of(&mut s, 2).len()), (vec!["NOTES".to_owned()], 1));
    check_session(&s).unwrap();
}
