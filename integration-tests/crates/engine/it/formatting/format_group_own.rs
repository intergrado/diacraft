//! A group that draws a figure of its own takes a format as a shape does, with its members (`docs/commands/format.md` "Groups"): the front of the Cube of Basic Shapes, the box of
//! a draw.io container. A member whose colour is a formula of the group's follows it: the cube keeps its lighter top and its darker side.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, Shape, ShapeRef, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::io::formats::drawiofile::drawio_library::{file_of, lab, opened as opened_drawio, saved as saved_drawio};
use crate::io::formats::drawiofile::drawio_save_shapes::key_of;
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

const RED: &str = "#ff0000";
const GREEN: &str = "#00b050";

/// A page with one Cube: the group and its members, the top and the side.
struct Cube {
    s: Session,
    group: u32,
    top: u32,
    side: u32,
}

fn cube() -> Cube {
    let mut s = blank_session();
    let group = drop_shape(&mut s, "cube", 4.0, 5.0);
    let parts = members(doc(&s), group);
    let [top, side] = parts[..] else { panic!("the cube has two parts: {parts:?}") };
    Cube { s, group, top, side }
}

fn at(d: &Document, id: u32) -> ShapeRef {
    let page = d.first_foreground_page().unwrap().id;
    d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"))
}

fn shape(d: &Document, id: u32) -> &Shape {
    d.shape(&at(d, id)).unwrap()
}

fn members(d: &Document, group: u32) -> Vec<u32> {
    shape(d, group).children.iter().filter(|m| !m.del).map(|m| m.id).collect()
}

/// What the shape reads in a cell, its own or by inheritance: the text of its value in lower case, and its formula.
fn reads(s: &Session, id: u32, cell: &str) -> (String, Option<String>) {
    let d = doc(s);
    let res = Resolver::new(d);
    let Some(found) = res.resolve(&SheetRef::Shape(at(d, id)), &CellAddr::direct(cell)) else { return (String::new(), None) };
    let value = found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_ascii_lowercase()).unwrap_or_default();
    (value, found.formula.cell.and_then(|c| c.formula.text()).map(str::to_owned))
}

fn number(s: &Session, id: u32, cell: &str) -> f64 {
    let (value, _) = reads(s, id, cell);
    value.parse().unwrap_or_else(|_| panic!("shape {id} has no number in {cell}: {value:?}"))
}

/// The red, green and blue of a colour cell.
fn rgb(s: &Session, id: u32, cell: &str) -> [u8; 3] {
    let (value, _) = reads(s, id, cell);
    let hex = value.strip_prefix('#').unwrap_or_else(|| panic!("shape {id} has no colour in {cell}: {value:?}"));
    [0, 2, 4].map(|k| u8::from_str_radix(&hex[k..k + 2], 16).unwrap())
}

fn format(s: &mut Session, id: u32, params: Json) -> Json {
    let mut params = params;
    params["ids"] = json!([id]);
    run(s, "shape.format", params)
}

/// What the shape itself holds in a cell: its formula and its value.
fn own(s: &Session, id: u32, cell: &str) -> Option<(Option<String>, Option<String>)> {
    let cell = shape(doc(s), id).sheet.cell(cell)?;
    Some((cell.formula.text().map(str::to_owned), cell.value.as_ref().map(|v| v.text().to_owned())))
}

fn look(s: &mut Session, id: u32) -> Json {
    run(s, "shape.formatting", json!({ "ids": [id] }))["shapes"][0].clone()
}

fn svg(s: &mut Session) -> String {
    let dir = Dir::new();
    run(s, "file.export", json!({ "path": dir.path("page.svg") }));
    String::from_utf8(dir.read("page.svg")).unwrap().to_ascii_lowercase()
}

// ---- the cube --------------------------------------------------------------------------------------------------------------------

/// A red cube is red with a lighter top and a darker side, on the page and in what the controls show. Catches a fill that leaves the front, and one written flat over the two tints.
#[test]
fn a_fill_on_a_cube_colours_its_front_and_its_two_faces_follow() {
    let Cube { mut s, group, top, side } = cube();
    let formulas = [reads(&s, top, "FillForegnd").1, reads(&s, side, "FillForegnd").1];
    assert!(formulas.iter().flatten().all(|formula| formula.starts_with("GUARD(TINT(")) && !formulas.contains(&None), "{formulas:?}");
    let before = snapshot(&s);
    format(&mut s, group, json!({ "fill": RED }));
    assert_eq!(reads(&s, group, "FillForegnd").0, RED, "the front");
    assert_eq!([reads(&s, top, "FillForegnd").1, reads(&s, side, "FillForegnd").1], formulas, "the two faces keep their formulas");
    let ([r, g, b], [sr, sg, sb]) = (rgb(&s, top, "FillForegnd"), rgb(&s, side, "FillForegnd"));
    assert!(r == 255 && g > 0 && g == b, "the top is a lighter red: {r} {g} {b}");
    assert!(sr < 255 && sr > 0 && sg == 0 && sb == 0, "the side is a darker red: {sr} {sg} {sb}");
    let picture = svg(&mut s);
    for id in [group, top, side] {
        let colour = reads(&s, id, "FillForegnd").0;
        assert!(picture.contains(&colour), "the picture has {colour}, the fill of shape {id}: {picture}");
    }
    assert_eq!(look(&mut s, group)["fill"], json!(RED), "the controls show the front's colour");
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one step");
}

