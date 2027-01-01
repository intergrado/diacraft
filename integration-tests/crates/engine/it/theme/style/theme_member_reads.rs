//! A theme reaches a group that draws nothing itself for what its members read of it (`docs/commands/themes.md`): a member of an electrical symbol has its group's line colour, and the
//! group takes the theme's. A group is reached family by family, line, fill and words, and for a family that no member reads it is left alone.

mod catalogue;

use std::sync::Arc;

use diacraft_doc::{Document, Links, Owner, Shape, ShapeList, ShapeRef};
use diacraft_engine::Session;
use diacraft_engine::theme::{follow_work, reset_follow_work, theme_style_id};
use serde_json::{Value as Json, json};

use super::super::stacked_rounding::{ROUNDED, found_number};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

const RED: &str = "#ff0000";
const BLACK: &str = "#000000";
const WHITE: &str = "#ffffff";

/// An electrical symbol whose members read the line of their group, and one that is a shape alone.
const SYMBOL: &str = "ee-analog-digital-logic.operational-amplifier-2";

/// The three families of a shape's style: what the controls call one cell of each, and the cell.
const FAMILIES: [(&str, &str); 3] = [("line", "LineColor"), ("fill", "FillForegnd"), ("color", "Char.Color")];

/// A group of two rectangles that a person made, and a rectangle beside it.
struct Page {
    s: Session,
    group: u32,
    members: [u32; 2],
    plain: u32,
}

/// The page, with the formula that reads the group's `cells` in the same cells of its first member.
fn page(cells: &[&str]) -> Page {
    let mut s = blank_session();
    let [one, other, plain] = [2.0, 4.0, 7.0].map(|x| drop_shape(&mut s, "rectangle", x, 5.0));
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [one, other]})));
    for cell in cells {
        run(&mut s, "sheet.set_cell", json!({"id": one, "page": 1, "cell": cell, "formula": format!("Sheet.{group}!{cell}")}));
    }
    Page { s, group, members: [one, other], plain }
}

fn at(d: &Document, id: u32) -> ShapeRef {
    d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id} on the page"))
}

fn shape(s: &Session, id: u32) -> &Shape {
    doc(s).shape(&at(doc(s), id)).unwrap()
}

/// What the controls show of a shape, which is what a picture draws.
fn look(s: &mut Session, id: u32) -> Json {
    run(s, "shape.formatting", json!({"ids": [id], "page": 1}))["shapes"][0].clone()
}

fn shown(s: &mut Session, id: u32, key: &str) -> Json {
    look(s, id)[key].clone()
}

fn apply(s: &mut Session, theme: &str) {
    run(s, "theme.apply", json!({ "theme": theme }));
}

/// For the line, the fill and the words, whether `links` name the `Theme` style.
fn themed(s: &Session, links: Links) -> [bool; 3] {
    let theme = theme_style_id(doc(s));
    [links.line, links.fill, links.text].map(|link| link.is_some() && link == theme)
}

/// The links of the first shape of the master that an instance stands for.
fn masters_links(s: &Session, id: u32) -> Links {
    let master = doc(s).master(shape(s, id).master.expect("an instance")).unwrap();
    master.shapes.iter().next().unwrap().sheet.links
}

/// The first member of an instance.
fn first_member(s: &Session, id: u32) -> u32 {
    shape(s, id).children.iter().find(|member| !member.del).expect("a member").id
}

/// The members of an instance, to any depth.
fn members(s: &Session, id: u32) -> Vec<u32> {
    let mut found = Vec::new();
    let mut work = vec![shape(s, id)];
    while let Some(group) = work.pop() {
        for member in group.children.iter().filter(|member| !member.del) {
            found.push(member.id);
            work.push(member);
        }
    }
    found
}

// ---- family by family ------------------------------------------------------------------------------------------------------------

