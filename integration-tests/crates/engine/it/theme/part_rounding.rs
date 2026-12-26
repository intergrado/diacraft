//! **The parts of a built-in figure meet without a gap under a theme that rounds corners** (`docs/commands/themes.md`). A theme rounds each path of a figure by itself,
//! so a wedge would show where two parts meet: a theme that links the drawing's copy of a master to its style writes a `Rounding` of 0 on the parts that do.
//!
//! * The pictures of figures of parts are those of the same figures with every `Rounding` written 0, and a figure of one closed outline is still rounded.
//! * The 0 is in the master: a second drop holds it, another theme and none keep it, and a `.vsdx` and an `.odg` hold it and read it back.
//! * A theme chosen again repairs a drawing whose masters were linked with no 0. A drop and an opening change nothing of it.
//! * A technical symbol, an icon and a title block stay sharp at every corner, whatever its parts touch.
//! * A person's own rounding, a group a person makes and a master of another program stay as they are.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, RawAttrs, Shape, ShapeRef};
use diacraft_engine::Session;
use diacraft_engine::theme::{follow_work, reset_follow_work, theme_style_id};
use diacraft_opc::{Limits, Package};
use serde_json::{Value as Json, json};

use super::stacked_rounding::{ROUNDED, all_ids, differing, found_number, picture, square_everything};
use crate::draw::shapes::edit::{doc, id_of};
use crate::draw::shapes::edit_foreign::Dir;
use crate::stencil::model::master_line_cells::{PAGE_PART, attr, part, shape_in};
use crate::{blank_session, check_session, run};

/// Figures of parts that meet, each with its stencil: groups of members, and shapes of several paths.
const FIGURES: [(&str, &str); 10] = [
    ("cube", "basic"),
    ("uml-class.package", "uml-class"),
    ("uml-deployment.node", "uml-deployment"),
    ("walls-doors-windows.door", "walls-doors-windows"),
    ("office-furniture.private-office-desk", "office-furniture"),
    ("servers-3d.server", "servers-3d"),
    ("charting.3-d-bar-graph", "charting"),
    // Their lines are filled bands.
    ("network-symbols-3d.host", "network-symbols-3d"),
    ("network-symbols-3d.atm-fastgb-etherswitch", "network-symbols-3d"),
    ("icon-sets.traffic-signal-1", "icon-sets"),
];

/// The figures of [`FIGURES`] that are drawn at a scale: they show no gap on a page of that scale and one on a page with none.
const SCALED: [&str; 2] = ["walls-doors-windows.door", "office-furniture.private-office-desk"];

/// The UML figures that are made of parts: the boxes with their marks, a tab on a body, the tag on the frame of a sequence fragment, and those whose notation is square though no gap would show.
const UML: [&str; 15] = [
    "uml-deployment.node-instance",
    "uml-deployment.artifact",
    "uml-deployment.component",
    "uml-component.package",
    "uml-deployment.package",
    "uml-sequence.loop-fragment",
    "uml-sequence.optional-fragment",
    "uml-sequence.other-fragment",
    "uml-sequence.alternative-fragment",
    "uml-activity.cff-container",
    "uml-activity.swimlane",
    "uml-activity.swimlane-vertical",
    "uml-database.entity",
    "uml-sequence.lifeline",
    "uml-sequence.self-message",
];

/// Masters that stay sharp under every theme though no part of them meets another at a corner, each with its stencil.
const SHARP: [(&str, &str); 6] = [
    ("ee-maintenance-symbols.transmitter-pulse", "ee-maintenance-symbols"),
    ("ee-qualifying-symbols.3-phase-delta-2", "ee-qualifying-symbols"),
    ("wireframe-common-icons.date", "wireframe-common-icons"),
    ("wireframe-web-controls.check-box", "wireframe-web-controls"),
    ("title-blocks.revision-large", "title-blocks"),
    ("web-site-map.generic", "web-site-map"),
];

/// The figure most tests here take: one shape of two paths, a tab on a body.
const PACKAGE: &str = "uml-class.package";

fn drop_at(s: &mut Session, (master, stencil): (&str, &str), x: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": x, "y": 5.0})))
}

fn theme(s: &mut Session, theme: &str) -> Json {
    run(s, "theme.apply", json!({"theme": theme}))
}

/// A drawing with the figure dropped on page 1, the theme chosen before the drop or after it.
fn scene(figure: (&str, &str), name: &str, theme_first: bool) -> (Session, u32) {
    let mut s = blank_session();
    if theme_first {
        theme(&mut s, name);
    }
    let id = drop_at(&mut s, figure, 5.0);
    if !theme_first {
        theme(&mut s, name);
    }
    (s, id)
}

