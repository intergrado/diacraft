//! Whether a master and a page **have** a scale decides a drop (the range of eight; `docs/commands/stencils.md`): a scaled
//! master on a scaled page keeps its real size however far the two scales are apart, and the range of eight counts only where one side has no scale.
//!
//! `drop_rules/factor.tsv` holds a row per master and page: the form of the master (a box, a group, a line, one with a guarded width, one whose sizes are
//! formulas), the `DropOnPageScale` its own shape holds (`-` for none), the page, and what the shape on the page reads. `drop_rules/drop.tsv` holds
//! drops and pastes of built-in plan masters, the sizes in millimetres of the drawing.

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::snap::{DropMaster, drop_preview};
use diacraft_engine::stencil::find_master;
use diacraft_testkit::package::{MasterSpec, shape, shape_with};
use serde_json::json;

use super::super::drop_scale::{assert_near, at_scale, drop_at, inherits, master, world, world_from_file};
use crate::draw::shapes::edit::{doc, id_of};
use crate::stencil::store::stencil_open::{LOOK, box_cells};
use crate::{check_session, run};

const FACTORS: &str = include_str!("drop_rules/factor.tsv");
const DROPS: &str = include_str!("drop_rules/drop.tsv");

const MM_PER_INCH: f64 = 25.4;

/// What a cell of shape `id` on page `page` holds: a length in inches and a factor as a number, whatever unit the cell shows.
fn read(s: &Session, page: u32, id: u32, cell: &str) -> f64 {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap_or_else(|| panic!("shape {id}: {cell} holds no number"))
}

/// The drawing length to a paper inch of the page scale that `name` gives: `1:N`, `1:1 with type 4` or `no scale (type 0)`.
fn drawing_of(name: &str) -> f64 {
    match name {
        "none" | "1:1 with type 4" | "no scale (type 0)" => 1.0,
        other => other.strip_prefix("1:").and_then(|n| n.parse().ok()).unwrap_or_else(|| panic!("not a page scale: {other}")),
    }
}

/// Gives page `page` the scale `name` names.
fn scale_page(s: &mut Session, page: u32, name: &str) {
    run(s, "page.scale", json!({"page": page, "paper": 1.0, "drawing": drawing_of(name)}));
    if name == "1:1 with type 4" {
        run(s, "sheet.set_cell", json!({"page": page, "cell": "DrawingScaleType", "formula": "4"}));
    }
}

/// A blank metric drawing.
fn metric() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    s
}