/// The member shows the theme's line, fill or words as the rectangle beside the group does, and the group takes the style for that family alone. Catches a group that a theme passes over, which leaves
/// the member with the root style's black or white, and one that takes the style for what nobody reads.
#[test]
fn a_member_that_reads_one_cell_of_its_group_shows_the_theme_there_and_the_group_takes_no_other_family() {
    for (family, (key, cell)) in FAMILIES.into_iter().enumerate() {
        let mut p = page(&[cell]);
        let own = shape(&p.s, p.group).sheet.links;
        let before = shown(&mut p.s, p.members[0], key);
        apply(&mut p.s, "tidepool");
        let after = shown(&mut p.s, p.members[0], key);
        assert_eq!(after, shown(&mut p.s, p.plain, key), "{cell}: the member beside a rectangle");
        assert_ne!(after, before, "{cell}: the theme's colour is another one than that of no theme");
        let links = shape(&p.s, p.group).sheet.links;
        assert_eq!(themed(&p.s, links), std::array::from_fn(|at| at == family), "{cell}: the families of the group");
        for (at, (now, was)) in [(links.line, own.line), (links.fill, own.fill), (links.text, own.text)].into_iter().enumerate() {
            assert!(at == family || now == was, "{cell}: a family that no member reads keeps its link");
        }
        assert_eq!(check_session(&p.s), Ok(()));
    }
}

/// The effects go with the fill, as they do for a shape: the shadow of a member that reads its group's is the theme's.
#[test]
fn a_member_that_reads_the_shadow_of_its_group_has_the_shadow_of_a_shape_in_every_variant() {
    let mut p = page(&["ShdwPattern", "ShdwForegnd"]);
    let mut shadows = 0;
    for theme in ["tidepool", "fernwood", "cinderglow", "inkstone", "plumline"] {
        for variant in 0..4 {
            run(&mut p.s, "theme.apply", json!({"theme": theme, "variant": variant}));
            let [member, plain] = [p.members[0], p.plain].map(|id| shown(&mut p.s, id, "shadow"));
            assert_eq!(member, plain, "{theme}, variant {variant}");
            shadows += usize::from(!plain.is_null());
        }
    }
    assert!(shadows > 0, "a variant of some theme casts a shadow");
    assert_eq!(themed(&p.s, shape(&p.s, p.group).sheet.links), [false, true, false], "the effects are cells of the fill's family");
}

/// The ink of an eye is its group's line colour in the member's fill: the group is reached for the family that is read, not for the one that reads it.
#[test]
fn a_member_filled_with_the_line_colour_of_its_group_has_the_line_colour_of_the_theme() {
    let mut p = page(&[]);
    run(&mut p.s, "sheet.set_cell", json!({"id": p.members[0], "page": 1, "cell": "FillForegnd", "formula": format!("Sheet.{}!LineColor", p.group)}));
    apply(&mut p.s, "fernwood");
    assert_eq!(shown(&mut p.s, p.members[0], "fill"), shown(&mut p.s, p.plain, "line"));
    assert_eq!(themed(&p.s, shape(&p.s, p.group).sheet.links), [true, false, false]);
}

/// A group that no member reads stays as it was, cell for cell, and so does one of which a member reads what no theme gives, as its width.
#[test]
fn a_group_that_no_member_reads_stays_cell_for_cell() {
    let mut p = page(&[]);
    let sheet = shape(&p.s, p.group).sheet.clone();
    apply(&mut p.s, "tidepool");
    assert_eq!(shape(&p.s, p.group).sheet, sheet, "no member reads it");
    let mut p = page(&[]);
    run(&mut p.s, "sheet.set_cell", json!({"id": p.members[0], "page": 1, "cell": "Width", "formula": format!("Sheet.{}!Width*0.25", p.group)}));
    let links = shape(&p.s, p.group).sheet.links;
    apply(&mut p.s, "tidepool");
    assert_eq!(shape(&p.s, p.group).sheet.links, links, "a member reads its width");
}

/// A group that is linked for a part of its look says by its own cells that it reads its page's theme, as the style says for a shape: in the drawing, in its master and in a `.vsdx`. One that no member
/// reads says nothing.
#[test]
fn a_group_that_is_linked_for_a_part_reads_the_theme_of_its_page_by_numbers_of_its_own() {
    const NUMBERS: [&str; 7] = [
        "ThemeIndex",
        "ColorSchemeIndex",
        "EffectSchemeIndex",
        "ConnectorSchemeIndex",
        "FontSchemeIndex",
        "VariationColorIndex",
        "VariationStyleIndex",
    ];
    let held = |shape: &Shape| NUMBERS.map(|name| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()));
    for (_, cell) in FAMILIES {
        let mut p = page(&[cell]);
        apply(&mut p.s, "tidepool");
        assert_eq!(held(shape(&p.s, p.group)), [Some(65_534.0); 7], "{cell}");
    }
    let dir = Dir::new();
    let path = dir.path("numbers.vsdx");
    let mut p = page(&[]);
    let symbol = drop_shape(&mut p.s, SYMBOL, 9.0, 2.0);
    apply(&mut p.s, "tidepool");
    assert_eq!(held(shape(&p.s, p.group)), [None; 7], "a group that no member reads");
    run(&mut p.s, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    for s in [&p.s, &back] {
        assert_eq!(held(shape(s, symbol)), [None; 7], "the instance reads its master's");
        let master = doc(s).master(shape(s, symbol).master.unwrap()).unwrap();
        assert_eq!(held(master.shapes.iter().next().unwrap()), [Some(65_534.0); 7]);
    }
}

