//! A theme colours a group that draws a figure of its own as it colours a shape (`docs/commands/themes.md`): the front of the Cube and of a ribbon take the theme's fill, line and
//! effects with no Quick Style before, and the members follow the front by shades of it. A part of a structure and a group that draws nothing are left as they were.

use diacraft_doc::{CellAddr, Document, FormulaSlot, Owner, Resolver, Shape, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::theme::THEME_STYLE_NAME;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

const RED: &str = "#ff0000";

/// The most channels of 255 that a worked shade may lie from the shade of the group's colour as a picture shows it.
const ONE_STEP: i32 = 1;

/// The tint that each member of a Cube and of a ribbon is of its group's fill.
const CUBE: [i32; 2] = [45, -25];
const TAILS: [i32; 1] = [-25];

const RIBBONS: [&str; 4] = ["decorative.ribbon", "decorative.down-ribbon", "decorative.curved-up-ribbon", "decorative.curved-down-ribbon"];

/// A page with a ribbon, a Cube, a rectangle and a rectangle that holds the Quick Style numbers of a ribbon.
struct Page {
    s: Session,
    ribbon: u32,
    cube: u32,
    plain: u32,
    next: u32,
}

fn page() -> Page {
    let mut s = blank_session();
    let [ribbon, cube, plain, next] = four(&mut s, 6.0);
    Page { s, ribbon, cube, plain, next }
}

/// A ribbon, a Cube, a rectangle and a rectangle of the numbers 101 in a row at the height `y`.
fn four(s: &mut Session, y: f64) -> [u32; 4] {
    let ribbon = drop_shape(s, "decorative.ribbon", 2.0, y);
    let cube = drop_shape(s, "cube", 4.5, y);
    let [plain, next] = [6.5, 8.5].map(|x| drop_shape(s, "rectangle", x, y));
    for cell in ["LineColor", "FillColor", "FontColor", "LineMatrix", "FillMatrix", "EffectsMatrix", "FontMatrix"] {
        run(s, "sheet.set_cell", json!({"id": next, "page": 1, "cell": format!("QuickStyle{cell}"), "formula": "101"}));
    }
    [ribbon, cube, plain, next]
}

fn at(d: &Document, id: u32) -> ShapeRef {
    d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id} on the page"))
}

fn shape(s: &Session, id: u32) -> &Shape {
    doc(s).shape(&at(doc(s), id)).unwrap()
}

fn members(s: &Session, group: u32) -> Vec<u32> {
    shape(s, group).children.iter().filter(|member| !member.del).map(|member| member.id).collect()
}

/// What the controls show of a shape, which is what a picture draws.
fn look(s: &mut Session, id: u32) -> Json {
    let mut look = run(s, "shape.formatting", json!({"ids": [id], "page": 1}))["shapes"][0].clone();
    look.as_object_mut().unwrap().remove("id");
    look
}

/// The look of a shape without its words, whose place and size are its master's own.
fn figure(s: &mut Session, id: u32) -> [Json; 5] {
    let look = look(s, id);
    ["fill", "line", "weight", "gradient", "shadow"].map(|key| look[key].clone())
}

fn fill(s: &mut Session, id: u32) -> String {
    look(s, id)["fill"].as_str().unwrap_or_else(|| panic!("shape {id} has no plain fill")).to_owned()
}

fn channels(hex: &str) -> [i32; 3] {
    [1, 3, 5].map(|k| i32::from_str_radix(&hex[k..k + 2], 16).unwrap())
}

/// The colour that a formula gives on the page, as its channels.
fn worked(s: &Session, formula: &str) -> [i32; 3] {
    let done = diacraft_calc::evaluate_text_with(
        doc(s),
        &SheetRef::Page(1),
        None,
        formula,
        &diacraft_calc::EvalOptions::default(),
        &diacraft_calc::Budget::default(),
    );
    let diacraft_calc::EvalResult::Value(diacraft_calc::Value::Color(c)) = done.result else {
        panic!("{formula} gives no colour: {:?}", done.result)
    };
    [i32::from(c.r), i32::from(c.g), i32::from(c.b)]
}