/// A theme colour and Use Default on the cube go to the front, and the faces follow.
#[test]
fn the_faces_of_a_cube_follow_a_colour_of_the_theme_too() {
    let Cube { mut s, group, top, side } = cube();
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    for fill in ["theme:accent2", "default"] {
        format(&mut s, group, json!({ "fill": fill }));
        for face in [top, side] {
            let formula = reads(&s, face, "FillForegnd").1.unwrap();
            assert!(formula.contains("!FillForegnd"), "{fill}: the face {face} follows the front: {formula}");
        }
    }
}

/// The line, its weight, the corners, the transparency and the shadow are cells that no face of the cube follows: they are written on all three.
#[test]
fn a_line_a_weight_the_corners_and_a_shadow_reach_the_whole_cube() {
    let Cube { mut s, group, top, side } = cube();
    let answer = format(&mut s, group, json!({ "line": GREEN, "weight": 3, "rounding": 0.125, "fill_transparency": 50 }));
    assert_eq!(answer["formatted"], json!(3), "{answer}");
    run(&mut s, "shape.shadow", json!({ "ids": [group], "preset": "bottom_right" }));
    for id in [group, top, side] {
        assert_eq!(reads(&s, id, "LineColor").0, GREEN, "shape {id}");
        for (cell, want) in [("LineWeight", 3.0 / 72.0), ("Rounding", 0.125), ("FillForegndTrans", 0.5), ("ShdwPattern", 1.0)] {
            assert!((number(&s, id, cell) - want).abs() < 1e-6, "shape {id}: {cell} is {}", number(&s, id, cell));
        }
    }
    let shown = look(&mut s, group);
    assert_eq!((shown["line"].clone(), shown["weight"].clone()), (json!(GREEN), json!(3.0)), "{shown}");
    assert!(shown["shadow"].is_object(), "{shown}");
}

/// The fill cells that the shape's own sheet holds, by name, without the values that a recalculation saves beside an inherited formula.
fn own_fill(s: &Session, id: u32) -> Vec<(String, Option<String>)> {
    let cells = shape(doc(s), id).sheet.cells.iter();
    let held = cells.filter(|(name, cell)| name.as_str().starts_with("Fill") && cell.origin() == diacraft_doc::Origin::Local);
    held.map(|(name, cell)| (name.as_str().to_owned(), cell.formula.text().map(str::to_owned))).collect()
}

/// A Quick Style changes the look of a cube and no fill cell of it: the style numbers are written on the group and its faces, the front follows the theme, and the faces follow the front. Catches
/// `THEMEVAL()` written into the fill, a front that a style does not reach, and faces left with the tints of the colour before.
#[test]
fn a_quick_style_changes_the_look_of_a_cube_and_none_of_its_fill_cells() {
    let Cube { mut s, group, top, side } = cube();
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    let parts = [group, top, side];
    let cells = parts.map(|id| own_fill(&s, id));
    let mut fronts = Vec::new();
    for (row, column) in [(2, 3), (2, 5)] {
        run(&mut s, "shape.quick_style", json!({ "ids": [group], "row": row, "column": column }));
        for (id, was) in parts.iter().zip(&cells) {
            assert_eq!(number(&s, *id, "QuickStyleFillColor"), 99.0 + f64::from(column), "shape {id}");
            assert_eq!(own_fill(&s, *id), *was, "shape {id}: no fill cell is written");
        }
        let front = look(&mut s, group)["fill"].as_str().unwrap().to_owned();
        let [top_look, side_look] = [top, side].map(|id| look(&mut s, id)["fill"].as_str().unwrap().to_owned());
        let sum = |hex: &str| [1, 3, 5].map(|k| u32::from_str_radix(&hex[k..k + 2], 16).unwrap()).iter().sum::<u32>();
        assert!(sum(&side_look) < sum(&front) && sum(&front) < sum(&top_look), "{side_look} is darker than {front}, and {top_look} lighter");
        let picture = svg(&mut s);
        for colour in [&front, &top_look, &side_look] {
            assert!(picture.contains(colour.as_str()), "the picture has {colour}: {picture}");
        }
        fronts.push([front, top_look, side_look]);
        check_session(&s).unwrap();
    }
    assert!(fronts[0].iter().zip(&fronts[1]).all(|(a, b)| a != b), "another style, another look of each: {fronts:?}");
    let again = run(&mut s, "shape.quick_style", json!({ "ids": [group], "row": 2, "column": 5 }));
    assert_eq!(again["formatted"], json!(0), "the same style again is no step: {again}");
}