/// A corner that a person gave the group stays, for a member that reads it too.
#[test]
fn a_member_that_reads_the_corners_of_its_group_keeps_those_that_a_person_gave_it() {
    for theme in ROUNDED {
        let mut p = page(&["LineColor", "Rounding"]);
        run(&mut p.s, "sheet.set_cell", json!({"id": p.group, "page": 1, "cell": "Rounding", "formula": "0.25 in"}));
        apply(&mut p.s, theme);
        for id in [p.members[0], p.group] {
            assert_eq!(found_number(doc(&p.s), id, "Rounding"), Some(0.25), "{theme}: shape {id}");
        }
    }
}

/// A cube in a symbol's group follows the theme for its own front after the group has the numbers of the page, which a structure that asks the theme for itself holds too.
#[test]
fn a_cube_in_a_group_that_is_linked_for_a_part_takes_every_theme() {
    let mut p = page(&["LineColor"]);
    let cube = drop_shape(&mut p.s, "cube", 2.0, 2.0);
    let outer = id_of(&run(&mut p.s, "shape.group", json!({"ids": [p.group, cube]})));
    run(&mut p.s, "sheet.set_cell", json!({"id": p.group, "page": 1, "cell": "LineColor", "formula": format!("Sheet.{outer}!LineColor")}));
    for theme in ["tidepool", "fernwood"] {
        apply(&mut p.s, theme);
        assert_eq!(shown(&mut p.s, cube, "fill"), shown(&mut p.s, p.plain, "fill"), "{theme}: the front of the cube");
        assert_eq!(shown(&mut p.s, p.members[0], "line"), shown(&mut p.s, p.plain, "line"), "{theme}: the member");
    }
}

/// A group in a group, whose line reads the outer one's: the member at the bottom shows the theme through both.
#[test]
fn a_member_reads_the_line_of_the_outer_group_through_the_inner_one() {
    let mut p = page(&["LineColor"]);
    let far = drop_shape(&mut p.s, "ellipse", 2.0, 2.0);
    let outer = id_of(&run(&mut p.s, "shape.group", json!({"ids": [p.group, far]})));
    run(&mut p.s, "sheet.set_cell", json!({"id": p.group, "page": 1, "cell": "LineColor", "formula": format!("Sheet.{outer}!LineColor")}));
    apply(&mut p.s, "plumline");
    assert_eq!(shown(&mut p.s, p.members[0], "line"), shown(&mut p.s, p.plain, "line"));
    assert_eq!(themed(&p.s, shape(&p.s, outer).sheet.links), [true, false, false]);
}

// ---- a built-in symbol -----------------------------------------------------------------------------------------------------------

/// The lines of every member of a symbol are the theme's under each theme, each in one step, and undo gives the page back.
#[test]
fn each_theme_colours_the_lines_of_a_symbol_in_one_step() {
    let mut s = blank_session();
    let [symbol, plain] = [(SYMBOL, 3.0), ("rectangle", 7.0)].map(|(master, x)| drop_shape(&mut s, master, x, 5.0));
    let before = snapshot(&s);
    let member = first_member(&s, symbol);
    let black = shown(&mut s, member, "line");
    assert_eq!(black, json!(BLACK));
    for (step, theme) in ["tidepool", "fernwood", "cinderglow", "inkstone", "plumline"].into_iter().enumerate() {
        apply(&mut s, theme);
        assert_eq!(snapshot(&s).undo_steps, before.undo_steps + step + 1, "{theme}: one step");
        let line = shown(&mut s, member, "line");
        assert_eq!(line, shown(&mut s, plain, "line"), "{theme}: a member beside a rectangle");
        assert_ne!(line, black, "{theme}");
    }
    assert_eq!(themed(&s, shape(&s, symbol).sheet.links), [false; 3], "the instance holds no link of its own");
    assert!(themed(&s, masters_links(&s, symbol))[0], "its master holds it");
    assert_eq!(check_session(&s), Ok(()));
    for _ in 0..5 {
        run(&mut s, "edit.undo", json!({}));
    }
    assert_eq!(snapshot(&s).document, before.document, "undo gives the page back");
}