/// Each member of the group shows the fill of the group with its lightness moved by the tint of its place in `tints`.
fn assert_shades(s: &mut Session, what: &str, group: u32, tints: &[i32]) {
    let front = channels(&fill(s, group));
    let parts = members(s, group);
    assert_eq!(parts.len(), tints.len(), "{what}: the members");
    for (member, tint) in parts.into_iter().zip(tints) {
        let shown = fill(s, member);
        let want = worked(s, &format!("TINT(RGB({},{},{}),{tint})", front[0], front[1], front[2]));
        let near = channels(&shown).iter().zip(want).all(|(a, b)| (a - b).abs() <= ONE_STEP);
        assert!(near, "{what}: the member {member} is {shown}, and the tint {tint} of the front {front:?} is {want:?}");
    }
}

/// The ribbon has the look of the rectangle of 101, the Cube that of the plain rectangle, and the members the shades of their group.
fn assert_themed(p: &mut Page, what: &str) {
    let Page { s, ribbon, cube, plain, next } = p;
    assert_eq!(figure(s, *cube), figure(s, *plain), "{what}: the Cube beside a rectangle");
    assert_eq!(figure(s, *ribbon), figure(s, *next), "{what}: the ribbon beside a rectangle of 101");
    assert_ne!(fill(s, *ribbon), fill(s, *plain), "{what}: the ribbon has the next colour of the variant");
    assert_shades(s, what, *cube, &CUBE);
    assert_shades(s, what, *ribbon, &TAILS);
    check_session(s).unwrap();
}

/// What the sheets of a group and of the groups in it say of their own: their links and their cells, without the values they keep of a cell they inherit. A member that is no group takes the theme for
/// itself and is left out.
fn cells(shape: &Shape) -> Vec<String> {
    let mut all = Vec::new();
    let mut work = vec![shape];
    while let Some(shape) = work.pop() {
        if !shape.children.is_empty() {
            let own: Vec<_> = shape.sheet.cells.iter().filter(|(_, cell)| !matches!(cell.formula, FormulaSlot::Inherit)).collect();
            all.push(format!("{:?} {:?} {own:?}", shape.id, shape.sheet.links));
        }
        work.extend(shape.children.iter().map(|child| &**child));
    }
    all
}

// ---- a theme on the page ---------------------------------------------------------------------------------------------------------

/// Three themes one after another colour the ribbon, the Cube and the rectangles, each in one step, and undo gives the page back. Catches a group that a theme passes over, one that keeps the
/// colour of the theme before, and members left with the shades of white.
#[test]
fn each_theme_colours_a_ribbon_a_cube_and_a_rectangle_in_one_step() {
    let mut p = page();
    let before = snapshot(&p.s);
    let mut fronts = Vec::new();
    for (steps, (theme, front, ribbon)) in
        [("tidepool", "#ccdbe1", "#23508f"), ("cinderglow", "#f1d1cd", "#c67b25"), ("fernwood", "#d0ded0", "#27674d")].into_iter().enumerate()
    {
        run(&mut p.s, "theme.apply", json!({"theme": theme}));
        assert_eq!(snapshot(&p.s).undo_steps, before.undo_steps + steps + 1, "{theme}: one step");
        assert_themed(&mut p, theme);
        let shown = (fill(&mut p.s, p.cube), fill(&mut p.s, p.ribbon));
        assert_eq!(shown, (front.to_owned(), ribbon.to_owned()), "{theme}: the Cube and the ribbon");
        fronts.push(shown);
    }
    assert!(fronts.iter().all(|(cube, ribbon)| cube != "#ffffff" && ribbon != "#ffffff"), "{fronts:?}");
    for _ in 0..3 {
        run(&mut p.s, "edit.undo", json!({}));
    }
    assert_eq!(snapshot(&p.s).document, before.document, "undo gives the page back");
}

/// Every ribbon of the stencil and one turned over takes the colour of 101.
#[test]
fn each_of_the_four_ribbons_takes_the_next_colour_of_the_variant() {
    for master in RIBBONS {
        let mut p = page();
        p.ribbon = drop_shape(&mut p.s, master, 4.0, 3.0);
        run(&mut p.s, "theme.apply", json!({"theme": "plumline"}));
        assert_themed(&mut p, master);
    }
}

/// A variant and a colour set reach them as they reach the rectangles, and the same theme again changes nothing.
#[test]
fn a_variant_a_colour_set_and_the_same_theme_again_reach_them_as_the_rectangles() {
    let mut p = page();
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    let first = snapshot(&p.s);
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(snapshot(&p.s).document, first.document, "the same theme twice");
    for variant in [1, 2, 3, 0] {
        run(&mut p.s, "theme.variant", json!({"colors": variant, "styles": 0}));
        assert_themed(&mut p, &format!("the colours of variant {variant}"));
    }
    run(&mut p.s, "theme.color_set", json!({"set": "copper_flake"}));
    assert_themed(&mut p, "a colour set");
}