/// The `ID` of the master that the shape `id` of page 1 is an instance of.
fn master_of(d: &Document, id: u32) -> u32 {
    d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().master.expect("an instance")
}

/// The first shape of the master that the shape `id` of page 1 is an instance of.
fn master_shape(d: &Document, id: u32) -> &Shape {
    d.master(master_of(d, id)).unwrap().shapes.get(0).unwrap()
}

/// The places of the shapes of master `master`.
fn places(d: &Document, master: u32) -> Vec<Vec<u32>> {
    let mut out = Vec::new();
    let mut work: Vec<Vec<u32>> = vec![vec![0]];
    while let Some(path) = work.pop() {
        let shape = d.shape(&ShapeRef { owner: Owner::Master(master), path: path.clone() }).unwrap();
        work.extend((0..shape.children.len()).map(|at| path.iter().copied().chain([u32::try_from(at).unwrap()]).collect()));
        out.push(path);
    }
    out
}

/// Takes the 0 of the parts out of every master that follows the `Theme` style: a drawing as it was made before a theme wrote one.
fn as_made_before(s: &mut Session) {
    s.edit("test: a drawing of before", |d| {
        let masters: Vec<u32> = d.masters.iter().map(|m| m.id).collect();
        for master in masters {
            for path in places(d, master) {
                let at = diacraft_doc::SheetRef::Shape(ShapeRef { owner: Owner::Master(master), path });
                d.counted_mut(&at).expect("a shape of the master").remove_cell(&CellAddr::direct("Rounding"));
            }
        }
        Ok(())
    })
    .unwrap();
}

/// How many values of the picture of `s` differ from the picture of the same page with every `Rounding` written 0.
fn rounded(s: &mut Session) -> usize {
    let as_is = picture(s);
    assert!(as_is.2.iter().any(|v| *v != 255), "the picture is not blank");
    square_everything(s);
    differing(&as_is, &picture(s))
}

/// Asserts that the theme `name` rounds no part of the `figures`, chosen before they are dropped or after it.
#[track_caller]
fn assert_square(name: &str, figures: impl IntoIterator<Item = (&'static str, &'static str)>) {
    let mut wrong = Vec::new();
    for figure in figures {
        for theme_first in [true, false] {
            let (mut s, _) = scene(figure, name, theme_first);
            let off = rounded(&mut s);
            if off > 0 {
                wrong.push(format!("{} under {name}, the theme first {theme_first}: {off} values", figure.0));
            }
        }
    }
    assert!(wrong.is_empty(), "the theme rounds the parts of these figures: {wrong:#?}");
}

fn uml() -> impl Iterator<Item = (&'static str, &'static str)> {
    UML.into_iter().map(|id| (id, id.split('.').next().unwrap()))
}

#[test]
fn the_parts_of_a_figure_meet_with_no_gap_under_tidepool() {
    assert_square("tidepool", FIGURES);
}

#[test]
fn the_parts_of_a_figure_meet_with_no_gap_under_plumline() {
    assert_square("plumline", FIGURES);
}

#[test]
fn a_uml_figure_of_parts_keeps_the_square_corners_of_its_notation_under_tidepool() {
    assert_square("tidepool", uml());
}

#[test]
fn a_uml_figure_of_parts_keeps_the_square_corners_of_its_notation_under_plumline() {
    assert_square("plumline", uml());
}

#[test]
fn without_the_zero_of_their_parts_the_same_figures_show_the_theme_at_their_joints() {
    for name in ROUNDED {
        for figure in FIGURES {
            let (mut s, _) = scene(figure, name, false);
            as_made_before(&mut s);
            assert!(rounded(&mut s) > 0, "{} under {name}", figure.0);
        }
    }
}

#[test]
fn a_figure_drawn_at_a_scale_meets_with_no_gap_on_a_page_of_its_scale_too() {
    for name in ROUNDED {
        for figure in FIGURES.into_iter().filter(|(id, _)| SCALED.contains(id)) {
            let mut s = blank_session();
            run(&mut s, "page.scale", json!({"preset": "arch_1_4"}));
            theme(&mut s, name);
            drop_at(&mut s, figure, 5.0);
            assert_eq!(rounded(&mut s), 0, "{} under {name}", figure.0);
        }
    }
}