/// A drawing of several layers is on the members of its group alone. They have the line and the fill of the theme through it.
#[test]
fn a_drawing_of_several_layers_has_the_line_and_the_fill_of_the_theme() {
    for master in ["landmark-shapes.motel", "office-furniture.sofa", "vehicles.minivan", "computers-3d.pc"] {
        let mut s = blank_session();
        let [drawing, plain] = [(master, 3.0), ("rectangle", 8.0)].map(|(master, x)| drop_shape(&mut s, master, x, 5.0));
        let layers = members(&s, drawing);
        apply(&mut s, "tidepool");
        let theirs = [shown(&mut s, plain, "line"), shown(&mut s, plain, "fill")];
        let has = |s: &mut Session, key: &str, color: &Json| layers.iter().any(|id| shown(s, *id, key) == *color);
        assert!(has(&mut s, "line", &theirs[0]), "{master}: no layer has the line {}", theirs[0]);
        assert!(has(&mut s, "fill", &theirs[1]), "{master}: no layer has the fill {}", theirs[1]);
        assert!(!has(&mut s, "line", &json!(BLACK)), "{master}: a layer has a black line");
    }
}

/// A raised block has its edges in shades of its group's fill. They stay shades of it in a variant of gradients too, where a front that has the group's very fill has the gradient of a shape.
#[test]
fn the_edges_of_a_raised_block_stay_shades_of_its_front_in_every_variant() {
    let mut gradients = 0;
    for theme in ["tidepool", "fernwood", "cinderglow", "inkstone", "plumline"] {
        for variant in 0..4 {
            let mut s = blank_session();
            let [block, plain] = [("blocks.3d-box", 3.0), ("rectangle", 7.0)].map(|(master, x)| drop_shape(&mut s, master, x, 5.0));
            run(&mut s, "theme.apply", json!({"theme": theme, "variant": variant}));
            let of_a_shape = shown(&mut s, plain, "gradient");
            gradients += usize::from(!of_a_shape.is_null());
            let (mut fronts, mut edges) = (0, 0);
            for id in members(&s, block) {
                let theirs = shape(&s, id).master_shape.unwrap();
                let master = doc(&s).master(shape(&s, block).master.unwrap()).unwrap();
                let fill = master
                    .shapes
                    .iter()
                    .next()
                    .unwrap()
                    .children
                    .iter()
                    .find(|held| held.id == theirs)
                    .and_then(|held| held.sheet.cell("FillForegnd"));
                let Some(formula) = fill.and_then(|cell| cell.formula.text()).map(str::to_owned) else { continue };
                let gradient = shown(&mut s, id, "gradient");
                if formula == "Sheet.5!FillForegnd" {
                    assert_eq!(gradient, of_a_shape, "{theme}, variant {variant}: the front {id}");
                    fronts += 1;
                } else if formula.contains("Sheet.5!FillForegnd") {
                    assert!(gradient.is_null(), "{theme}, variant {variant}: the edge {id}, {formula}, has the gradient {gradient}");
                    edges += 1;
                }
            }
            assert!(edges > 0, "{fronts} fronts and {edges} edges");
        }
    }
    assert!(gradients > 0, "a variant of some theme fills by gradients");
}

/// A sign or a map mark looks the same under every theme, though its members read the cells of their group, and so do the strips of a car park, whose lines and fill are their own.
#[test]
fn a_sign_and_a_marking_that_keep_their_look_keep_it() {
    let marks = ["symbols.zone", "road-shapes.roundabout", "directional-map-3d.car-1", "metro-shapes.station", "parking-roads.parking-strip-1"];
    let mut s = blank_session();
    let all: Vec<u32> = (0_u8..).zip(marks).map(|(k, master)| drop_shape(&mut s, master, 1.0 + 1.8 * f64::from(k), 5.0)).collect();
    let ids: Vec<u32> = all.iter().flat_map(|id| std::iter::once(*id).chain(members(&s, *id))).collect();
    let looks = |s: &mut Session| -> Vec<[Json; 2]> { ids.iter().map(|id| ["line", "fill"].map(|key| shown(s, *id, key))).collect() };
    let before = looks(&mut s);
    for theme in ["tidepool", "fernwood", "cinderglow", "inkstone", "plumline"] {
        for variant in 0..4 {
            run(&mut s, "theme.apply", json!({"theme": theme, "variant": variant}));
            assert_eq!(looks(&mut s), before, "{theme}, variant {variant}");
        }
    }
}