/// A cube dropped after another was given a Quick Style looks as one dropped before: the style is on the cube that was named and not on the master of both.
#[test]
fn a_quick_style_on_a_cube_leaves_the_cubes_dropped_later_as_they_were() {
    let Cube { mut s, group, .. } = cube();
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    let before = drop_shape(&mut s, "cube", 8.0, 5.0);
    let was = look(&mut s, before)["fill"].clone();
    run(&mut s, "shape.quick_style", json!({ "ids": [group], "row": 2, "column": 3 }));
    let after = drop_shape(&mut s, "cube", 8.0, 2.0);
    assert_ne!(look(&mut s, group)["fill"], was);
    assert_eq!([look(&mut s, before)["fill"].clone(), look(&mut s, after)["fill"].clone()], [was.clone(), was]);
}

/// A cube that was filled by hand and one that was given a Quick Style look the same after a save in each format, their faces with them.
#[test]
fn a_filled_cube_and_a_styled_one_come_back_from_every_file_of_our_own() {
    for name in ["cubes.vsdx", "cubes.odg", "cubes.diacraft"] {
        let Cube { mut s, group, top, side } = cube();
        let styled = drop_shape(&mut s, "cube", 8.0, 5.0);
        run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
        run(&mut s, "shape.format", json!({ "ids": [group], "fill": RED }));
        run(&mut s, "shape.quick_style", json!({ "ids": [styled], "row": 2, "column": 3 }));
        let faces = members(doc(&s), styled);
        let shapes = [group, top, side, styled, faces[0], faces[1]];
        let fills = |s: &mut Session| shapes.map(|id| look(s, id)["fill"].clone());
        let want = fills(&mut s);
        let dir = Dir::new();
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": dir.path(name) }));
        assert_eq!(fills(&mut back), want, "{name}");
    }
}

/// The gallery shows a cube in the styles as `shape.quick_style` makes it.
#[test]
fn a_tile_of_the_gallery_is_what_the_style_makes_of_a_cube() {
    let Cube { mut s, group, .. } = cube();
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    let gallery = run(&mut s, "shape.quick_styles", json!({ "ids": [group] }));
    let tile = gallery["styles"].as_array().unwrap().iter().find(|t| t["row"] == json!(2) && t["column"] == json!(3)).unwrap().clone();
    run(&mut s, "shape.quick_style", json!({ "ids": [group], "row": 2, "column": 3 }));
    assert_eq!(tile["fill"], look(&mut s, group)["fill"], "{tile}");
}

/// A colour that a person gave a cube goes back to the theme's under a Quick Style, as a rectangle's does, and the cube looks as one that was never coloured, its
/// faces with it, whose colour stays the formula of the front's.
#[test]
fn a_quick_style_replaces_the_colour_a_person_gave_a_cube() {
    let Cube { mut s, group, top, side } = cube();
    let plain = drop_shape(&mut s, "cube", 8.0, 5.0);
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    run(&mut s, "shape.format", json!({ "ids": [group], "fill": RED }));
    assert_eq!(look(&mut s, group)["fill"], json!(RED));
    run(&mut s, "shape.quick_style", json!({ "ids": [group, plain], "row": 2, "column": 3 }));
    assert_eq!(reads(&s, group, "FillForegnd").1.as_deref(), Some("THEMEVAL()"), "the colour is the theme's call");
    assert!(own_fill(&s, plain).is_empty(), "a cube that follows the theme has no fill cell written: {:?}", own_fill(&s, plain));
    for face in [top, side] {
        let held = own_fill(&s, face);
        assert!(held.iter().all(|(name, _)| name != "FillForegnd"), "the face {face} keeps its master's formula: {held:?}");
    }
    let others = members(doc(&s), plain);
    for (coloured, never) in [(group, plain), (top, others[0]), (side, others[1])] {
        assert_eq!(look(&mut s, coloured)["fill"], look(&mut s, never)["fill"], "shape {coloured} looks as shape {never}");
    }
    check_session(&s).unwrap();
}