#[test]
fn a_master_that_stays_sharp_is_not_rounded_and_a_drawing_of_before_takes_the_zero_with_the_next_theme() {
    for name in ROUNDED {
        assert_square(name, SHARP);
        for figure in SHARP {
            let (mut s, _) = scene(figure, name, false);
            as_made_before(&mut s);
            assert!(rounded(&mut s) > 0, "{} under {name}: the theme rounds it without the 0", figure.0);
            let (mut s, _) = scene(figure, name, false);
            as_made_before(&mut s);
            assert_eq!(theme(&mut s, name)["changed_pages"], json!([1]), "{} under {name}", figure.0);
            assert_eq!(rounded(&mut s), 0, "{} under {name}: the theme chosen again", figure.0);
        }
    }
}

#[test]
fn a_figure_of_one_closed_outline_is_rounded_and_its_master_holds_no_zero() {
    for name in ROUNDED {
        for theme_first in [true, false] {
            let (mut s, id) = scene(("rectangle", "basic"), name, theme_first);
            assert_eq!(master_shape(doc(&s), id).sheet.cell("Rounding"), None, "{name}");
            assert!(rounded(&mut s) > 0, "a rectangle under {name}");
        }
    }
}

#[test]
fn a_second_drop_holds_the_zero_and_changes_no_master() {
    let (mut s, first) = scene((PACKAGE, "uml-class"), "plumline", true);
    let master = Arc::clone(doc(&s).master(master_of(doc(&s), first)).unwrap());
    let second = drop_at(&mut s, (PACKAGE, "uml-class"), 8.0);
    let d = doc(&s);
    assert_eq!((found_number(d, first, "Rounding"), found_number(d, second, "Rounding")), (Some(0.0), Some(0.0)));
    assert!(Arc::ptr_eq(&master, d.master(master_of(d, second)).unwrap()), "the drop shares the master and leaves it as it was");
    assert_eq!(rounded(&mut s), 0);
}

#[test]
fn no_theme_and_another_theme_keep_the_zero() {
    let (mut s, id) = scene((PACKAGE, "uml-class"), "plumline", true);
    for name in ["none", "fernwood", "tidepool"] {
        theme(&mut s, name);
        assert_eq!(found_number(doc(&s), id, "Rounding"), Some(0.0), "{name}");
    }
    assert_eq!(rounded(&mut s), 0);
}