/// Dropped on a page with a theme it looks as one that was there before, and with Apply Theme to New Shapes off it stays black until the next theme.
#[test]
fn a_symbol_dropped_on_a_themed_page_takes_the_theme_and_one_that_is_to_take_none_waits() {
    let mut s = blank_session();
    let first = drop_shape(&mut s, SYMBOL, 2.0, 5.0);
    apply(&mut s, "plumline");
    let next = drop_shape(&mut s, SYMBOL, 5.0, 5.0);
    run(&mut s, "theme.apply_to_new_shapes", json!({"on": false}));
    let waits = drop_shape(&mut s, SYMBOL, 8.0, 5.0);
    let lines = |s: &mut Session| {
        [first, next, waits].map(|id| {
            let member = first_member(s, id);
            shown(s, member, "line")
        })
    };
    let [one, two, three] = lines(&mut s);
    assert_eq!((&one, &three), (&two, &json!(BLACK)));
    assert_ne!(one, three);
    apply(&mut s, "tidepool");
    let [one, two, three] = lines(&mut s);
    assert_eq!((&one, &one), (&two, &three), "the next theme reaches all three");
    assert_ne!(one, json!(BLACK));
}

/// Remove Theme takes it off the group with its members, and "no theme" off the page.
#[test]
fn remove_theme_and_no_theme_make_the_lines_black_again() {
    let mut s = blank_session();
    let symbol = drop_shape(&mut s, SYMBOL, 3.0, 5.0);
    let member = first_member(&s, symbol);
    apply(&mut s, "tidepool");
    let line = shown(&mut s, member, "line");
    assert_ne!(line, json!(BLACK));
    run(&mut s, "shape.remove_theme", json!({"ids": [symbol], "page": 1}));
    assert_eq!(shown(&mut s, member, "line"), json!(BLACK), "the theme removed");
    apply(&mut s, "tidepool");
    assert_eq!(shown(&mut s, member, "line"), line, "the next theme gives it back");
    apply(&mut s, "none");
    assert_eq!(shown(&mut s, member, "line"), json!(BLACK), "no theme");
}

// ---- what stays ------------------------------------------------------------------------------------------------------------------

/// A line colour that a person gave the group's cell, a member or the whole symbol stays under a theme.
#[test]
fn a_colour_that_a_person_gave_the_group_or_a_member_stays() {
    let mut p = page(&["LineColor"]);
    run(&mut p.s, "sheet.set_cell", json!({"id": p.group, "page": 1, "cell": "LineColor", "formula": "RGB(255,0,0)"}));
    apply(&mut p.s, "tidepool");
    assert_eq!(shown(&mut p.s, p.members[0], "line"), json!(RED), "the group's cell");

    let mut s = blank_session();
    let [whole, part] = [2.0, 6.0].map(|x| drop_shape(&mut s, SYMBOL, x, 5.0));
    let member = first_member(&s, part);
    run(&mut s, "shape.format", json!({"ids": [whole, member], "line": RED}));
    let others: Vec<u32> = shape(&s, part).children.iter().map(|child| child.id).filter(|id| *id != member).collect();
    apply(&mut s, "tidepool");
    let of_the_whole = first_member(&s, whole);
    for id in [of_the_whole, member] {
        assert_eq!(shown(&mut s, id, "line"), json!(RED), "shape {id}");
    }
    for id in others {
        assert_ne!(shown(&mut s, id, "line"), json!(BLACK), "the other members take the theme");
    }
}

/// A symbol on a locked layer stays black beside one of the same master that takes the theme, and the group keeps its cells.
#[test]
fn a_symbol_on_a_locked_layer_stays_black_beside_one_that_takes_the_theme() {
    let mut s = blank_session();
    let [locked, free] = [2.0, 6.0].map(|x| drop_shape(&mut s, SYMBOL, x, 5.0));
    let all: Vec<u32> = std::iter::once(locked).chain(shape(&s, locked).children.iter().map(|child| child.id)).collect();
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": all, "layers": ["Frozen"], "preserve_members": false}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let [still, colored] = [locked, free].map(|id| first_member(&s, id));
    let before = look(&mut s, still);
    apply(&mut s, "tidepool");
    assert_eq!(look(&mut s, still), before, "the one on a locked layer");
    assert_ne!(shown(&mut s, colored, "line"), json!(BLACK), "the one beside it");
}