/// A gradient goes to the front as to the faces, which keep the formula of their colour.
#[test]
fn a_gradient_reaches_the_front_of_a_cube() {
    let Cube { mut s, group, top, side } = cube();
    run(&mut s, "shape.gradient", json!({ "ids": [group], "target": "fill", "on": true }));
    for id in [group, top, side] {
        assert_eq!(number(&s, id, "FillGradientEnabled"), 1.0, "shape {id}");
    }
    assert!(reads(&s, top, "FillForegnd").1.unwrap().contains("!FillForegnd"));
}

/// None takes the paint of the whole cube away, and a face named by itself is a shape named: it takes the colour, and its formula goes.
#[test]
fn no_fill_empties_the_whole_cube_and_a_face_named_by_itself_takes_its_own_colour() {
    let Cube { mut s, group, top, side } = cube();
    format(&mut s, top, json!({ "fill": GREEN }));
    assert_eq!(reads(&s, top, "FillForegnd").0, GREEN);
    format(&mut s, group, json!({ "fill": RED }));
    assert_eq!([reads(&s, group, "FillForegnd").0, reads(&s, top, "FillForegnd").0], [RED, RED], "a face that follows no more is written");
    assert!(reads(&s, side, "FillForegnd").1.unwrap().contains("!FillForegnd"));
    format(&mut s, group, json!({ "fill": "none" }));
    for id in [group, top, side] {
        assert_eq!(number(&s, id, "FillPattern"), 0.0, "shape {id}");
    }
    assert_eq!(look(&mut s, group)["fill"], json!("none"));
}

// ---- a part named by itself --------------------------------------------------------------------------------------------------------

/// The fill of a red cube's top is one step, which Undo takes back to the shade; the front and the side stay as they are, and the next fill of the whole cube is worked out for the side again.
#[test]
fn the_fill_of_one_face_is_one_step_and_undo_gives_its_shade_back() {
    let Cube { mut s, group, top, side } = cube();
    format(&mut s, group, json!({ "fill": RED }));
    let red = doc(&s).clone();
    let shades = [top, side].map(|face| reads(&s, face, "FillForegnd"));
    assert!(shades.iter().all(|(value, formula)| value != RED && formula.as_ref().unwrap().starts_with("GUARD(")), "{shades:?}");
    let steps = snapshot(&s).undo_steps;
    assert_eq!(format(&mut s, top, json!({ "fill": GREEN }))["formatted"], json!(1));
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    let filled = [group, top, side].map(|id| reads(&s, id, "FillForegnd").0);
    assert_eq!(filled, [RED.to_owned(), GREEN.to_owned(), shades[1].0.clone()]);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(*doc(&s), red);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(reads(&s, top, "FillForegnd").0, GREEN);
    format(&mut s, group, json!({ "fill": "#4472c4" }));
    let (value, formula) = reads(&s, side, "FillForegnd");
    assert!(value != shades[1].0 && formula.unwrap().contains("!FillForegnd"), "the side follows the new fill: {value}");
    check_session(&s).unwrap();
}

/// Both faces of a cube and the tails of each ribbon take a fill of their own when they are dropped and when the drawing is opened again, and a file keeps it.
#[test]
fn a_part_of_an_opened_cube_or_ribbon_takes_a_fill_of_its_own_too() {
    let masters = [
        ("cube", 2),
        ("decorative.ribbon", 1),
        ("decorative.down-ribbon", 1),
        ("decorative.curved-up-ribbon", 1),
        ("decorative.curved-down-ribbon", 1),
    ];
    let shaded = |s: &Session, group: u32| -> Vec<u32> {
        let is_shade = |id: &u32| reads(s, *id, "FillForegnd").1.is_some_and(|formula| formula.starts_with("GUARD("));
        members(doc(s), group).into_iter().filter(is_shade).collect()
    };
    for name in ["parts.vsdx", "parts.odg", "parts.diacraft"] {
        let mut s = blank_session();
        // Of each master one that is filled before the save, and one that is filled once the drawing is opened.
        let groups = masters.map(|(master, _)| [2.0, 6.0].map(|x| drop_shape(&mut s, master, x, 5.0)));
        let parts = groups.map(|pair| pair.map(|group| shaded(&s, group)));
        for ((master, count), pair) in masters.iter().zip(&parts) {
            assert_eq!([pair[0].len(), pair[1].len()], [*count; 2], "{master}: its shaded parts");
        }
        for part in parts.iter().flat_map(|pair| &pair[0]) {
            format(&mut s, *part, json!({ "fill": GREEN }));
        }
        let mut opened = saved_and_opened(&mut s, name);
        assert_eq!(groups.map(|pair| shaded(&opened, pair[1])), parts.clone().map(|[_, second]| second), "{name}: the shades of the opened drawing");
        for part in parts.iter().flat_map(|pair| &pair[1]) {
            format(&mut opened, *part, json!({ "fill": RED }));
        }
        let back = saved_and_opened(&mut opened, name);
        for ((master, _), pair) in masters.iter().zip(&parts) {
            for (part, want) in pair[0].iter().map(|part| (part, GREEN)).chain(pair[1].iter().map(|part| (part, RED))) {
                assert_eq!(reads(&back, *part, "FillForegnd").0, want, "{name}: {master}, part {part}");
            }
        }
        check_session(&back).unwrap();
    }
}