/// A page with no theme shows the shades of white, and "no theme" brings them back.
#[test]
fn with_no_theme_the_front_is_white_and_the_members_its_shades() {
    let mut p = page();
    let plain = [p.ribbon, p.cube].map(|id| figure(&mut p.s, id));
    for (id, tints) in [(p.ribbon, &TAILS[..]), (p.cube, &CUBE[..])] {
        assert_eq!(fill(&mut p.s, id), "#ffffff");
        assert_shades(&mut p.s, "no theme", id, tints);
    }
    run(&mut p.s, "theme.apply", json!({"theme": "inkstone"}));
    run(&mut p.s, "theme.apply", json!({"theme": "none"}));
    assert_eq!([p.ribbon, p.cube].map(|id| figure(&mut p.s, id)), plain, "none again");
    assert_shades(&mut p.s, "none again", p.cube, &CUBE);
    assert_shades(&mut p.s, "none again", p.ribbon, &TAILS);
}

/// Remove Theme takes the theme off the group with its members, and the next theme gives it back.
#[test]
fn remove_theme_takes_it_off_the_group_and_its_members_and_the_next_theme_gives_it_back() {
    let mut p = page();
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    run(&mut p.s, "shape.remove_theme", json!({"ids": [p.cube, p.ribbon], "page": 1}));
    for (id, tints) in [(p.ribbon, &TAILS[..]), (p.cube, &CUBE[..])] {
        assert_eq!(fill(&mut p.s, id), "#ffffff");
        assert_shades(&mut p.s, "the theme removed", id, tints);
    }
    run(&mut p.s, "theme.apply", json!({"theme": "fernwood"}));
    assert_themed(&mut p, "the next theme");
}

// ---- a shape dropped on a themed page --------------------------------------------------------------------------------------------

/// Dropped after the theme they look as those that were there before it, and their members follow at once. Catches members that show the shades of white until the page is worked out again.
#[test]
fn a_ribbon_and_a_cube_dropped_on_a_themed_page_look_as_those_before() {
    let mut p = page();
    run(&mut p.s, "theme.apply", json!({"theme": "plumline"}));
    for _ in 0..2 {
        let [ribbon, cube, plain, next] = four(&mut p.s, 3.0);
        for (new, old) in [(ribbon, p.ribbon), (cube, p.cube)] {
            assert_eq!(look(&mut p.s, new), look(&mut p.s, old));
            let pairs: Vec<(u32, u32)> = members(&p.s, new).into_iter().zip(members(&p.s, old)).collect();
            for (new, old) in pairs {
                assert_eq!(look(&mut p.s, new), look(&mut p.s, old), "a member");
            }
        }
        let mut dropped = Page { s: std::mem::replace(&mut p.s, Session::isolated()), ribbon, cube, plain, next };
        assert_themed(&mut dropped, "dropped");
        p.s = dropped.s;
    }
}

/// With Apply Theme to New Shapes off a new one stays white, with the shades of white, and the next theme reaches it.
#[test]
fn a_cube_dropped_while_new_shapes_take_no_theme_waits_for_the_next_one() {
    let mut p = page();
    run(&mut p.s, "theme.apply", json!({"theme": "plumline"}));
    run(&mut p.s, "theme.apply_to_new_shapes", json!({"on": false}));
    let [ribbon, cube, plain, next] = four(&mut p.s, 3.0);
    for (id, tints) in [(ribbon, &TAILS[..]), (cube, &CUBE[..])] {
        assert_eq!(fill(&mut p.s, id), "#ffffff");
        assert_shades(&mut p.s, "no theme on new shapes", id, tints);
    }
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    let mut waited = Page { s: p.s, ribbon, cube, plain, next };
    assert_themed(&mut waited, "the next theme");
}

// ---- what a person chose ---------------------------------------------------------------------------------------------------------

/// A fill that a person chose stays under a theme, with its shades, and the line, which nobody chose, is the theme's.
#[test]
fn a_fill_that_a_person_chose_stays_under_a_theme() {
    let mut p = page();
    run(&mut p.s, "shape.format", json!({"ids": [p.cube, p.ribbon], "fill": RED}));
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    for (id, tints, beside) in [(p.ribbon, &TAILS[..], p.next), (p.cube, &CUBE[..], p.plain)] {
        assert_eq!(fill(&mut p.s, id), RED);
        assert_shades(&mut p.s, "a red one", id, tints);
        assert_eq!(look(&mut p.s, id)["line"], look(&mut p.s, beside)["line"], "the line is the theme's");
    }
}