/// With Allow Themes off a symbol keeps its lines, black or those of the theme that it had, beside one of the same master that takes the next theme, and with it on again it takes the next one.
#[test]
fn a_symbol_with_allow_themes_off_keeps_its_lines_beside_one_that_takes_the_theme() {
    let mut s = blank_session();
    let [kept, free] = [2.0, 6.0].map(|x| drop_shape(&mut s, SYMBOL, x, 5.0));
    let [still, other] = [kept, free].map(|id| first_member(&s, id));
    run(&mut s, "shape.allow_themes", json!({"ids": [kept], "allow": false}));
    apply(&mut s, "tidepool");
    let tidepool = shown(&mut s, other, "line");
    assert_eq!(shown(&mut s, still, "line"), json!(BLACK), "kept from its first theme");
    assert_ne!(tidepool, json!(BLACK));
    run(&mut s, "shape.allow_themes", json!({"ids": [kept], "allow": true}));
    apply(&mut s, "tidepool");
    assert_eq!(shown(&mut s, still, "line"), tidepool, "with themes allowed again");
    run(&mut s, "shape.allow_themes", json!({"ids": [kept], "allow": false}));
    apply(&mut s, "fernwood");
    assert_eq!(shown(&mut s, still, "line"), tidepool, "kept from the next theme");
    assert_ne!(shown(&mut s, other, "line"), tidepool, "the one beside it takes it");
}

/// A drawing that an earlier DiaCraft themed keeps its black lines when it is opened, and beside a symbol dropped now, until a theme is chosen again: the same one too.
#[test]
fn a_drawing_themed_before_keeps_its_look_until_a_theme_is_chosen_again() {
    let dir = Dir::new();
    let path = dir.path("earlier.vsdx");
    let mut s = blank_session();
    let symbol = drop_shape(&mut s, SYMBOL, 2.0, 5.0);
    let plain = doc(&s).clone();
    apply(&mut s, "tidepool");
    // What it wrote: the members follow the theme by the master, and the group follows the root style, so that nothing of the page changed.
    s.edit("test: an earlier drawing", |d| {
        let mut top = plain.masters.get(0).unwrap().shapes.get(0).unwrap().as_ref().clone();
        let master = Arc::make_mut(d.masters.get_mut(0).unwrap());
        let linked = |(then, now): (&Arc<Shape>, &Arc<Shape>)| {
            let mut member = then.as_ref().clone();
            Arc::make_mut(&mut member.sheet).links = now.sheet.links;
            Arc::new(member)
        };
        let members = top.children.iter().zip(master.shapes.get(0).unwrap().children.iter()).map(linked).collect();
        top.edit_members(|list| *list = ShapeList::from_vec(members));
        master.shapes = ShapeList::from_vec(vec![Arc::new(top)]);
        Arc::make_mut(d.pages.get_mut(0).unwrap()).shapes = plain.pages.get(0).unwrap().shapes.clone();
        Ok(())
    })
    .unwrap();
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    let member = first_member(&s, symbol);
    assert_eq!(shown(&mut s, member, "line"), json!(BLACK), "opened");
    let next = drop_shape(&mut s, SYMBOL, 6.0, 5.0);
    let new = first_member(&s, next);
    assert_eq!(shown(&mut s, member, "line"), json!(BLACK), "beside a new one");
    assert_ne!(shown(&mut s, new, "line"), json!(BLACK), "the new one takes the theme");
    apply(&mut s, "tidepool");
    assert_eq!(shown(&mut s, member, "line"), shown(&mut s, new, "line"), "the same theme again");
}

// ---- files -----------------------------------------------------------------------------------------------------------------------