fn saved_and_opened(s: &mut Session, name: &str) -> Session {
    let dir = Dir::new();
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": dir.path(name) }));
    back
}

/// A face named by itself takes a Quick Style, which its tile in the gallery shows, and the front and the side stay as they are. A theme leaves the colour that a person gave a face.
#[test]
fn a_face_named_by_itself_takes_a_quick_style_and_keeps_its_own_colour_under_a_theme() {
    let Cube { mut s, group, top, side } = cube();
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    let others = [group, side].map(|id| look(&mut s, id)["fill"].clone());
    let gallery = run(&mut s, "shape.quick_styles", json!({ "ids": [top] }));
    let tile = gallery["styles"].as_array().unwrap().iter().find(|t| t["row"] == json!(2) && t["column"] == json!(3)).unwrap().clone();
    run(&mut s, "shape.quick_style", json!({ "ids": [top], "row": 2, "column": 3 }));
    assert_eq!(tile["fill"], look(&mut s, top)["fill"], "{tile}");
    assert_eq!(reads(&s, top, "FillForegnd").1.as_deref(), Some("THEMEVAL()"));
    assert_eq!([group, side].map(|id| look(&mut s, id)["fill"].clone()), others);
    format(&mut s, top, json!({ "fill": GREEN }));
    run(&mut s, "theme.apply", json!({ "theme": "fernwood" }));
    assert_eq!(look(&mut s, top)["fill"], json!(GREEN));
    let themed = [group, side].map(|id| look(&mut s, id)["fill"].clone());
    assert!(themed.iter().zip(&others).all(|(now, was)| now != was), "the front and the side take the next theme: {themed:?}");
    check_session(&s).unwrap();
}

/// The refusal of a fill for `id`, which leaves the drawing as it is and says that the shape's own rule sets the colour.
fn refuses_a_fill(s: &mut Session, id: u32, what: &str) {
    let before = snapshot(s);
    let refused = s.execute("shape.format", &json!({ "ids": [id], "fill": GREEN })).unwrap_err().to_string();
    let words = "the shape's own rule sets this color, and a format cannot change it: `FillForegnd` is protected by GUARD";
    assert!(refused.contains(words), "{what}: {refused}");
    assert_eq!(snapshot(s), before, "{what}: a refusal writes nothing");
}

/// A guard that is no shade of a built-in figure keeps its cell from a format, in words that name it: a face whose guard a person wrote, a face of a master of another
/// program, a shape with a guarded weight.
#[test]
fn any_other_guard_refuses_a_format_and_says_that_the_shapes_own_rule_sets_the_cell() {
    let Cube { mut s, top, .. } = cube();
    run(&mut s, "sheet.set_cell", json!({ "id": top, "page": 1, "cell": "FillForegnd", "formula": "GUARD(RGB(1,2,3))", "force": true }));
    refuses_a_fill(&mut s, top, "a guard that a person wrote");

    let Cube { mut s, top, .. } = cube();
    s.edit("test: a master of another program", |d: &mut Document| {
        let master = std::sync::Arc::make_mut(d.masters.get_mut(0).unwrap());
        let theirs = |name: &str, value: &str| if name == "BaseID" { "{0C0C0C0C-9999-AAAA-BBBB-CCCCCCCCCCCC}".to_owned() } else { value.to_owned() };
        let pairs: Vec<(String, String)> = master.raw.iter().map(|(name, value)| (name.to_owned(), theirs(name, value))).collect();
        master.raw = diacraft_doc::RawAttrs::from_pairs(pairs);
        Ok(())
    })
    .unwrap();
    refuses_a_fill(&mut s, top, "a master of another program");

    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 4.0, 5.0);
    run(&mut s, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": "LineWeight", "formula": "GUARD(0.02)" }));
    let refused = s.execute("shape.format", &json!({ "ids": [id], "weight": 3 })).unwrap_err().to_string();
    assert!(refused.contains("the shape's own rule sets `LineWeight`, and a format cannot change it: the cell is protected by GUARD"), "{refused}");
}