/// The `DropOnPageScale` cell a master's shape holds for the factor `factor` of a row.
fn factor_cell(factor: &str) -> String {
    let (value, formula) = match factor {
        "-" => return String::new(),
        "100%" => ("1", Some("100%")),
        "50%" => ("0.5", Some("50%")),
        "1%" => ("0.01", Some("1%")),
        "GUARD(1)" => ("1", Some("GUARD(1)")),
        "GUARD(2)" => ("2", Some("GUARD(2)")),
        "1+1" => ("2", Some("1+1")),
        number => (number, None),
    };
    let formula = formula.map_or_else(String::new, |f| format!(r#" F="{f}""#));
    format!(r#"<Cell N="DropOnPageScale" V="{value}"{formula}/>"#)
}

/// The master `Held` of `form`, at the scale `at` names, as the table's row of the master itself says it: its size in inches and, where it holds one
/// of its own, the factor cell of `factor`. A width of the form `formula` reads the factor (`2 in*DropOnPageScale`).
fn held_master(at: &str, form: &str, factor: &str) -> MasterSpec {
    let row = FACTORS
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .find(|c| c[0] == at && c[1] == form && c[2] == factor && c[3] == "the master itself")
        .unwrap_or_else(|| panic!("the table holds no master {at} {form} {factor}"));
    let [width, height]: [f64; 2] = [row[4], row[5]].map(|n| n.parse().unwrap_or_else(|_| panic!("not a number: {row:?}")));
    let factor = if factor == "-" && row[8] == "yes" { "100%" } else { factor };
    let (sheet, held) = (if at == "unscaled" { at_scale(1.0, 1.0) } else { at_scale(1.0, 50.0) }, factor_cell(factor));
    let boxed = |cells: String| shape(5, &format!("{LOOK}{cells}{held}"));
    let shapes = match form {
        "box" => boxed(box_cells(width, height)),
        "guard" => boxed(box_cells(width, height).replacen(
            &format!(r#"N="Width" V="{width}""#),
            &format!(r#"N="Width" V="{width}" F="GUARD({width} in)""#),
            1,
        )),
        "formula" => boxed(box_cells(width, height).replacen(
            &format!(r#"N="Width" V="{width}""#),
            &format!(r#"N="Width" V="{width}" F="2 in*DropOnPageScale""#),
            1,
        )),
        "group" => {
            let member = shape(
                24,
                &format!(
                    r#"{LOOK}<Cell N="PinX" V="1" F="Sheet.23!Width*0.5"/><Cell N="PinY" V="0.5" F="Sheet.23!Height*0.5"/><Cell N="Width" V="1" F="Sheet.23!Width*0.5"/>
<Cell N="Height" V="0.5" F="Sheet.23!Height*0.5"/><Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.25" F="Height*0.5"/>"#
                ),
            );
            shape_with(23, r#" Type="Group""#, &format!("{}{held}<Shapes>{member}</Shapes>", box_cells(2.0, 1.0)))
        }
        "line" => shape(
            5,
            &format!(
                r#"<Cell N="BeginX" V="0"/><Cell N="BeginY" V="0"/><Cell N="EndX" V="2"/><Cell N="EndY" V="0"/>
<Cell N="PinX" V="1" F="(BeginX+EndX)/2"/><Cell N="PinY" V="0" F="(BeginY+EndY)/2"/>
<Cell N="Width" V="2" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/><Cell N="Height" V="0"/>
<Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/>
<Cell N="Angle" V="0" F="ATAN2(EndY-BeginY,EndX-BeginX)"/><Cell N="LinePattern" V="1"/><Cell N="LineColor" V="0"/><Cell N="LineWeight" V="0.01"/>{held}
<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="2" F="Width"/><Cell N="Y" V="0"/></Row></Section>"#
            ),
        ),
        other => panic!("no form {other}"),
    };
    master(1, "Held", &sheet, &shapes)
}

/// Every row of the factor table but those of the master itself, which are the masters the test makes.
#[test]
fn a_held_factor_is_taken_times_the_ratio_beyond_the_range_and_left_alone_within_it() {
    let mut wrong = Vec::new();
    for line in FACTORS.lines().skip(1).filter(|l| !l.is_empty()) {
        let cells: Vec<&str> = line.split('\t').collect();
        let [at, form, factor, page, width, height, dops, _formula, own] = cells.as_slice() else { panic!("a row has nine columns: {line:?}") };
        if *page == "the master itself" {
            continue;
        }
        let (mut s, _dir) = world((1.0, drawing_of(page)), vec![held_master(at, form, factor)]);
        let id = id_of(&drop_at(&mut s, "Held", (5.0, 4.0)));
        let number = |text: &str| -> f64 { text.parse().unwrap_or_else(|_| panic!("not a number: {line:?}")) };
        let got = [read(&s, 1, id, "Width"), read(&s, 1, id, "Height"), read(&s, 1, id, "DropOnPageScale")];
        let want = [number(width), number(height), number(dops)];
        let holds = !inherits(doc(&s), id, "DropOnPageScale");
        let differs = got.iter().zip(want).any(|(got, want)| (got - want).abs() > 1.0e-6 * (1.0 + want.abs()));
        if differs || holds != (*own == "yes") {
            wrong.push(format!("{at} {form} {factor} on {page}: {got:?}, its own {holds}; want {want:?}, {own}"));
        }
        assert_eq!(check_session(&s), Ok(()));
    }
    assert!(wrong.is_empty(), "{} drops differ:\n{}", wrong.len(), wrong.join("\n"));
}

/// A rectangle of `width` by `height` millimetres drawn on page 1 of `s`, whose drawing is `drawing` units to a paper inch.
fn rectangle(s: &mut Session, (width, height): (f64, f64), drawing: f64) -> u32 {
    let paper = |mm: f64| mm / MM_PER_INCH / drawing;
    let points = json!([[1.0, 1.0], [1.0 + paper(width), 1.0 + paper(height)]]);
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": points})))
}

/// Pastes a rectangle of `size` millimetres, drawn on a page of `from`, on a second page of `to`. → the drawing, that page and the shape.
fn pasted(size: (f64, f64), from: &str, to: &str) -> (Session, u32, u32) {
    let mut s = metric();
    if from != "no scale" {
        scale_page(&mut s, 1, from);
    }
    let id = rectangle(&mut s, size, if from == "no scale" { 1.0 } else { drawing_of(from) });
    run(&mut s, "edit.copy", json!({"ids": [id], "page": 1}));
    let page = id_of(&run(&mut s, "page.add", json!({"name": "Other"})));
    scale_page(&mut s, page, to);
    let answer = run(&mut s, "edit.paste", json!({"page": page, "x": 3.0, "y": 3.0}));
    let id = answer["ids"][0].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap_or_else(|| panic!("nothing pasted: {answer}"));
    (s, page, id)
}

/// What a row of the drop table does: drops its master, or pastes its rectangle, on a page of the row's scale.
fn made(what: &str, page: &str) -> (Session, u32, u32) {
    let master = match what {
        "Soccer field, master 1:500" => "sport-fields-recreation.soccer-field",
        "Door, master 1:100" => "walls-shell-structure.door",
        "Rotary pump, master no scale" => "hvac-equipment.rotary-pump",
        "paste of 1000 x 500 mm from 1:500" => return pasted((1000.0, 500.0), "1:500", page),
        "paste of 100 x 50 mm from no scale" => return pasted((100.0, 50.0), "no scale", page),
        other => panic!("no such row: {other}"),
    };
    let mut s = metric();
    scale_page(&mut s, 1, page);
    let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 4.0, "y": 5.0, "snap": false})));
    (s, 1, id)
}

#[test]
fn every_drop_and_paste_of_the_drop_table_comes_at_its_size() {
    let mut wrong = Vec::new();
    for line in DROPS.lines().skip(1).filter(|l| !l.is_empty()) {
        let cells: Vec<&str> = line.split('\t').collect();
        let [what, page, width, height, factor] = cells.as_slice() else { panic!("a row has five columns: {line:?}") };
        let number = |text: &str| -> f64 { text.parse().unwrap_or_else(|_| panic!("not a number: {line:?}")) };
        let (s, on, id) = made(what, page);
        let got = [read(&s, on, id, "Width") * MM_PER_INCH, read(&s, on, id, "Height") * MM_PER_INCH, read(&s, on, id, "DropOnPageScale")];
        let want = [number(width), number(height), number(factor)];
        if got.iter().zip(want).any(|(got, want)| (got - want).abs() > 1.0e-3 * want.abs()) {
            wrong.push(format!("{what} on {page}: {got:?}; want {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{} differ:\n{}", wrong.len(), wrong.join("\n"));
}

/// A sheet that holds no `DrawingScaleType` has a scale when its two cells are not one to one: a drawing made by another program may say so.
#[test]
fn a_page_sheet_without_a_type_has_a_scale_when_its_cells_are_not_one_to_one() {
    // The page is a US one, so the field is the US master's: 80 by 110 yards, drawn at 1:480.
    for (drawing, size, factor) in [(50.0, (73_152.0, 100_584.0), 1.0), (1.0, (152.4, 209.55), 1.0 / 480.0)] {
        let (mut s, _dir) = world_from_file((1.0, drawing), vec![held_master("unscaled", "box", "-")]);
        let drop = json!({"master": "sport-fields-recreation.soccer-field", "page": 1, "x": 4.0, "y": 5.0, "snap": false});
        let id = id_of(&run(&mut s, "shape.drop", drop));
        assert_near("width", read(&s, 1, id, "Width") * MM_PER_INCH / size.0, 1.0);
        assert_near("height", read(&s, 1, id, "Height") * MM_PER_INCH / size.1, 1.0);
        assert_near("factor", read(&s, 1, id, "DropOnPageScale"), factor);
    }
}

/// A scaled master on a scaled page keeps its real size, however far apart the two scales are, at 1:24 on 1:240 and on 1:2.
#[test]
fn a_scaled_master_on_a_scaled_page_far_apart_keeps_its_real_size() {
    let table = master(1, "Table", &at_scale(0.5, 12.0), &shape(5, &format!("{LOOK}{}", box_cells(48.0, 30.0))));
    for page in [240.0, 2.0] {
        let (mut s, _dir) = world((1.0, page), vec![table.clone()]);
        let answer = drop_at(&mut s, "Table", (2.0, 2.0));
        let id = id_of(&answer);
        assert_near("width", read(&s, 1, id, "Width"), 48.0);
        assert_near("width on paper", answer["width"].as_f64().unwrap(), 48.0 / page);
        assert!(inherits(doc(&s), id, "Width") && answer.get("drop_on_page_scale").is_none(), "on 1:{page}: {answer}");
    }
}

/// A master at 1:1 whose sheet holds a type is a scaled one: it keeps its size on a scaled page of any scale.
#[test]
fn a_master_with_a_type_at_one_to_one_is_a_scaled_master() {
    let sheet = format!(r#"{}<Cell N="DrawingScaleType" V="4"/>"#, at_scale(1.0, 1.0));
    for page in [1.0, 50.0, 1000.0] {
        let typed = master(1, "Typed", &sheet, &shape(5, &format!("{LOOK}{}", box_cells(2.0, 1.0))));
        let (mut s, _dir) = world((1.0, page), vec![typed]);
        let id = id_of(&drop_at(&mut s, "Typed", (5.0, 4.0)));
        assert_near("width", read(&s, 1, id, "Width"), 2.0);
        assert!(inherits(doc(&s), id, "Width"), "on 1:{page}");
    }
}

/// A move by the page's tab keeps a real size between scaled pages, and a size on paper to a page without a scale.
#[test]
fn a_move_by_the_tab_follows_the_scales_as_a_paste_does() {
    for (target, size, factor) in [("1:50", (1000.0, 500.0), 1.0), ("1:5000", (1000.0, 500.0), 1.0), ("no scale (type 0)", (2.0, 1.0), 0.002)] {
        let mut s = metric();
        scale_page(&mut s, 1, "1:500");
        let id = rectangle(&mut s, (1000.0, 500.0), 500.0);
        let page = id_of(&run(&mut s, "page.add", json!({"name": "Other"})));
        scale_page(&mut s, page, target);
        let answer = run(&mut s, "shape.transfer_page", json!({"page": 1, "to": page, "ids": [id]}));
        let id = answer["ids"][0].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap_or_else(|| panic!("nothing moved: {answer}"));
        assert_near(&format!("width on {target}"), read(&s, page, id, "Width") * MM_PER_INCH / size.0, 1.0);
        assert_near(&format!("height on {target}"), read(&s, page, id, "Height") * MM_PER_INCH / size.1, 1.0);
        assert_near(&format!("factor on {target}"), read(&s, page, id, "DropOnPageScale"), factor);
    }
}

/// The window's outline says what the drop does, on a scale far from the master's too: the real size at the page's scale.
#[test]
fn the_preview_of_a_drop_says_the_size_the_drop_gives() {
    let mut s = metric();
    scale_page(&mut s, 1, "1:50");
    let field = find_master("sport-fields-recreation.soccer-field").unwrap();
    let ghost = drop_preview(doc(&s), 1, DropMaster::Stock(field), (5.0, 4.0)).expect("a preview");
    assert_near("width", ghost.width() * 50.0 * MM_PER_INCH / 73_000.0, 1.0);
    assert_near("height", ghost.height() * 50.0 * MM_PER_INCH / 100_000.0, 1.0);
}

/// A built-in master drawn at 1:1 has no scale: on a page at 1:10 it keeps its size on paper, as a pool and a UML class did.
#[test]
fn a_built_in_pool_and_class_on_1_to_10_keep_their_size_on_paper() {
    for master in ["bpmn.pool", "uml-class.class"] {
        let size = |page: &str| {
            let mut s = metric();
            scale_page(&mut s, 1, page);
            let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 4.0, "y": 5.0, "snap": false})));
            (read(&s, 1, id, "Width"), read(&s, 1, id, "Height"))
        };
        let (plain, scaled) = (size("no scale (type 0)"), size("1:10"));
        assert_near(&format!("{master} width"), scaled.0 / plain.0, 10.0);
        assert_near(&format!("{master} height"), scaled.1 / plain.1, 10.0);
    }
}