/// A Quick Style put on them before the next theme is the one they keep: its row and column, in the colours of the theme.
#[test]
fn a_quick_style_stays_under_the_next_theme() {
    let mut p = page();
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    let ids = [p.ribbon, p.cube, p.plain];
    run(&mut p.s, "shape.quick_style", json!({"ids": ids, "row": 2, "column": 4}));
    run(&mut p.s, "theme.apply", json!({"theme": "cinderglow"}));
    let [ribbon, cube, plain] = ids.map(|id| figure(&mut p.s, id));
    assert_eq!([&ribbon, &cube], [&plain, &plain], "one style, one look");
    assert_shades(&mut p.s, "a styled one", p.cube, &CUBE);
    assert_shades(&mut p.s, "a styled one", p.ribbon, &TAILS);
}

/// In a group that a person made, which draws nothing itself, they take the theme as they do alone, and the group stays cell for cell.
#[test]
fn in_a_group_they_take_the_theme_and_the_group_stays_as_it_is() {
    let mut p = page();
    let outer = id_of(&run(&mut p.s, "shape.group", json!({"ids": [p.ribbon, p.cube, p.plain, p.next]})));
    let sheet = shape(&p.s, outer).sheet.clone();
    run(&mut p.s, "theme.apply", json!({"theme": "fernwood"}));
    assert_themed(&mut p, "in a group");
    assert_eq!(shape(&p.s, outer).sheet, sheet, "the group draws nothing and is left alone");
}

// ---- how the link is written -----------------------------------------------------------------------------------------------------

/// The group follows the `Theme` style through its master, as a shape does: neither it nor a member keeps a link of its own, and none holds a call of the theme.
#[test]
fn the_link_is_the_masters_and_no_member_holds_a_call_of_the_theme() {
    let mut p = page();
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    let theme = doc(&p.s).styles.iter().find(|style| style.name_u.as_deref() == Some(THEME_STYLE_NAME)).unwrap().id;
    for id in [p.ribbon, p.cube] {
        let master = doc(&p.s).master(shape(&p.s, id).master.unwrap()).unwrap();
        let links = master.shapes.iter().next().unwrap().sheet.links;
        assert_eq!([links.line, links.fill, links.text], [Some(theme); 3], "shape {id}: its master's links");
        for part in std::iter::once(id).chain(members(&p.s, id)) {
            let links = shape(&p.s, part).sheet.links;
            assert_eq!([links.line, links.fill, links.text], [None; 3], "shape {part}: its own links");
            let found = Resolver::new(doc(&p.s)).resolve(&SheetRef::Shape(at(doc(&p.s), part)), &CellAddr::direct("FillForegnd"));
            let formula = found.and_then(|found| found.formula.cell).and_then(|cell| cell.formula.text()).map(str::to_owned);
            assert_eq!(formula.is_some_and(|text| text.contains("THEMEVAL")), part == id, "shape {part}: the call of the theme");
        }
    }
}