/// A cube in a group that a person made is reached through that group, whose own cells stay as they are; and the same with both named.
#[test]
fn a_cube_inside_a_group_is_coloured_through_it() {
    let Cube { mut s, group, top, side } = cube();
    let beside = drop_shape(&mut s, "rectangle", 8.0, 5.0);
    let outer = id_of(&run(&mut s, "shape.group", json!({ "ids": [group, beside] })));
    let sheet = shape(doc(&s), outer).sheet.clone();
    format(&mut s, outer, json!({ "fill": RED }));
    assert_eq!([reads(&s, group, "FillForegnd").0, reads(&s, beside, "FillForegnd").0], [RED, RED]);
    for face in [top, side] {
        assert!(reads(&s, face, "FillForegnd").1.unwrap().contains("!FillForegnd"), "the face {face} follows");
    }
    assert_eq!(shape(doc(&s), outer).sheet, sheet, "a group that draws nothing of its own keeps its cells");
    assert_eq!(look(&mut s, outer)["fill"], json!(RED));
}

/// A figure that is hidden (`DisplayMode` 0) is not formatted, and the group answers with its first member, as a group that draws nothing. The faces keep the shades that are guarded on them, and
/// take the line, which is not.
#[test]
fn a_hidden_figure_is_not_formatted() {
    let Cube { mut s, group, top, side } = cube();
    run(&mut s, "sheet.set_cell", json!({ "id": group, "page": 1, "cell": "DisplayMode", "formula": "0" }));
    let was = [group, top, side].map(|id| reads(&s, id, "FillForegnd"));
    let line = reads(&s, group, "LineColor");
    format(&mut s, group, json!({ "fill": RED, "line": GREEN }));
    assert_eq!([group, top, side].map(|id| reads(&s, id, "FillForegnd")), was, "the hidden front keeps its fill, and the faces their shades of it");
    assert_eq!(reads(&s, group, "LineColor"), line, "the hidden front keeps its line");
    assert_eq!([top, side].map(|id| reads(&s, id, "LineColor").0), [GREEN, GREEN], "the faces that show take the line");
    assert_eq!(look(&mut s, group)["fill"], look(&mut s, top)["fill"]);
}

/// The sketch of a group is its members' alone, and is shown so, and so are the words of a group that has none of its own.
#[test]
fn the_sketch_and_the_words_of_a_cube_are_still_its_members() {
    let Cube { mut s, group, top, side } = cube();
    let answer = run(&mut s, "shape.sketch", json!({ "ids": [group], "on": true }));
    assert_eq!(answer["changed"], json!([top, side]), "{answer}");
    assert!(look(&mut s, group)["sketch"].is_object(), "the group shows its first member's sketch");
    run(&mut s, "text.format", json!({ "ids": [group], "bold": true }));
    assert_eq!(look(&mut s, group)["bold"], json!(true), "and the words the command wrote");
}

// ---- locks and layers ------------------------------------------------------------------------------------------------------------

/// A nested cube with `LockFromGroupFormat` is passed over with its faces, and one on a locked layer refuses the format of the group round it, though its faces are on no layer.
#[test]
fn the_locks_hold_for_the_figure_of_a_group_inside_a_group() {
    let Cube { mut s, group, top, .. } = cube();
    let beside = drop_shape(&mut s, "rectangle", 8.0, 5.0);
    let outer = id_of(&run(&mut s, "shape.group", json!({ "ids": [group, beside] })));
    let was = [reads(&s, group, "FillForegnd"), reads(&s, top, "FillForegnd")];
    run(&mut s, "sheet.set_cell", json!({ "id": group, "page": 1, "cell": "LockFromGroupFormat", "formula": "1" }));
    format(&mut s, outer, json!({ "fill": RED }));
    assert_eq!([reads(&s, group, "FillForegnd"), reads(&s, top, "FillForegnd")], was, "the locked cube is left");
    assert_eq!(reads(&s, beside, "FillForegnd").0, RED);

    let Cube { mut s, group, .. } = cube();
    let beside = drop_shape(&mut s, "rectangle", 8.0, 5.0);
    let outer = id_of(&run(&mut s, "shape.group", json!({ "ids": [group, beside] })));
    run(&mut s, "layer.add", json!({ "name": "Frozen" }));
    let layer = shape_layer_index(&s);
    run(&mut s, "sheet.set_cell", json!({ "id": group, "page": 1, "cell": "LayerMember", "formula": format!("\"{layer}\"") }));
    run(&mut s, "layer.set", json!({ "layer": "Frozen", "lock": true }));
    let before = snapshot(&s);
    let words = s.execute("shape.format", &json!({ "ids": [outer], "fill": RED })).unwrap_err().to_string();
    assert!(words.contains("Frozen") && words.contains("locked"), "{words}");
    assert_eq!(snapshot(&s).document, before.document);
}