/// The lines keep the theme's colour in each format that DiaCraft reads again, and another theme reaches them there.
#[test]
fn the_lines_keep_the_themes_colour_in_every_format() {
    let dir = Dir::new();
    for extension in ["vsdx", "diacraft", "odg"] {
        let mut s = blank_session();
        let symbol = drop_shape(&mut s, SYMBOL, 3.0, 5.0);
        apply(&mut s, "cinderglow");
        let member = first_member(&s, symbol);
        let line = shown(&mut s, member, "line");
        assert_ne!(line, json!(BLACK));
        let path = dir.path(&format!("symbol.{extension}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let top = doc(&back).page(1).unwrap().shapes.iter().next().unwrap().id;
        let member = first_member(&back, top);
        assert_eq!(shown(&mut back, member, "line"), line, "{extension}");
        apply(&mut back, "fernwood");
        let next = shown(&mut back, member, "line");
        assert!(next != line && next != json!(BLACK) && next != json!(WHITE), "{extension}: another theme gives {next}");
    }
}

/// A group that a person made, whose member reads its line: an `.odg` keeps the theme of it, and the next theme reaches it there.
#[test]
fn an_odg_keeps_the_theme_of_a_group_whose_member_reads_its_line() {
    let dir = Dir::new();
    let path = dir.path("group.odg");
    let mut p = page(&["LineColor"]);
    apply(&mut p.s, "cinderglow");
    let line = shown(&mut p.s, p.members[0], "line");
    assert_ne!(line, json!(BLACK));
    run(&mut p.s, "file.save_as", json!({ "path": path }));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    assert_eq!(shown(&mut s, p.members[0], "line"), line, "opened");
    apply(&mut s, "fernwood");
    let [member, plain] = [p.members[0], p.plain].map(|id| shown(&mut s, id, "line"));
    assert_eq!(member, plain, "the next theme");
    assert_ne!(member, line, "the next theme is another one");
}

/// The group of an opened `.odg` takes the whole style, since its file says one parent for all of its look, and a save into the file keeps it.
#[test]
fn a_group_of_an_opened_odg_takes_the_theme_and_is_saved_into_the_file() {
    let dir = Dir::new();
    let path = dir.path("opened.odg");
    let mut p = page(&["LineColor"]);
    run(&mut p.s, "file.save_as", json!({ "path": path }));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    apply(&mut s, "cinderglow");
    assert_eq!(themed(&s, shape(&s, p.group).sheet.links), [true; 3]);
    let before = [p.members[0], p.plain].map(|id| shown(&mut s, id, "line"));
    run(&mut s, "file.save", json!({}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    assert_eq!([p.members[0], p.plain].map(|id| shown(&mut back, id, "line")), before, "saved into the file and opened again");
    assert_eq!(themed(&back, shape(&back, p.group).sheet.links), [true; 3]);
}

// ---- the cost --------------------------------------------------------------------------------------------------------------------

/// A page of 20,000 shapes in symbols: each member is looked at once, the master's a few times, and the drawing is walked once for the shapes that stand for it. The next theme looks at no more.
#[test]
fn a_theme_on_a_page_of_20_000_shapes_looks_at_each_member_once() {
    let mut s = blank_session();
    let symbol = drop_shape(&mut s, SYMBOL, 3.0, 5.0);
    let one = shape(&s, symbol).clone();
    let of_one = u32::try_from(members(&s, symbol).len()).unwrap();
    let symbols = 20_000 / (of_one + 1) + 1;
    s.edit("test: many symbols", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        for k in 1..symbols {
            let mut next = 1_000 + k * (of_one + 1);
            page.shapes.push(Arc::new(numbered(&one, &mut next)));
        }
        Ok(())
    })
    .unwrap();
    let all = u64::from(symbols * (of_one + 1));
    assert!(all >= 20_000, "{all} shapes");
    for theme in ["tidepool", "plumline"] {
        reset_follow_work();
        apply(&mut s, theme);
        let work = follow_work();
        assert!(work.members_read <= all + 3 * u64::from(of_one), "{theme}: {work:?} for {all} shapes");
        assert!(work.master_walks <= 1 && work.figures_measured <= 1, "{theme}: {work:?}");
    }
    let last = doc(&s).page(1).unwrap().shapes.iter().next_back().unwrap().id;
    let member = first_member(&s, last);
    assert_ne!(shown(&mut s, member, "line"), json!(BLACK), "the last one takes the theme");
}

/// A copy of `shape` with its members, each with an `ID` of its own from `next` on.
fn numbered(shape: &Shape, next: &mut u32) -> Shape {
    let id = *next;
    *next += 1;
    let children = shape.children.iter().map(|child| Arc::new(numbered(child, next))).collect();
    Shape { id, children: ShapeList::from_vec(children), ..shape.clone() }
}