/// A Cube on a locked layer keeps its figure, its members and the look of its words, as a rectangle on that layer does, while another of the same master beside it takes the theme. One whose front is
/// hidden draws nothing itself: it takes the theme for its fill alone, which its top and its side are shades of.
#[test]
fn a_cube_that_the_theme_passes_over_keeps_its_look_beside_one_that_takes_it() {
    let mut p = page();
    let [locked, hidden] = [2.0, 5.0].map(|x| drop_shape(&mut p.s, "cube", x, 3.0));
    let beside = drop_shape(&mut p.s, "rectangle", 8.0, 3.0);
    run(&mut p.s, "layer.add", json!({"name": "Frozen"}));
    // (A group's members have layers of their own, and one on no layer takes the theme for itself.)
    run(&mut p.s, "layer.assign", json!({"ids": [locked, beside], "layers": ["Frozen"], "preserve_members": false}));
    run(&mut p.s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    run(&mut p.s, "sheet.set_cell", json!({"id": hidden, "page": 1, "cell": "DisplayMode", "formula": "0"}));
    let whole = |p: &mut Page| -> Vec<[Json; 5]> {
        let ids: Vec<u32> = std::iter::once(locked).chain(members(&p.s, locked)).collect();
        ids.into_iter().map(|id| figure(&mut p.s, id)).collect()
    };
    let words = |p: &mut Page| {
        [locked, beside].map(|id| {
            let shown = look(&mut p.s, id);
            ["color", "font", "size"].map(|key| shown[key].clone())
        })
    };
    let before = (whole(&mut p), words(&mut p));
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!((whole(&mut p), words(&mut p)), before, "the one on a locked layer, and the words of a rectangle there");
    let theme = doc(&p.s).styles.iter().find(|style| style.name_u.as_deref() == Some(THEME_STYLE_NAME)).unwrap().id;
    let links = shape(&p.s, hidden).sheet.links;
    assert_eq!([links.line, links.fill, links.text], [None, Some(theme), None], "the hidden front: what its top and its side read");
    let faces = |p: &mut Page, cube: u32| members(&p.s, cube).into_iter().map(|face| figure(&mut p.s, face)).collect::<Vec<_>>();
    let (cube, beside) = (faces(&mut p, hidden), p.cube);
    assert_eq!(cube, faces(&mut p, beside), "the top and the side beside a hidden front");
    assert_themed(&mut p, "beside them");
    // What a face says of the front is a formula still, on the shapes of its own Cube.
    run(&mut p.s, "sheet.set_cell", json!({"id": beside, "page": 1, "cell": "FillForegnd", "formula": "RGB(90,140,60)"}));
    assert_shades(&mut p.s, "a front of another color", beside, &CUBE);
    assert_eq!(cube, faces(&mut p, hidden), "the faces of the other Cube");
}

// ---- what a theme leaves alone ---------------------------------------------------------------------------------------------------

/// The cells and the links of a group and of the groups in it, and those of its master, which a theme links for a group that it reaches.
fn cells_and_the_masters(s: &Session, group: u32) -> Vec<String> {
    let shape = shape(s, group);
    let above = shape.master.and_then(|id| doc(s).master(id)).into_iter().flat_map(|master| master.shapes.iter()).flat_map(|top| cells(top));
    cells(shape).into_iter().chain(above).collect()
}

/// The groups of a page that are a part of a structure or draw nothing hold what they held, cell for cell: a container, a list, a card, a group that asks the theme for itself and a group that a person
/// made. What a theme shows of them is the answer to calls that they hold (`theme_structures.rs`). A callout of several parts keeps the colours of its design.
#[test]
fn a_part_of_a_structure_and_a_group_that_draws_nothing_are_left_cell_for_cell() {
    let mut s = blank_session();
    let mut groups: Vec<(&str, u32)> = Vec::new();
    for (k, master) in ["workflow-stages-steps.step", "ui-controls.list-box", "orgchart.position", "uml-class.class"].into_iter().enumerate() {
        groups.push((master, drop_shape(&mut s, master, 1.5 + 2.5 * f64::from(u8::try_from(k).unwrap()), 7.0)));
    }
    let beside = drop_shape(&mut s, "rectangle", 9.0, 2.0);
    let pair = [drop_shape(&mut s, "rectangle", 9.0, 4.0), drop_shape(&mut s, "ellipse", 9.0, 5.0)];
    groups.push(("a plain group", id_of(&run(&mut s, "shape.group", json!({"ids": pair})))));
    // What stands on the page by now is judged above, or is a shape of its own that a theme colours: the rectangle, and the member rows that a class brings.
    let on_page = |s: &Session| -> Vec<u32> { doc(s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect() };
    let others = on_page(&s);
    run(&mut s, "callout.insert", json!({"ids": [beside], "style": "marsh_post"}));
    let parts: Vec<u32> = on_page(&s).into_iter().filter(|id| !others.contains(id)).collect();
    assert!(!parts.is_empty(), "the callout stands on the page");

    let paint = |s: &mut Session, id: u32| ["fill", "line"].map(|key| look(s, id)[key].clone());
    let was: Vec<Vec<String>> = groups.iter().map(|(_, id)| cells_and_the_masters(&s, *id)).collect();
    let painted: Vec<[Json; 2]> = parts.iter().map(|id| paint(&mut s, *id)).collect();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    for ((name, id), before) in groups.iter().zip(&was) {
        assert_eq!(shape(&s, *id).kind, diacraft_doc::ShapeType::Group, "{name}");
        assert_eq!(&cells_and_the_masters(&s, *id), before, "{name}");
    }
    for (id, before) in parts.iter().zip(&painted) {
        assert_eq!(&paint(&mut s, *id), before, "shape {id}, {:?}", shape(&s, *id).name_u);
    }
}