/// The `IX` of the layer named Frozen of the first page.
fn shape_layer_index(s: &Session) -> u32 {
    let page = doc(s).first_foreground_page().unwrap();
    let layers = page.sheet.sections.iter().find(|section| section.name.as_str() == "Layer").unwrap();
    let named = |row: &diacraft_doc::Row| row.cells.get("Name").and_then(|c| c.value.as_ref()).is_some_and(|v| v.text() == "Frozen");
    layers.rows.iter().find(|row| named(row)).and_then(|row| row.ix).unwrap()
}

// ---- a draw.io container ---------------------------------------------------------------------------------------------------------

/// The cells of a page: a blue container `g` of 300 by 200 px that holds a white box `c`.
fn container() -> String {
    let child = "<mxCell id=\"c\" value=\"\" style=\"fillColor=#ffffff;\" vertex=\"1\" parent=\"g\"><mxGeometry x=\"120\" y=\"80\" width=\"60\" height=\"40\" as=\"geometry\"/></mxCell>";
    format!("{}{child}", lab("g", "container=1;fillColor=#dae8fc;", "", 100.0, 100.0, 300.0, 200.0))
}

/// A draw.io box that holds a shape takes a fill with the shape, the controls show the box's, and a save writes both. The shape with `LockFromGroupFormat` keeps its fill, and the box takes it.
#[test]
fn a_draw_io_box_with_a_shape_in_it_takes_a_fill() {
    for locked in [false, true] {
        let (mut s, _dir, _) = opened_drawio("box.drawio", &file_of(&container()));
        let page = doc(&s).first_foreground_page().unwrap();
        let group = page.shapes.iter().next().unwrap().id;
        let child = members(doc(&s), group)[0];
        assert_eq!(look(&mut s, group)["fill"], json!("#dae8fc"), "the controls show the box and not the shape in it");
        if locked {
            run(&mut s, "sheet.set_cell", json!({ "id": child, "cell": "LockFromGroupFormat", "formula": "1" }));
        }
        format(&mut s, group, json!({ "fill": RED }));
        let kept = if locked { "#ffffff" } else { RED };
        assert_eq!([reads(&s, group, "FillForegnd").0.as_str(), reads(&s, child, "FillForegnd").0.as_str()], [RED, kept], "locked {locked}");
        assert_eq!(look(&mut s, group)["fill"], json!(RED));
        let xml = saved_drawio(doc(&s));
        let written = key_of(&xml, &format!("s{group}"), "fillColor").map(|colour| colour.to_ascii_lowercase());
        assert_eq!(written.as_deref(), Some(RED), "{xml}");
        check_session(&s).unwrap();
    }
}

// ---- a group with no figure ------------------------------------------------------------------------------------------------------

/// A group that a person made of two rectangles draws nothing of its own: its own cells stay as they were, and it answers with its first member.
#[test]
fn a_plain_group_is_formatted_through_its_members_alone() {
    let mut s = blank_session();
    let (a, b) = (drop_shape(&mut s, "rectangle", 2.0, 4.0), drop_shape(&mut s, "rectangle", 6.0, 4.0));
    let group = id_of(&run(&mut s, "shape.group", json!({ "ids": [a, b] })));
    let sheet = shape(doc(&s), group).sheet.clone();
    let answer = format(&mut s, group, json!({ "fill": RED, "line": GREEN, "weight": 2, "rounding": 0.1 }));
    assert_eq!(answer["formatted"], json!(2), "{answer}");
    run(&mut s, "shape.shadow", json!({ "ids": [group], "preset": "bottom_right" }));
    assert_eq!(shape(doc(&s), group).sheet, sheet, "the group's own cells");
    assert_eq!([reads(&s, a, "FillForegnd").0, reads(&s, b, "FillForegnd").0], [RED, RED]);
    assert_eq!(look(&mut s, group)["fill"], json!(RED));
}

/// A plain group of two rectangles at `x`, its `ID` and its members.
fn tidepool_group(s: &mut Session, x: f64) -> (u32, Vec<u32>) {
    let (a, b) = (drop_shape(s, "rectangle", x, 4.0), drop_shape(s, "rectangle", x + 2.0, 4.0));
    let group = id_of(&run(s, "shape.group", json!({ "ids": [a, b] })));
    let member_ids = members(doc(s), group);
    (group, member_ids)
}

