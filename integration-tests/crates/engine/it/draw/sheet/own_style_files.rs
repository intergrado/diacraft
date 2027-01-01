//! A style that a file gives a shape of a stencil goes before what the master holds, and each kind of file keeps the look: a shape with a style, one that has it with
//! its formatting kept, and one with none. The reader of an `.odg` gives a shape of a stencil no link that the file only needs, and neither does the opening of a drawing
//! of DiaCraft's own that was made from one.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Links, Owner, PartRole, RowKey, ShapeRef};
use diacraft_engine::Session;
use diacraft_engine::check::seams::with_parts_of;
use diacraft_engine::theme::theme_style_id;
use diacraft_sheetxml::model::{Budget, content_stamp, open_limits};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, cell, cell_f, shape_with};
use serde_json::json;

use super::own_style::{drawn, give, heavy, holds, letters, links, said_by, weight};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::io::formats::odgfile::odg_jumps_ride::edited;
use crate::run;
use crate::support::native_common::{Dir, opened, pinned, status};
use crate::support::odg_build::content_of;

/// The three shapes of [`file`]: with the style, with it and the size of its letters kept, and with none.
const SHAPES: [u32; 3] = [1, 2, 3];

const READ: [(f64, f64); 3] = [(6.0, 24.0), (6.0, 10.0), (0.24, 10.0)];

/// A size in points as a file holds it.
fn inches(points: f64) -> String {
    (points / 72.0).to_string()
}