#[test]
fn undo_takes_the_zero_away_with_the_theme_and_redo_brings_it_back() {
    let mut s = blank_session();
    let id = drop_at(&mut s, (PACKAGE, "uml-class"), 5.0);
    let before = doc(&s).clone();
    theme(&mut s, "plumline");
    let themed = doc(&s).clone();
    assert_eq!(master_shape(&themed, id).sheet.cell("Rounding").and_then(|c| c.value.as_ref()).and_then(|v| v.number()), Some(0.0));
    run(&mut s, "edit.undo", json!({}));
    assert!(*doc(&s) == before, "the master is as it was");
    run(&mut s, "edit.redo", json!({}));
    assert!(*doc(&s) == themed);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_vsdx_and_an_odg_hold_the_zero_and_read_it_back() {
    let dir = Dir::new();
    for file in ["vsdx", "odg", "diacraft"] {
        for figure in [(PACKAGE, "uml-class"), ("cube", "basic"), ("servers-3d.server", "servers-3d")] {
            let (mut s, _) = scene(figure, "plumline", true);
            let path = dir.path(&format!("{}.{file}", figure.1));
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut again = Session::isolated();
            run(&mut again, "file.open", json!({"path": path}));
            if figure.0 == PACKAGE {
                let id = all_ids(doc(&again))[0];
                assert_eq!(found_number(doc(&again), id, "Rounding"), Some(0.0), "the package in {file}");
            }
            assert_eq!(rounded(&mut again), 0, "{} in {file}", figure.0);
        }
    }
}

#[test]
fn a_vsdx_holds_the_zero_in_the_master_and_nothing_on_the_page() {
    let dir = Dir::new();
    let (mut s, id) = scene((PACKAGE, "uml-class"), "plumline", true);
    let path = dir.path("package.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let pkg = Package::read(&std::fs::read(&path).unwrap(), &Limits::default()).unwrap();
    let (_, own) = shape_in(&part(&pkg, PAGE_PART), id).expect("the instance");
    assert_eq!(own.get("Rounding"), None, "the page holds no Rounding");
    let (_, mine) = crate::stencil::model::master_line_cells::master_shape(&pkg, master_of(doc(&s), id));
    assert_eq!(mine.get("Rounding").and_then(|cell| attr(cell, "V")), Some("0"), "the master's shape holds it");
}

#[test]
fn a_theme_chosen_again_repairs_a_drawing_and_a_drop_and_an_opening_do_not() {
    let dir = Dir::new();
    for file in ["old.vsdx", "old.diacraft"] {
        let (mut s, first) = scene((PACKAGE, "uml-class"), "plumline", true);
        as_made_before(&mut s);
        let path = dir.path(file);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": path}));
        let opened = Arc::clone(doc(&s).master(master_of(doc(&s), first)).unwrap());
        assert_eq!(found_number(doc(&s), first, "Rounding"), None, "{file}: opened as it was");
        // A drop shares the master and leaves it.
        let second = drop_at(&mut s, (PACKAGE, "uml-class"), 8.0);
        assert!(Arc::ptr_eq(&opened, doc(&s).master(master_of(doc(&s), second)).unwrap()), "{file}: a drop leaves the master");
        // The theme that the page has already.
        let before = doc(&s).clone();
        let steps = s.history().unwrap().undo_len();
        let answer = theme(&mut s, "plumline");
        assert_eq!(answer["changed_pages"], json!([1]), "{file}: {answer}");
        assert_eq!(s.history().unwrap().undo_len(), steps + 1, "{file}: one undo step");
        for id in [first, second] {
            assert_eq!(found_number(doc(&s), id, "Rounding"), Some(0.0), "{file}: shape {id}");
        }
        assert_eq!(theme(&mut s, "plumline")["changed_pages"], json!([]), "{file}: there is nothing left to repair");
        run(&mut s, "edit.undo", json!({}));
        assert!(*doc(&s) == before, "{file}: undo puts it back");
        run(&mut s, "edit.redo", json!({}));
        assert_eq!(rounded(&mut s), 0, "{file}");
    }
}

#[test]
fn a_shape_read_from_an_odg_links_the_style_itself_and_holds_the_zero_itself() {
    let dir = Dir::new();
    let mut s = blank_session();
    drop_at(&mut s, (PACKAGE, "uml-class"), 5.0);
    let path = dir.path("plain.odg");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let id = all_ids(doc(&s))[0];
    let own = |d: &Document| {
        let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
        (shape.sheet.links.line == theme_style_id(d), shape.sheet.cell("Rounding").and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
    };
    theme(&mut s, "plumline");
    assert_eq!(own(doc(&s)), (true, Some(0.0)));
    // A theme chosen again repairs one that was linked with no 0.
    s.edit("test: a shape of before", |d| {
        let at = d.find_shape(Owner::Page(1), id).expect("the shape");
        d.counted_mut(&diacraft_doc::SheetRef::Shape(at)).expect("its sheet").remove_cell(&CellAddr::direct("Rounding"));
        Ok(())
    })
    .unwrap();
    assert_eq!(theme(&mut s, "plumline")["changed_pages"], json!([1]));
    assert_eq!(own(doc(&s)), (true, Some(0.0)));
    assert_eq!(theme(&mut s, "plumline")["changed_pages"], json!([]));
    assert_eq!(rounded(&mut s), 0);
}

#[test]
fn a_persons_own_rounding_wins() {
    let (mut s, id) = scene((PACKAGE, "uml-class"), "plumline", true);
    run(&mut s, "shape.format", json!({"page": 1, "ids": [id], "rounding": 0.2}));
    for name in ["plumline", "tidepool", "none"] {
        theme(&mut s, name);
        assert_eq!(found_number(doc(&s), id, "Rounding"), Some(0.2), "{name}");
    }
    let (mut s, id) = scene(SHARP[0], "plumline", true);
    let parts: Vec<u32> = all_ids(doc(&s)).into_iter().filter(|part| *part != id).collect();
    run(&mut s, "shape.format", json!({"page": 1, "ids": parts, "rounding": 0.2}));
    theme(&mut s, "tidepool");
    assert!(parts.iter().any(|part| found_number(doc(&s), *part, "Rounding") == Some(0.2)), "a sharp master that a person rounds");
    // And one that a person gave the drawing's master.
    let mut s = blank_session();
    let id = drop_at(&mut s, (PACKAGE, "uml-class"), 5.0);
    let master = master_of(doc(&s), id);
    let shape = master_shape(doc(&s), id).id;
    run(&mut s, "sheet.set_cell", json!({"master": master, "id": shape, "cell": "Rounding", "formula": "0.25 in"}));
    theme(&mut s, "plumline");
    assert_eq!(found_number(doc(&s), id, "Rounding"), Some(0.25));
}

#[test]
fn a_group_that_a_person_makes_stays_as_it_is() {
    let mut s = blank_session();
    let [left, right] = [4.0, 5.0].map(|x| drop_at(&mut s, ("square", "basic"), x));
    run(&mut s, "shape.group", json!({"ids": [left, right]}));
    let before = rounded_cells(doc(&s));
    theme(&mut s, "plumline");
    assert_eq!(rounded_cells(doc(&s)), before, "no part of it holds a Rounding");
    assert!(rounded(&mut s) > 0, "its two squares are rounded, each by itself");
}

/// The shapes of page 1 and of the masters that hold a `Rounding`.
fn rounded_cells(d: &Document) -> Vec<String> {
    let mut out: Vec<String> = all_ids(d)
        .into_iter()
        .filter(|id| d.shape(&d.find_shape(Owner::Page(1), *id).unwrap()).unwrap().sheet.cell("Rounding").is_some())
        .map(|id| format!("shape {id}"))
        .collect();
    for master in &d.masters {
        for path in places(d, master.id) {
            if d.shape(&ShapeRef { owner: Owner::Master(master.id), path: path.clone() }).unwrap().sheet.cell("Rounding").is_some() {
                out.push(format!("master {} {path:?}", master.id));
            }
        }
    }
    out
}

#[test]
fn a_master_of_another_program_stays_as_it_is_under_a_theme() {
    let mut s = blank_session();
    let id = drop_at(&mut s, (PACKAGE, "uml-class"), 5.0);
    s.edit("test: a master of another program", |d| {
        for at in 0..d.masters.len() {
            let master = Arc::make_mut(d.masters.get_mut(at).expect("a master"));
            let others = master.raw.iter().filter(|(name, _)| *name != "BaseID").map(|(name, value)| (name.to_owned(), value.to_owned()));
            master.raw =
                RawAttrs::from_pairs(others.chain([("BaseID".to_owned(), "{0B51CA3E-7C1B-4F4E-9D35-6A2D1F0E8C11}".to_owned())]).collect::<Vec<_>>());
            master.unique_id = Some(Arc::from("{5D3F9A10-2B6C-4C88-8E57-93B4C2A7D611}"));
        }
        Ok(())
    })
    .unwrap();
    for name in ["plumline", "plumline", "tidepool"] {
        theme(&mut s, name);
        assert_eq!(master_shape(doc(&s), id).sheet.cell("Rounding"), None, "{name}");
        assert_eq!(master_shape(doc(&s), id).sheet.links.line, theme_style_id(doc(&s)), "{name}: the theme reaches it all the same");
    }
    assert!(rounded(&mut s) > 0, "its parts are rounded, each by itself");
}

#[test]
fn an_instance_that_links_the_style_itself_holds_the_zero_itself() {
    // A shape on a locked layer keeps the master from being linked, so the other instance of it links the `Theme` style itself.
    let mut s = blank_session();
    let [locked, free] = [3.0, 7.0].map(|x| drop_at(&mut s, (PACKAGE, "uml-class"), x));
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [locked], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    theme(&mut s, "plumline");
    let d = doc(&s);
    let own = |id: u32| {
        let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
        (shape.sheet.links.line, shape.sheet.cell("Rounding").and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
    };
    assert_eq!(own(free), (theme_style_id(d), Some(0.0)));
    assert_eq!(own(locked), (None, None), "nothing is written into the locked shape");
    assert_eq!(master_shape(d, free).sheet.cell("Rounding"), None, "nor into the master");
    // Unlocked, so that the comparison can write into it: it follows no theme, and draws as it did.
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": false}));
    assert_eq!(rounded(&mut s), 0);
}

#[test]
fn a_figure_is_measured_once_for_a_command_however_many_shapes_stand_for_it() {
    let mut s = blank_session();
    for k in 0..12 {
        let figure = if k % 2 == 0 { (PACKAGE, "uml-class") } else { ("cube", "basic") };
        drop_at(&mut s, figure, 1.0 + f64::from(k) * 0.5);
    }
    let measured = |s: &mut Session, id: &str, params: Json| {
        reset_follow_work();
        run(s, id, params);
        follow_work().figures_measured
    };
    assert_eq!(measured(&mut s, "theme.apply", json!({"theme": "plumline"})), 2, "two masters");
    assert_eq!(
        measured(&mut s, "shape.drop", json!({"master": "cube", "stencil": "basic", "page": 1, "x": 5.0, "y": 2.0})),
        0,
        "a master that is linked"
    );
    assert_eq!(measured(&mut s, "theme.variant", json!({"variant": 2})), 0);
    reset_follow_work();
    picture(&s);
    assert_eq!(follow_work().figures_measured, 0, "a frame asks nothing");
}