#[test]
fn a_quick_style_puts_a_plain_groups_glow_back_on_the_theme() {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    let (group, member_ids) = tidepool_group(&mut s, 2.0);
    let links = shape(doc(&s), group).sheet.links;
    run(&mut s, "shape.glow", json!({ "ids": [group], "size": 8, "colour": RED }));
    let before = snapshot(&s);
    let answer = run(&mut s, "shape.quick_style", json!({ "ids": [group], "row": 4, "column": 3 }));
    assert_eq!(answer["formatted"], json!(member_ids.len() + 1), "{answer}");
    assert_eq!(own(&s, group, "GlowSize").and_then(|(formula, _)| formula), Some("THEMEVAL()".to_owned()));
    assert_eq!(reads(&s, group, "GlowSize").1.as_deref(), Some("THEMEVAL()"));
    assert!(look(&mut s, group)["glow"].is_null(), "the style takes the glow away");
    assert_eq!(shape(doc(&s), group).sheet.links, links, "the group follows no style of its own");
    for cell in ["QuickStyleEffectsMatrix", "QuickStyleLineMatrix", "QuickStyleFillMatrix", "LineColor", "FillForegnd", "ShdwPattern"] {
        assert!(shape(doc(&s), group).sheet.cell(cell).is_none(), "the group has no {cell} of its own");
    }
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo gives the glow back");
    assert_eq!(look(&mut s, group)["glow"]["size"], json!(8.0));
}

#[test]
fn a_quick_style_on_a_glowing_plain_group_writes_its_members_as_it_does_a_plain_one() {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    let (glowing, glowing_members) = tidepool_group(&mut s, 2.0);
    let (plain, plain_members) = tidepool_group(&mut s, 5.0);
    run(&mut s, "shape.glow", json!({ "ids": [glowing], "size": 8, "colour": RED }));
    run(&mut s, "shape.quick_style", json!({ "ids": [glowing, plain], "row": 4, "column": 3 }));
    for (glowing_member, plain_member) in glowing_members.iter().zip(&plain_members) {
        for cell in ["GlowColor", "GlowColorTrans", "GlowSize"] {
            assert_eq!(own(&s, *glowing_member, cell), own(&s, *plain_member, cell), "member {glowing_member} against {plain_member} in {cell}");
        }
    }
    check_session(&s).unwrap();
}

#[test]
fn a_quick_style_takes_the_glow_of_each_plain_group_on_the_way() {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    let (inner, inner_members) = tidepool_group(&mut s, 2.0);
    let beside = drop_shape(&mut s, "rectangle", 8.0, 4.0);
    let outer = id_of(&run(&mut s, "shape.group", json!({ "ids": [inner, beside] })));
    run(&mut s, "shape.glow", json!({ "ids": [inner], "size": 4, "colour": GREEN }));
    run(&mut s, "shape.glow", json!({ "ids": [outer], "size": 8, "colour": RED }));
    let before = snapshot(&s);
    let answer = run(&mut s, "shape.quick_style", json!({ "ids": [outer], "row": 4, "column": 3 }));
    assert_eq!(answer["formatted"], json!(inner_members.len() + 3), "{answer}");
    for id in [inner, outer] {
        assert_eq!(own(&s, id, "GlowSize").and_then(|(formula, _)| formula), Some("THEMEVAL()".to_owned()), "group {id}");
        assert!(look(&mut s, id)["glow"].is_null(), "group {id}");
    }
    check_session(&s).unwrap();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document, "one undo takes both glows back");
}

#[test]
fn a_quick_style_leaves_a_plain_group_with_no_effect_as_it_was_and_counts_only_its_members() {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    let (group, member_ids) = tidepool_group(&mut s, 2.0);
    let sheet = shape(doc(&s), group).sheet.clone();
    let answer = run(&mut s, "shape.quick_style", json!({ "ids": [group], "row": 4, "column": 3 }));
    assert_eq!(answer["formatted"], json!(member_ids.len()), "{answer}");
    assert_eq!(shape(doc(&s), group).sheet, sheet, "the group's own sheet is unchanged");
    check_session(&s).unwrap();
}

#[test]
fn a_fill_on_a_plain_group_leaves_its_glow() {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    let (group, member_ids) = tidepool_group(&mut s, 2.0);
    run(&mut s, "shape.glow", json!({ "ids": [group], "size": 8, "colour": RED }));
    let glow = own(&s, group, "GlowSize");
    let answer = format(&mut s, group, json!({ "fill": GREEN }));
    assert_eq!(answer["formatted"], json!(member_ids.len()), "{answer}");
    assert_eq!(own(&s, group, "GlowSize"), glow, "the glow of the group is left");
    assert_eq!(look(&mut s, group)["glow"]["size"], json!(8.0));
    check_session(&s).unwrap();
}