fn letters_of(points: f64) -> String {
    format!(r#"<Section N="Character"><Row IX="0">{}</Row></Section>"#, cell("Size", &inches(points)))
}

/// A drawing whose master holds a line of 0.24 pt that the theme gives by a formula and letters of 10 pt, on style 3. Style 7 is based on the root: a red line of 6 pt, and letters of 24 pt. The first two
/// shapes have style 7 for the three families, and the second the size of its letters for its own; the third has no link.
fn file() -> Vec<u8> {
    let styles = format!(
        r##"<StyleSheet ID="3" NameU="Master" LineStyle="0" FillStyle="0" TextStyle="0">{}{}</StyleSheet><StyleSheet ID="7" NameU="Heavy" LineStyle="0" FillStyle="0" TextStyle="0">{}{}{}</StyleSheet>"##,
        cell("LineWeight", &inches(0.75)),
        letters_of(12.0),
        cell("LineWeight", &inches(6.0)),
        cell("LineColor", "#ff0000"),
        letters_of(24.0),
    );
    let outline = r#"<Section N="Geometry" IX="0"><Row T="RelMoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="RelLineTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="0"/></Row><Row T="RelLineTo" IX="3"><Cell N="X" V="1"/><Cell N="Y" V="1"/></Row><Row T="RelLineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1"/></Row><Row T="RelLineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"#;
    let frame = [("PinX", "0.75"), ("PinY", "0.5"), ("Width", "1.5"), ("Height", "1"), ("LocPinX", "0.75"), ("LocPinY", "0.5")];
    let frame: String = frame.iter().map(|(name, value)| cell(name, value)).collect();
    let line = cell_f("LineWeight", &inches(0.24), "THEMEVAL(\"LineWeight\",0.24PT)");
    let held = format!("{frame}{line}{}{outline}<Text>Words</Text>", letters_of(10.0));
    let master = shape_with(5, r#" Type="Shape" LineStyle="3" FillStyle="3" TextStyle="3""#, &held);
    let paper = cell("PageWidth", "8") + &cell("PageHeight", "8") + &cell("PageScale", "1") + &cell("DrawingScale", "1");
    let given = r#" LineStyle="7" FillStyle="7" TextStyle="7""#;
    let kept = letters_of(10.0);
    let shapes: String = [(1, given, ""), (2, given, kept.as_str()), (3, "", "")]
        .iter()
        .map(|(id, links, own)| {
            let pin = cell("PinX", &(f64::from(*id) * 2.0).to_string()) + &cell("PinY", "4");
            shape_with(*id, &format!(r#" Type="Shape" Master="2"{links}"#), &format!("{pin}{own}"))
        })
        .collect();
    VsdxBuilder::new()
        .more_styles(&styles)
        .master(MasterSpec::new(2, "Box").shapes(&master))
        .page(PageSpec::new(1, "One").sheet(&paper).shapes(&shapes))
        .build()
}

/// The weight of the line and the size of the letters of each of the three, in points.
fn looks(d: &Document) -> [(f64, f64); 3] {
    SHAPES.map(|id| (weight(d, id), letters(d, id)))
}

#[test]
fn a_file_whose_shape_has_a_style_and_no_cell_of_its_own_opens_with_the_look_of_the_style() {
    let dir = Dir::new();
    let mut s = opened(&dir.write("given.vsdx", &file()));
    assert_eq!(looks(doc(&s)), READ);
    run(&mut s, "style.set", json!({ "id": 7, "shape_format": { "weight": 3.0 } }));
    assert_eq!(looks(doc(&s)), [(3.0, 24.0), (3.0, 10.0), (0.24, 10.0)]);
}

/// The commands give the look that the file has.
#[test]
fn a_style_given_by_command_to_the_shape_with_none_makes_it_one_of_the_others() {
    let dir = Dir::new();
    let path = dir.write("given.vsdx", &file());
    for (preserve, wanted) in [(false, READ[0]), (true, READ[1])] {
        let mut s = opened(&path);
        give(&mut s, 7, &[3], preserve);
        assert_eq!((weight(doc(&s), 3), letters(doc(&s), 3)), wanted, "kept: {preserve}");
        assert!(!holds(doc(&s), 3, &CellAddr::direct("LineWeight")), "the weight is the style's alone, though the theme gives the master's");
    }
}

#[test]
fn each_kind_of_file_opens_again_with_the_same_look() {
    let dir = Dir::new();
    let path = dir.write("given.vsdx", &file());
    let picture = drawn(doc(&opened(&path)));
    for name in ["again.vsdx", "again.diacraft", "again.odg"] {
        let mut s = opened(&path);
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let read = opened(&dir.path(name));
        assert_eq!(looks(doc(&read)), READ, "{name}");
        assert!(drawn(doc(&read)) == picture, "{name}: the picture");
    }
}

/// A shape dropped from a stencil and given a style in a drawing of each kind, saved and opened again.
#[test]
fn a_style_given_in_a_new_drawing_is_there_when_each_kind_of_file_is_opened_again() {
    for name in ["new.vsdx", "new.diacraft", "new.odg"] {
        let dir = Dir::new();
        let mut s = pinned();
        let [given, bare] = [2.0, 5.0].map(|x| drop_shape(&mut s, "rectangle", x, 3.0));
        run(&mut s, "shape.set_text", json!({ "page": 1, "id": given, "text": "Words" }));
        let style = heavy(&mut s);
        give(&mut s, style, &[given], false);
        let look = |d: &Document| [given, bare].map(|id| (weight(d, id), letters(d, id)));
        let (wanted, picture) = (look(doc(&s)), drawn(doc(&s)));
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let read = opened(&dir.path(name));
        assert_eq!(look(doc(&read)), wanted, "{name}");
        assert!(drawn(doc(&read)) == picture, "{name}: the picture");
        assert_eq!(links(doc(&read), bare), Links::default(), "{name}: the other shape has no link");
    }
}

/// A drawing of four shapes of a stencil, a line and a group among them.
fn stencils_shapes(s: &mut Session) -> Vec<u32> {
    let masters = [("rectangle", 1.5, 2.0), ("circle", 4.0, 2.0), ("uml-class.class", 6.5, 3.0), ("uml-class.generalization", 4.0, 5.0)];
    let ids: Vec<u32> = masters.map(|(master, x, y)| drop_shape(s, master, x, y)).to_vec();
    run(s, "shape.set_text", json!({ "page": 1, "id": ids[0], "text": "Words" }));
    ids
}

/// The links of every shape of the page that stands for a shape of a master, and of what is inside it, that has one.
fn linked(d: &Document) -> Vec<(u32, Links)> {
    let mut found = Vec::new();
    let mut open: Vec<_> = d.page(1).unwrap().shapes.iter().collect();
    while let Some(shape) = open.pop() {
        if (shape.master.is_some() || shape.master_shape.is_some()) && shape.sheet.links != Links::default() {
            found.push((shape.id, shape.sheet.links));
        }
        open.extend(shape.children.iter());
    }
    found
}

#[test]
fn a_stencils_shape_comes_back_from_an_odg_as_it_was_with_a_theme_and_without_one() {
    for (theme, name) in [(None, "plain.odg"), (Some("tidepool"), "themed.odg")] {
        let dir = Dir::new();
        let mut s = pinned();
        stencils_shapes(&mut s);
        if let Some(theme) = theme {
            run(&mut s, "theme.apply", json!({ "theme": theme }));
        }
        let picture = drawn(doc(&s));
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let mut read = opened(&dir.path(name));
        assert_eq!(linked(doc(&read)), Vec::new(), "{name}: a link that only the markup needs");
        assert!(drawn(doc(&read)) == picture, "{name}: the picture");
        let bytes = dir.read(name);
        run(&mut read, "file.save", json!({}));
        assert!(dir.read(name) == bytes, "{name}: a save with no edit writes the same bytes");
    }
}

/// A theme chosen in the drawing of an `.odg` reaches its shapes by links of their own, and what their masters hold is theirs from then on.
#[test]
fn a_theme_chosen_in_an_odg_leaves_what_the_masters_hold() {
    let dir = Dir::new();
    let mut s = pinned();
    let ids = stencils_shapes(&mut s);
    run(&mut s, "file.save_as", json!({ "path": dir.path("shapes.odg") }));
    let mut read = opened(&dir.path("shapes.odg"));
    let before = [ids[0], ids[1]].map(|id| (weight(doc(&read), id), letters(doc(&read), id)));
    run(&mut read, "theme.apply", json!({ "theme": "tidepool" }));
    assert_eq!([ids[0], ids[1]].map(|id| (weight(doc(&read), id), letters(doc(&read), id))), before);
    let picture = drawn(doc(&read));
    run(&mut read, "file.save", json!({}));
    let again = opened(&dir.path("shapes.odg"));
    assert!(drawn(doc(&again)) == picture, "the picture");
}

/// A drawing of DiaCraft's own that an earlier version made from an `.odg` holds the links that its reader gave: they go as it opens, and that is no edit.
#[test]
fn a_drawing_of_diacrafts_own_that_was_made_from_an_odg_opens_with_no_link_to_the_root_and_unchanged() {
    let dir = Dir::new();
    let mut s = pinned();
    let ids = stencils_shapes(&mut s);
    run(&mut s, "file.save_as", json!({ "path": dir.path("shapes.odg") }));
    let read = opened(&dir.path("shapes.odg"));
    let picture = drawn(doc(&read));
    let mut earlier = doc(&read).clone();
    let page = Arc::make_mut(earlier.pages.get_mut(0).unwrap());
    for at in 0..page.shapes.len() {
        let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        Arc::make_mut(&mut shape.sheet).links = Links { line: Some(0), fill: Some(0), text: Some(0) };
    }
    let at = ShapeRef::top(Owner::Page(1), 0);
    assert_ne!(earlier.shape(&at).unwrap().sheet.links, Links::default());
    // The file says the stamp of the drawing as it was read from the `.odg`, so that the picture that file had goes on to the next.
    let stamp = content_stamp(&earlier, &mut Budget::for_open(&open_limits())).unwrap();
    let state = diacraft_native::State { content_stamp: Some(stamp), ..diacraft_native::State::default() };
    let written = diacraft_native::write(&earlier, &state, None, &diacraft_native::WriteOptions::default()).unwrap();
    let path = dir.write("earlier.diacraft", &written.bytes);
    // Saved once, the file has the preview that every file of a save has, and the page's part as it was.
    run(&mut opened(&path), "file.save", json!({}));
    let (held, _) = diacraft_native::read(&dir.read("earlier.diacraft"), &diacraft_native::Limits::default()).unwrap();
    assert_eq!(linked(&held).len(), linked(&earlier).len(), "the file holds the links");
    let pictures = |d: &Document| d.parts.iter().filter(|part| part.role == PartRole::Thumbnail).count();
    assert_eq!((pictures(&earlier), pictures(&held)), (1, 1), "and the picture that the .odg had");
    let bytes = dir.read("earlier.diacraft");
    let mut now = opened(&path);
    assert_eq!(linked(doc(&now)), Vec::new());
    assert!(ids.iter().all(|id| links(doc(&now), *id) == Links::default()));
    assert!(drawn(doc(&now)) == picture, "the picture that the earlier version drew");
    assert_eq!(status(&mut now)["dirty"], json!(false));
    run(&mut now, "file.save", json!({}));
    assert!(dir.read("earlier.diacraft") == bytes, "a save with no edit writes the file's own bytes");
    assert_eq!(now.content_unchanged(), Some(true));
    run(&mut now, "shape.set_text", json!({ "page": 1, "id": ids[0], "text": "Other words" }));
    assert_eq!(now.content_unchanged(), Some(false), "an edit is one");
}

/// The content of an `.odg` as a version wrote it that had a shape take its letters from its master, whatever style it follows: the data of the shape says that it has none of its own.
fn with_the_letters_of_the_masters(content: &str) -> String {
    const LETTERS: &str = " diacraft:s-Character=\"";
    const GONE: &str = " diacraft:gone=\"";
    let styles = content.split_inclusive("</style:style>").map(|style| {
        let Some((before, rest)) = style.split_once(LETTERS) else { return style.to_owned() };
        let without = [before, rest.split_once('"').unwrap().1].concat();
        without.replacen(GONE, &format!("{GONE}s.Character._ "), 1)
    });
    styles.collect()
}

/// A theme chosen by such a version in the drawing of an `.odg`: the letters are the shape's own from the opening on, and a save that writes the data of every shape again says so.
#[test]
fn a_theme_that_an_earlier_version_chose_in_an_odg_is_saved_when_each_shape_is_written_again() {
    let dir = Dir::new();
    let mut s = pinned();
    let ids = stencils_shapes(&mut s);
    run(&mut s, "file.save_as", json!({ "path": dir.path("plain.odg") }));
    let mut read = opened(&dir.path("plain.odg"));
    run(&mut read, "theme.apply", json!({ "theme": "tidepool" }));
    run(&mut read, "file.save_as", json!({ "path": dir.path("late.odg") }));
    let late = dir.read("late.odg");
    let earlier = edited(&late, with_the_letters_of_the_masters);
    assert_ne!(content_of(&earlier), content_of(&late));
    let path = dir.write("earlier.odg", &earlier);
    let mut now = opened(&path);
    let size = CellAddr::in_row("Character", None, RowKey::Ix(0), "Size");
    assert!(holds(doc(&now), ids[1], &size), "the circle holds what its master says");
    // A wider page has every shape written again.
    run(&mut now, "page.size", json!({ "page": 1, "width": 20.0, "height": 15.0 }));
    let picture = drawn(doc(&now));
    run(&mut now, "file.save", json!({}));
    let again = opened(&path);
    assert!(holds(doc(&again), ids[1], &size));
    assert!(drawn(doc(&again)) == picture, "the picture");
}

/// A shape that follows the theme through its master has the style of the theme for the parent of its own in an `.odg`, for the programs that read no master.
#[test]
fn a_shape_that_follows_the_theme_through_its_master_names_the_style_in_each_odg() {
    let dir = Dir::new();
    let named = |name: &str| content_of(&dir.read(name)).matches("style:family=\"graphic\" style:parent-style-name=\"Theme\"").count();
    let mut s = pinned();
    let ids = stencils_shapes(&mut s);
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("themed.odg") }));
    let wanted = named("themed.odg");
    assert!(wanted >= ids.len(), "{wanted}");
    // A drawing of DiaCraft's own that came from it is written into an `.odg` from the model alone.
    run(&mut opened(&dir.path("themed.odg")), "file.save_as", json!({ "path": dir.path("own.diacraft") }));
    let mut own = opened(&dir.path("own.diacraft"));
    assert_eq!(linked(doc(&own)), Vec::new());
    let picture = drawn(doc(&own));
    run(&mut own, "file.save_as", json!({ "path": dir.path("again.odg") }));
    assert_eq!(named("again.odg"), wanted);
    let read = opened(&dir.path("again.odg"));
    assert_eq!(linked(doc(&read)), Vec::new());
    assert!(drawn(doc(&read)) == picture, "the picture");
    // The next save into that file, of one shape that changed, leaves the others as they are.
    let styles = |name: &str| content_of(&dir.read(name)).split("</style:style>").map(str::to_owned).collect::<Vec<_>>();
    let before = styles("again.odg");
    run(&mut own, "shape.set_text", json!({ "page": 1, "id": ids[1], "text": "Words" }));
    run(&mut own, "file.save", json!({}));
    assert_eq!(named("again.odg"), wanted);
    let after = styles("again.odg");
    let kept = before.iter().filter(|style| after.contains(style)).count();
    assert!(kept + 3 >= before.len(), "{kept} of {} styles are as they were", before.len());
}

/// A save with no room for a second drawing beside its own reads its file back in parts, and the shapes of a part have the links that they have in the whole.
#[test]
fn a_check_that_reads_the_file_in_parts_finds_the_shapes_of_a_stencil_as_they_were() {
    for theme in [None, Some("tidepool")] {
        let dir = Dir::new();
        let mut s = pinned();
        stencils_shapes(&mut s);
        if let Some(theme) = theme {
            run(&mut s, "theme.apply", json!({ "theme": theme }));
        }
        let saved = with_parts_of(1, || run(&mut s, "file.save_as", json!({ "path": dir.path("parts.odg") })));
        assert_eq!((&saved["checked"]["done"], &saved["checked"]["classes"]), (&json!(true), &json!([])), "{theme:?}");
    }
}

/// The shape followed the theme through its master in the file, and follows it through its next one.
#[test]
fn a_shape_of_an_odg_follows_the_theme_still_when_it_is_changed_into_another() {
    let dir = Dir::new();
    let mut s = pinned();
    let ids = stencils_shapes(&mut s);
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("themed.odg") }));
    let mut read = opened(&dir.path("themed.odg"));
    let changed = run(&mut read, "shape.change", json!({ "page": 1, "ids": [ids[0]], "stencil": "basic", "master": "ellipse" }));
    let now = changed["renumbered"][0]["now"].as_u64().map_or(ids[0], |id| u32::try_from(id).unwrap());
    assert_eq!(links(doc(&read), now), Links::default());
    assert_eq!(said_by(doc(&read), now, "LineColor").1, theme_style_id(doc(&read)));
    let picture = drawn(doc(&read));
    let saved = run(&mut read, "file.save", json!({}));
    assert_eq!(saved["checked"]["classes"], json!([]), "{saved}");
    assert!(drawn(doc(&opened(&dir.path("themed.odg")))) == picture, "the picture");
    run(&mut read, "shape.set_text", json!({ "page": 1, "id": now, "text": "Other words" }));
    let saved = run(&mut read, "file.save", json!({}));
    assert_eq!(saved["checked"]["classes"], json!([]), "{saved}");
}

/// No Style given to a shape of a stencil takes the look of its master away, also in a drawing that came from an `.odg`, which has no name for it.
#[test]
fn no_style_given_in_the_drawing_of_an_odg_stays_in_each_kind_of_file() {
    let dir = Dir::new();
    let mut s = pinned();
    let shape = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    let dropped = weight(doc(&s), shape);
    run(&mut s, "file.save_as", json!({ "path": dir.path("shapes.odg") }));
    let mut read = opened(&dir.path("shapes.odg"));
    give(&mut read, 0, &[shape], false);
    let (wanted, picture) = (weight(doc(&read), shape), drawn(doc(&read)));
    assert_ne!(wanted, dropped, "the weight of the root style");
    for name in ["none.odg", "none.diacraft", "none.vsdx"] {
        run(&mut read, "file.save_as", json!({ "path": dir.path(name) }));
        let again = opened(&dir.path(name));
        assert_eq!(weight(doc(&again), shape), wanted, "{name}");
        assert!(drawn(doc(&again)) == picture, "{name}: the picture");
    }
}

/// The three findings of a style with a cleared box, one that names no fill and one that is deleted, there and back.
#[test]
fn a_cleared_box_an_unnamed_fill_and_a_deleted_style_are_the_same_in_a_file_opened_again() {
    let mut s = pinned();
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    let [cleared, unnamed, deleted] = [2.0, 5.0, 8.0].map(|x| drop_shape(&mut s, "rectangle", x, 3.0));
    let without_fill = id_of(&run(&mut s, "style.add", json!({ "name": "Lines", "includes_fill": false, "shape_format": { "weight": 6.0 } })));
    let with_fill = heavy(&mut s);
    let gone = id_of(&run(&mut s, "style.add", json!({ "name": "Gone", "shape_format": { "weight": 4.0 } })));
    for (style, shape) in [(without_fill, cleared), (with_fill, unnamed), (gone, deleted)] {
        give(&mut s, style, &[shape], false);
    }
    run(&mut s, "style.delete", json!({ "id": gone }));
    let shown = |d: &Document| [cleared, unnamed, deleted].map(|id| (weight(d, id), letters(d, id), said_by(d, id, "FillForegnd").0));
    let (wanted, picture) = (shown(doc(&s)), drawn(doc(&s)));
    assert_eq!(links(doc(&s), cleared).fill, None);
    for name in ["boxes.vsdx", "boxes.diacraft", "boxes.odg"] {
        let dir = Dir::new();
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let read = opened(&dir.path(name));
        if !name.ends_with(".odg") {
            assert_eq!(shown(doc(&read)), wanted, "{name}");
            assert_eq!(
                [cleared, unnamed, deleted].map(|id| links(doc(&read), id)),
                [cleared, unnamed, deleted].map(|id| links(doc(&s), id)),
                "{name}"
            );
        }
        assert!(drawn(doc(&read)) == picture, "{name}: the picture");
    }
}

/// An `.odg` says one parent for the three families, so a shape of one whose line alone has another style holds that line in its cells.
#[test]
fn a_style_for_the_line_alone_is_saved_into_an_odg_on_a_drawn_shape_and_on_one_of_a_stencil() {
    let dir = Dir::new();
    let mut s = pinned();
    let stencils = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    let of_a_tool = id_of(&run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[5.0, 2.0], [7.0, 4.0]] })));
    run(&mut s, "file.save_as", json!({ "path": dir.path("lines.odg") }));
    let mut read = opened(&dir.path("lines.odg"));
    let lines = json!({ "name": "Lines", "includes_fill": false, "includes_text": false, "shape_format": { "weight": 6.0 } });
    let style = id_of(&run(&mut read, "style.add", lines));
    give(&mut read, style, &[stencils, of_a_tool], false);
    let picture = drawn(doc(&read));
    run(&mut read, "file.save", json!({}));
    let bytes = dir.read("lines.odg");
    run(&mut read, "file.save", json!({}));
    assert!(dir.read("lines.odg") == bytes, "a second save is no edit");
    let again = opened(&dir.path("lines.odg"));
    assert_eq!((weight(doc(&again), stencils), weight(doc(&again), of_a_tool)), (6.0, 6.0));
    assert!(drawn(doc(&again)) == picture, "the picture");
}
