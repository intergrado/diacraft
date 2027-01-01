//! The text blocks of the two Transmission Paths labels, of UML Activity's separator, of the website Form and of the FIFO lane: their words set the block, so a letter or a name stands over the point or the line on a US page and on a metric page, and after a save.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, Shape, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, typing_target, units_per_inch};
use diacraft_engine::stencil::{MasterSpec, Units, all_masters, ensure_master_in, find_master};
use diacraft_render::Renderer;
use diacraft_testkit::package::{MasterSpec as VsdMasterSpec, PageSpec, VsdxBuilder, shape as package_shape};
use kurbo::Point;
use serde_json::json;

use super::text_blocks::number;
use super::word_places::cell;
use crate::check_session;
use crate::draw::shapes::edit::{doc, id_of};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// Masters this change leaves: a block of no width that takes words, read from the tables (`ee-transmission-paths-classic.junction`,
/// `blocks-perspective.vanishing-point`, `pe-valves-fittings.general-joint`). `xfunc.separator` is a line with no width alone; what a person
/// drops is a phase as wide as its part of the lane, whose words stand in its band.
const NO_ROOM: [&str; 9] = [
    "blocks-perspective.vanishing-point",
    "dimensioning-engineering.centerline",
    "ee-telecom.marking-stage",
    "ee-telecom.switching-stage",
    "ee-transmission-paths-classic.junction",
    "gantt.milestone",
    "me-fluid-power-valve-assembly.junction-dot",
    "pe-valves-fittings.general-joint",
    "xfunc.separator",
];

const PAGE_KINDS: [&str; 2] = ["metric", "us"];
const LABELS: [&str; 2] = ["ee-transmission-paths.label", "ee-transmission-paths-classic.label"];
const SEPARATOR: &str = "uml-activity.separator";
const FORMS: [&str; 2] = ["conceptual-web-site.form", "value-stream.fifo-lane"];
const THREE_WORDS: &str = "One Two Three";
const TWO_LINES: &str = "One two\nThree four";
const FORM_HANDLE: &str = "Row_1";
const LANE_HANDLE: &str = "visSSTXT";
const SAVED: [&str; 3] = ["vsdx", "odg", "diacraft"];

/// The 28 masters of Walls, Shell and Structure whose US letters are 8 points.
const US_EIGHT_POINT_WALLS: [&str; 28] = [
    "walls-shell-structure.beam",
    "walls-shell-structure.bi-fold",
    "walls-shell-structure.by-pass",
    "walls-shell-structure.casement",
    "walls-shell-structure.circular-column",
    "walls-shell-structure.corner-pilaster",
    "walls-shell-structure.curtain-wall",
    "walls-shell-structure.curved-wall",
    "walls-shell-structure.door",
    "walls-shell-structure.double",
    "walls-shell-structure.double-bi-fold",
    "walls-shell-structure.double-hung",
    "walls-shell-structure.double-pocket",
    "walls-shell-structure.exterior-wall",
    "walls-shell-structure.garden-window",
    "walls-shell-structure.glider-window",
    "walls-shell-structure.opening",
    "walls-shell-structure.opposing",
    "walls-shell-structure.overhead-door",
    "walls-shell-structure.pilaster",
    "walls-shell-structure.pocket",
    "walls-shell-structure.rectangular-column",
    "walls-shell-structure.revolving",
    "walls-shell-structure.sliding-glass",
    "walls-shell-structure.uneven",
    "walls-shell-structure.wall",
    "walls-shell-structure.window",
    "walls-shell-structure.window-wall",
];

/// The first US identity of the Door of Walls, Shell and Structure that 0.3.0 wrote.
const OLD_US_DOOR_IDENTITY: &str = "{D1AC0282-0001-4000-8000-00000000000E}";

/// A new drawing of these units, its first page metric or US.
fn drawing(units: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": units}));
    s
}

fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|page| !page.background).unwrap().id
}

fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let page = page_of(s);
    id_of(&run(s, "shape.drop", json!({"master": master, "page": page, "x": x, "y": y, "snap": false})))
}

/// Where the shape's text line lies: its count, the middle of the first line in paper inches, and the em of its largest run.
fn laid_line(renderer: &mut Renderer, s: &Session, page: u32, id: u32) -> (usize, Point, f64) {
    let d = doc(s);
    let id = typing_target(d, page, id);
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("shape {id} is on page {page}"));
    let text = renderer.shape_text_at(d, page, &at).unwrap_or_else(|| panic!("shape {id} lays out text"));
    let lines = &text.laid.lines;
    let line = lines.first().unwrap_or_else(|| panic!("shape {id} has a line"));
    let size = line.runs.iter().map(|run| run.size).fold(0.0_f64, f64::max);
    let middle = text.to_paper * Point::new(line.x + line.width * 0.5, (line.top + line.bottom) * 0.5);
    (lines.len(), middle, size)
}

/// A shape's connection point in paper inches, on a page of any drawing scale.
fn paper_point(s: &Session, page: u32, id: u32) -> (f64, f64) {
    let d = doc(s);
    let k = units_per_inch(d, page);
    let at = connection_points(d, page, id).first().copied().unwrap_or_else(|| panic!("shape {id} has a point"));
    (at.x / k, at.y / k)
}

/// The em of the largest run of a shape's text line, in points.
fn letter_size_pt(renderer: &mut Renderer, s: &Session, page: u32, id: u32) -> f64 {
    let (lines, _, size) = laid_line(renderer, s, page, id);
    assert_eq!(lines, 1, "shape {id} has its words in {lines} lines, not one");
    size * 72.0
}

/// A number the resolver reads from the shape's cell `addr`.
fn resolved(s: &Session, page: u32, id: u32, addr: &CellAddr) -> f64 {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("shape {id} is on page {page}"));
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), addr).unwrap_or_else(|| panic!("shape {id} has no {addr:?}"));
    found
        .value
        .cell
        .and_then(|cell| cell.value.as_ref())
        .and_then(|value| value.number())
        .unwrap_or_else(|| panic!("shape {id} {addr:?} is no number"))
}

/// The size of the shape's first letter run, in points.
fn letter_cell_pt(s: &Session, page: u32, id: u32) -> f64 {
    resolved(s, page, id, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")) * 72.0
}

/// The shape's line weight, in points.
fn line_weight_pt(s: &Session, page: u32, id: u32) -> f64 {
    resolved(s, page, id, &CellAddr::direct("LineWeight")) * 72.0
}

/// Where the shape's first control handle is, in paper inches.
fn resize_handle(s: &mut Session, page: u32, id: u32) -> (f64, f64) {
    let controls = run(s, "shape.controls", json!({"id": id, "page": page}));
    let handle = controls["handles"].as_array().and_then(|handles| handles.first()).unwrap_or_else(|| panic!("shape {id} has a handle"));
    (
        handle["x"].as_f64().unwrap_or_else(|| panic!("shape {id}'s handle has x")),
        handle["y"].as_f64().unwrap_or_else(|| panic!("shape {id}'s handle has y")),
    )
}

/// Moves the shape's first control handle to `x`, `y` paper inches.
fn move_resize_handle(s: &mut Session, page: u32, id: u32, x: f64, y: f64) {
    run(s, "shape.move_control", json!({"id": id, "page": page, "row": "Row_1", "x": x, "y": y}));
}

/// How far the Resize Label handle stands from the point on drop, in paper inches.
fn drop_reach(label: &str) -> f64 {
    if label == LABELS[0] { 6.5 / 25.4 } else { 1.25 / 25.4 }
}

/// A shape's pin in paper inches of an unscaled page.
fn pin(s: &Session, page: u32, id: u32) -> (f64, f64) {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("shape {id} is on page {page}"));
    let resolver = Resolver::new(d);
    let x = cell(&resolver, &at, "PinX").unwrap_or_else(|| panic!("shape {id} has PinX"));
    let y = cell(&resolver, &at, "PinY").unwrap_or_else(|| panic!("shape {id} has PinY"));
    (x, y)
}

/// The middle of the shape's text block in paper inches, before its words are typed.
fn block_middle(renderer: &mut Renderer, s: &Session, page: u32, id: u32) -> (f64, f64) {
    let d = doc(s);
    let holder = typing_target(d, page, id);
    let at = d.find_shape(Owner::Page(page), holder).unwrap_or_else(|| panic!("shape {holder} is on page {page}"));
    let text = renderer.shape_text_at(d, page, &at).unwrap_or_else(|| panic!("shape {holder} lays out its block"));
    let middle = text.to_paper * Point::new(text.size.0 * 0.5, text.size.1 * 0.5);
    (middle.x, middle.y)
}

/// The lines of the shape's words, the top edge of their top line in paper inches, the em of the largest run, the height of the block and the height of one line.
fn words_metrics(renderer: &mut Renderer, s: &Session, page: u32, id: u32) -> (usize, f64, f64, f64, f64) {
    let d = doc(s);
    let holder = typing_target(d, page, id);
    let at = d.find_shape(Owner::Page(page), holder).unwrap_or_else(|| panic!("shape {holder} is on page {page}"));
    let text = renderer.shape_text_at(d, page, &at).unwrap_or_else(|| panic!("shape {holder} lays out its block"));
    let lines = &text.laid.lines;
    let size = lines.iter().flat_map(|line| line.runs.iter()).map(|run| run.size).fold(0.0_f64, f64::max);
    let top = lines.iter().map(|line| (text.to_paper * Point::new(line.x, line.top)).y).fold(f64::NEG_INFINITY, f64::max);
    let line_height = lines.first().map_or(0.0, |line| line.height);
    (lines.len(), top, size, text.size.1, line_height)
}

/// The formula of a direct cell of the shape's own sheet, or of the sheet it inherits from, as the resolver finds it.
fn cell_formula(s: &Session, page: u32, id: u32, name: &str) -> Option<String> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(page), id)?;
    let resolver = Resolver::new(d);
    resolver.resolve(&SheetRef::Shape(at), &CellAddr::direct(name))?.formula.cell.and_then(|cell| cell.formula.text()).map(str::to_owned)
}

fn control_formula(s: &Session, page: u32, id: u32, row: &str) -> Option<String> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(page), id)?;
    let resolver = Resolver::new(d);
    let addr = CellAddr::in_row("Control", None, RowKey::name(row), "Y");
    resolver.resolve(&SheetRef::Shape(at), &addr)?.formula.cell.and_then(|cell| cell.formula.text()).map(str::to_owned)
}

/// The place of the handle's Y cell in the shape's own frame.
fn control_y(s: &Session, page: u32, id: u32, row: &str) -> f64 {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("shape {id} is on page {page}"));
    let resolver = Resolver::new(d);
    let addr = CellAddr::in_row("Control", None, RowKey::name(row), "Y");
    let found = resolver.resolve(&SheetRef::Shape(at), &addr).unwrap_or_else(|| panic!("shape {id} has handle {row}"));
    found
        .value
        .cell
        .and_then(|cell| cell.value.as_ref())
        .and_then(|value| value.number())
        .unwrap_or_else(|| panic!("shape {id} handle {row} has a Y number"))
}

fn assert_over(renderer: &mut Renderer, s: &Session, page: u32, id: u32, point: (f64, f64), what: &str) {
    let (lines, middle, size) = laid_line(renderer, s, page, id);
    assert_eq!(lines, 1, "{what}: the words stand in {lines} lines, not one");
    let limit = 0.01 * size;
    let off = (middle.x - point.0).abs().max((middle.y - point.1).abs());
    assert!(off <= limit, "{what}: the middle of the words is {middle:?}, the point is {point:?}, off by {off} above the limit {limit}");
}

#[test]
fn the_label_t_stands_over_the_point_on_both_kinds_of_page() {
    let mut renderer = crate::support::untimed::renderer();
    for units in PAGE_KINDS {
        for label in LABELS {
            let mut s = drawing(units);
            let page = page_of(&s);
            let id = drop_at(&mut s, label, 5.0, 4.0);
            let point =
                connection_points(doc(&s), page, id).first().map(|at| (at.x, at.y)).unwrap_or_else(|| panic!("{label} ({units}) has a point"));
            assert_over(&mut renderer, &s, page, id, point, &format!("{label} ({units})"));
        }
    }
}

#[test]
fn a_ten_letter_label_stands_on_one_line_centred_on_the_point() {
    let mut renderer = crate::support::untimed::renderer();
    for units in PAGE_KINDS {
        for label in LABELS {
            let mut s = drawing(units);
            let page = page_of(&s);
            let id = drop_at(&mut s, label, 5.0, 4.0);
            let point =
                connection_points(doc(&s), page, id).first().map(|at| (at.x, at.y)).unwrap_or_else(|| panic!("{label} ({units}) has a point"));
            run(&mut s, "shape.set_text", json!({"id": id, "page": page, "text": "ABCDEFGHIJ"}));
            assert_over(&mut renderer, &s, page, id, point, &format!("{label} ({units}) with ten letters"));
        }
    }
}

#[test]
fn the_separator_words_stand_on_one_line_with_their_middle_on_the_line() {
    let mut renderer = crate::support::untimed::renderer();
    for units in PAGE_KINDS {
        let mut s = drawing(units);
        let page = page_of(&s);
        let id = drop_at(&mut s, SEPARATOR, 5.0, 4.0);
        let middle = pin(&s, page, id);
        assert_over(&mut renderer, &s, page, id, middle, &format!("{SEPARATOR} ({units}) with Phase"));
        run(&mut s, "shape.set_text", json!({"id": id, "page": page, "text": "One Two Three"}));
        assert_over(&mut renderer, &s, page, id, middle, &format!("{SEPARATOR} ({units}) with three words"));
    }
}

#[test]
fn the_form_and_fifo_lane_keep_three_words_on_one_line_where_the_block_was() {
    let mut renderer = crate::support::untimed::renderer();
    for units in PAGE_KINDS {
        for master in FORMS {
            let mut s = drawing(units);
            let page = page_of(&s);
            let id = drop_at(&mut s, master, 5.0, 4.0);
            let middle = block_middle(&mut renderer, &s, page, id);
            let holder = typing_target(doc(&s), page, id);
            run(&mut s, "shape.set_text", json!({"id": holder, "page": page, "text": THREE_WORDS}));
            assert_over(&mut renderer, &s, page, id, middle, &format!("{master} ({units}) with three words"));
        }
    }
}

#[test]
fn the_new_shapes_write_their_word_blocks() {
    for units in PAGE_KINDS {
        for (master, row, offset) in [(FORMS[0], FORM_HANDLE, 0.0138), (FORMS[1], LANE_HANDLE, 0.0)] {
            let mut s = drawing(units);
            let page = page_of(&s);
            let id = drop_at(&mut s, master, 5.0, 4.0);
            let holder = typing_target(doc(&s), page, id);
            let height_formula = cell_formula(&s, page, holder, "TxtHeight");
            let pin_formula = cell_formula(&s, page, holder, "TxtPinY");
            let control = control_formula(&s, page, id, row);
            let d = doc(&s);
            let at = d.find_shape(Owner::Page(page), holder).unwrap_or_else(|| panic!("shape {holder} is on page {page}"));
            let resolver = Resolver::new(d);
            let height = cell(&resolver, &at, "TxtHeight").unwrap_or_else(|| panic!("{master} ({units}) has a TxtHeight"));
            let pin = cell(&resolver, &at, "TxtPinY").unwrap_or_else(|| panic!("{master} ({units}) has a TxtPinY"));
            let y = control_y(&s, page, id, row);
            assert!(
                height_formula.as_deref().is_some_and(|formula| formula.contains("TEXTHEIGHT(TheText,TxtWidth)")),
                "{master} ({units}): TxtHeight is {height_formula:?}"
            );
            assert!(
                control.as_deref().is_some_and(|formula| formula.contains("TxtHeight*-0.5")),
                "{master} ({units}): Control.{row}.Y is {control:?}, TxtPinY {pin_formula:?}"
            );
            let want = -height * 0.5 - offset;
            for (what, got) in [("TxtPinY", pin), ("Control.Y", y)] {
                assert!(
                    (got - want).abs() <= 1e-9,
                    "{master} ({units}): {what} is {got}, want {want} from TxtHeight {height}; formula {control:?}, TxtPinY formula {pin_formula:?}"
                );
            }
        }
    }
}

#[test]
fn a_two_line_name_grows_down_from_the_first_line_on_both_kinds_of_page() {
    let mut renderer = crate::support::untimed::renderer();
    for units in PAGE_KINDS {
        for master in FORMS {
            let mut s = drawing(units);
            let page = page_of(&s);
            let id = drop_at(&mut s, master, 5.0, 4.0);
            let holder = typing_target(doc(&s), page, id);
            run(&mut s, "shape.set_text", json!({"id": holder, "page": page, "text": THREE_WORDS}));
            let (one_lines, top_one, size_one, _, _) = words_metrics(&mut renderer, &s, page, id);
            assert_eq!(one_lines, 1, "{master} ({units}): the one-line name stands in {one_lines} lines");
            run(&mut s, "shape.set_text", json!({"id": holder, "page": page, "text": TWO_LINES}));
            let (two_lines, top_two, size_two, _, _) = words_metrics(&mut renderer, &s, page, id);
            assert_eq!(two_lines, 2, "{master} ({units}): the two-line name stands in {two_lines} lines");
            let limit = 0.01 * size_one.max(size_two);
            let off = (top_two - top_one).abs();
            assert!(off <= limit, "{master} ({units}): the top edge of the words moves from {top_one} to {top_two} by {off} above the limit {limit}");
            let hits = super::words_clear::lines_through(&mut s, page, id).unwrap_or_else(|| panic!("{master} ({units}): the figure is not drawn"));
            assert!(hits.is_empty(), "{master} ({units}): a line lies over the words: {hits:?}");
        }
    }
}

#[test]
fn a_two_line_name_keeps_its_top_and_clearance_after_saving_and_opening_vsdx_odg_and_diacraft() {
    let mut renderer = crate::support::untimed::renderer();
    let dir = Dir::new();
    for units in PAGE_KINDS {
        for extension in SAVED {
            let mut s = drawing(units);
            let page = page_of(&s);
            let form = drop_at(&mut s, FORMS[0], 3.0, 4.0);
            let lane = drop_at(&mut s, FORMS[1], 7.0, 4.0);
            let holders = [typing_target(doc(&s), page, form), typing_target(doc(&s), page, lane)];
            for holder in holders {
                run(&mut s, "shape.set_text", json!({"id": holder, "page": page, "text": THREE_WORDS}));
            }
            let one = [words_metrics(&mut renderer, &s, page, form), words_metrics(&mut renderer, &s, page, lane)];
            for holder in holders {
                run(&mut s, "shape.set_text", json!({"id": holder, "page": page, "text": TWO_LINES}));
            }
            let before = [words_metrics(&mut renderer, &s, page, form), words_metrics(&mut renderer, &s, page, lane)];
            for (at, ((lines, top, size, _, _), (_, one_top, one_size, _, _))) in before.iter().zip(&one).enumerate() {
                assert_eq!(*lines, 2, "{units}.{extension}: shape {at} does not hold two lines");
                let limit = 0.01 * size.max(*one_size);
                let off = (top - one_top).abs();
                assert!(off <= limit, "{units}.{extension}: shape {at} moves its top from {one_top} to {top} by {off} above {limit}");
            }
            let path = dir.path(&format!("label-blocks-two-lines-{units}.{extension}"));
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut again = opened(&path);
            let page = page_of(&again);
            for (at, &id) in [form, lane].iter().enumerate() {
                let (lines, top, size, _, _) = words_metrics(&mut renderer, &again, page, id);
                let (_, want_top, _, _, _) = before[at];
                assert_eq!(lines, 2, "{units}.{extension}: shape {at} has {lines} lines after opening");
                let limit = 0.01 * size.max(before[at].2);
                let off = (top - want_top).abs();
                assert!(off <= limit, "{units}.{extension}: shape {at} moves its top from {want_top} to {top} by {off} above {limit}");
                let hits = super::words_clear::lines_through(&mut again, page, id)
                    .unwrap_or_else(|| panic!("{units}.{extension}: shape {at}: the figure is not drawn"));
                assert!(hits.is_empty(), "{units}.{extension}: shape {at}: a line lies over the words: {hits:?}");
            }
        }
    }
}

#[test]
fn with_no_words_the_block_is_one_empty_line_and_the_handle_stands_where_it_stood() {
    let mut renderer = crate::support::untimed::renderer();
    for units in PAGE_KINDS {
        for (master, row) in [(FORMS[0], FORM_HANDLE), (FORMS[1], LANE_HANDLE)] {
            let mut s = drawing(units);
            let page = page_of(&s);
            let id = drop_at(&mut s, master, 5.0, 4.0);
            let (lines, _, _, height, line_height) = words_metrics(&mut renderer, &s, page, id);
            assert_eq!(lines, 1, "{master} ({units}): the empty block lays {lines} lines");
            let limit = 0.01 * line_height;
            let off = (height - line_height).abs();
            assert!(off <= limit, "{master} ({units}): the empty block is {height} high, one empty line {line_height}, off by {off} above {limit}");
            let stood = control_y(&s, page, id, row);
            let holder = typing_target(doc(&s), page, id);
            run(&mut s, "shape.set_text", json!({"id": holder, "page": page, "text": THREE_WORDS}));
            let (_, _, size, _, _) = words_metrics(&mut renderer, &s, page, id);
            let limit = 0.01 * size;
            let moved = (control_y(&s, page, id, row) - stood).abs();
            assert!(moved <= limit, "{master} ({units}): the handle moves from {stood} by {moved} above {limit} with no words");
        }
    }
}

#[test]
fn a_moved_handle_stays_where_it_was_put_when_the_words_take_two_lines() {
    let mut renderer = crate::support::untimed::renderer();
    for units in PAGE_KINDS {
        for (master, row) in [(FORMS[0], FORM_HANDLE), (FORMS[1], LANE_HANDLE)] {
            let mut s = drawing(units);
            let page = page_of(&s);
            let id = drop_at(&mut s, master, 5.0, 4.0);
            run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": format!("Controls.{row}.Y"), "formula": "0.125 in"}));
            let put = control_y(&s, page, id, row);
            let holder = typing_target(doc(&s), page, id);
            run(&mut s, "shape.set_text", json!({"id": holder, "page": page, "text": TWO_LINES}));
            let now = control_y(&s, page, id, row);
            assert!((now - put).abs() <= 1e-9, "{master} ({units}): the moved handle goes from {put} to {now}");
            words_metrics(&mut renderer, &s, page, id);
        }
    }
}

#[test]
fn the_form_and_fifo_lane_keep_their_three_words_after_saving_and_opening_vsdx_odg_and_diacraft() {
    let mut renderer = crate::support::untimed::renderer();
    let dir = Dir::new();
    for units in PAGE_KINDS {
        for extension in SAVED {
            let mut s = drawing(units);
            let page = page_of(&s);
            let form = drop_at(&mut s, FORMS[0], 3.0, 4.0);
            let lane = drop_at(&mut s, FORMS[1], 7.0, 4.0);
            let points = [block_middle(&mut renderer, &s, page, form), block_middle(&mut renderer, &s, page, lane)];
            let holders = [typing_target(doc(&s), page, form), typing_target(doc(&s), page, lane)];
            for holder in holders {
                run(&mut s, "shape.set_text", json!({"id": holder, "page": page, "text": THREE_WORDS}));
            }
            let before = measures(&mut renderer, &s, page, [form, lane], &points, &format!("{units}.{extension} before"));
            let path = dir.path(&format!("label-blocks-words-{units}.{extension}"));
            run(&mut s, "file.save_as", json!({"path": path}));
            let again = opened(&path);
            let page = page_of(&again);
            let after = measures(&mut renderer, &again, page, [form, lane], &points, &format!("{units}.{extension} after"));
            for (at, ((lines0, middle0, size0), (lines1, middle1, size1))) in before.iter().zip(&after).enumerate() {
                assert_eq!(lines0, lines1, "{units}.{extension}: shape {at} changes its lines");
                let limit = 0.01 * size0.max(*size1);
                let off = (middle0.x - middle1.x).abs().max((middle0.y - middle1.y).abs());
                assert!(off <= limit, "{units}.{extension}: shape {at} moves from {middle0:?} to {middle1:?} by {off} above {limit}");
            }
        }
    }
}

#[test]
fn the_phase_of_a_dropped_separator_keeps_three_words_on_one_line() {
    let mut renderer = crate::support::untimed::renderer();
    for units in PAGE_KINDS {
        let mut s = drawing(units);
        let page = page_of(&s);
        drop_at(&mut s, "xfunc.swimlane", 5.0, 4.0);
        let phase = drop_at(&mut s, "xfunc.separator", 5.0, 4.0);
        run(&mut s, "shape.set_text", json!({"id": phase, "page": page, "text": THREE_WORDS}));
        let (lines, _, _) = laid_line(&mut renderer, &s, page, phase);
        assert_eq!(lines, 1, "xfunc.separator phase ({units}): the words stand in {lines} lines, not one");
    }
}

#[test]
fn the_labels_and_separator_write_their_word_blocks() {
    for units in [Units::Metric, Units::Us] {
        for label in LABELS {
            let shape = master_shape(label, units);
            for (name, formula) in [
                ("TxtPinX", "Width*0.5"),
                ("TxtPinY", "Height*0.5"),
                ("TxtWidth", "TEXTWIDTH(TheText)"),
                ("TxtHeight", "TEXTHEIGHT(TheText,TxtWidth)"),
                ("TxtLocPinX", "TxtWidth*0.5"),
                ("TxtLocPinY", "TxtHeight*0.5"),
            ] {
                let got = shape.sheet.cell(name).and_then(|cell| cell.formula.text());
                assert_eq!(got, Some(formula), "{label} ({}): {name}", units.word());
            }
            let width = shape.sheet.cell("TxtWidth").and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).unwrap_or(0.0);
            let height = shape.sheet.cell("TxtHeight").and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).unwrap_or(0.0);
            assert!(width > 0.0 && height > 0.0, "{label} ({}): the T's block is {width} by {height}", units.word());
        }
        let shape = master_shape(SEPARATOR, units);
        for (name, formula) in [
            ("TxtPinX", "Width*0.5"),
            ("TxtPinY", "Height*0.5"),
            ("TxtWidth", "TEXTWIDTH(TheText)"),
            ("TxtHeight", "Height*1"),
            ("TxtLocPinX", "TxtWidth*0.5"),
            ("TxtLocPinY", "TxtHeight*0.5"),
        ] {
            let got = shape.sheet.cell(name).and_then(|cell| cell.formula.text());
            assert_eq!(got, Some(formula), "{SEPARATOR} ({}): {name}", units.word());
        }
        let width = shape.sheet.cell("TxtWidth").and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).unwrap_or(0.0);
        assert!(width > 0.0, "{SEPARATOR} ({}): the block has width {width}", units.word());
        let ground = shape.sheet.cell("TextBkgnd").and_then(|cell| cell.value.as_ref()).and_then(|value| value.number());
        assert_eq!(ground, Some(2.0), "{SEPARATOR} ({}): its ground", units.word());
    }
}

/// The built master's top shape, in a document of these units.
fn master_shape(id: &str, units: Units) -> Shape {
    let spec = find_master(id).unwrap_or_else(|| panic!("no master {id}"));
    let mut doc = Document::empty();
    let master_id = ensure_master_in(&mut doc, spec, units).unwrap_or_else(|error| panic!("{id} ({}): {error:?}", units.word()));
    doc.master(master_id).and_then(|master| master.shapes.get(0).map(|shape| (**shape).clone())).unwrap_or_else(|| panic!("{id} has a top shape"))
}

#[test]
fn the_same_after_saving_and_opening_vsdx_odg_and_diacraft() {
    let mut renderer = crate::support::untimed::renderer();
    let dir = Dir::new();
    for units in PAGE_KINDS {
        for extension in SAVED {
            let mut s = drawing(units);
            let page = page_of(&s);
            let first = drop_at(&mut s, LABELS[0], 2.0, 3.0);
            let second = drop_at(&mut s, LABELS[1], 5.0, 3.0);
            run(&mut s, "shape.set_text", json!({"id": second, "page": page, "text": "ABCDEFGHIJ"}));
            let separator = drop_at(&mut s, SEPARATOR, 4.0, 4.0);
            let three = drop_at(&mut s, SEPARATOR, 7.0, 4.0);
            run(&mut s, "shape.set_text", json!({"id": three, "page": page, "text": "One Two Three"}));
            let points = [
                connection_points(doc(&s), page, first).first().map(|at| (at.x, at.y)).unwrap(),
                connection_points(doc(&s), page, second).first().map(|at| (at.x, at.y)).unwrap(),
                pin(&s, page, separator),
                pin(&s, page, three),
            ];
            let before = measures(&mut renderer, &s, page, [first, second, separator, three], &points, &format!("{units}.{extension} before"));
            let path = dir.path(&format!("label-blocks-{units}.{extension}"));
            run(&mut s, "file.save_as", json!({"path": path}));
            let again = opened(&path);
            let page = page_of(&again);
            let after = measures(&mut renderer, &again, page, [first, second, separator, three], &points, &format!("{units}.{extension} after"));
            for (at, ((lines0, middle0, size0), (lines1, middle1, size1))) in before.iter().zip(&after).enumerate() {
                assert_eq!(lines0, lines1, "{units}.{extension}: shape {at} changes its lines");
                let limit = 0.01 * size0.max(*size1);
                let off = (middle0.x - middle1.x).abs().max((middle0.y - middle1.y).abs());
                assert!(off <= limit, "{units}.{extension}: shape {at} moves from {middle0:?} to {middle1:?} by {off} above {limit}");
            }
        }
    }
}

fn measures<const N: usize>(
    renderer: &mut Renderer,
    s: &Session,
    page: u32,
    ids: [u32; N],
    points: &[(f64, f64); N],
    what: &str,
) -> Vec<(usize, Point, f64)> {
    let mut out = Vec::new();
    for (at, (&id, &point)) in ids.iter().zip(points).enumerate() {
        assert_over(renderer, s, page, id, point, &format!("{what}, shape {at}"));
        out.push(laid_line(renderer, s, page, id));
    }
    out
}

fn check_narrow_block(id: &str, units: Units, at: &ShapeRef, shape: &Shape, resolver: &Resolver<'_>, wrong: &mut Vec<String>) {
    let Some(narrow) = shape.sheet.cell("TxtWidth") else { return };
    let width = narrow.value.as_ref().and_then(|value| value.number()).unwrap_or(0.0);
    if width > 0.0 {
        return;
    }
    if number(resolver, at, "HideText") != 0.0 {
        return;
    }
    let shows = shape.text.is_some();
    let takes = number(resolver, at, "LockTextEdit") == 0.0;
    if !shows && !takes {
        return;
    }
    let by_words = narrow.formula.text().is_some_and(|formula| formula.contains("TEXTWIDTH(TheText)"));
    if by_words || NO_ROOM.contains(&id) {
        return;
    }
    wrong.push(format!("{id} ({}): its block has width {width}, with formula {:?}", units.word(), narrow.formula.text()));
}

#[test]
fn every_master_whose_block_has_no_width_goes_by_the_words() {
    let mut wrong = Vec::new();
    let mut looked = 0_usize;
    for spec in all_masters() {
        for units in [Units::Us, Units::Metric] {
            let mut doc = Document::empty();
            let master_id = ensure_master_in(&mut doc, spec, units).unwrap_or_else(|error| panic!("{} ({}): {error:?}", spec.id, units.word()));
            let Some(master) = doc.master(master_id) else {
                wrong.push(format!("{} ({}): the master {master_id} is missing after its build", spec.id, units.word()));
                continue;
            };
            let resolver = Resolver::new(&doc);
            let mut work: Vec<(ShapeRef, &Shape)> = master
                .shapes
                .iter()
                .enumerate()
                .filter_map(|(at, shape)| u32::try_from(at).ok().map(|at| (ShapeRef::top(Owner::Master(master_id), at), &**shape)))
                .collect();
            while let Some((at, shape)) = work.pop() {
                looked += 1;
                check_narrow_block(spec.id, units, &at, shape, &resolver, &mut wrong);
                for (place, child) in shape.children.iter().enumerate() {
                    if let Ok(place) = u32::try_from(place) {
                        work.push((at.child(place), &**child));
                    }
                }
            }
        }
    }
    assert!(looked > 1000, "the sweep looked at {looked} shapes");
    assert!(wrong.is_empty(), "{} masters whose block has no width and does not go by the words:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_labels_drop_at_their_letter_sizes_and_the_current_ones_line_is_1_474_pt() {
    let mut renderer = crate::support::untimed::renderer();
    for units in PAGE_KINDS {
        for label in LABELS {
            let mut s = drawing(units);
            let page = page_of(&s);
            let id = drop_at(&mut s, label, 5.0, 4.0);
            let what = format!("{label} ({units}) at drop");
            let want_letters = if label == LABELS[0] { 31.2 } else { 6.0 };
            assert!(
                (letter_cell_pt(&s, page, id) - want_letters).abs() < 1e-3,
                "{what}: the letters are {} pt, want {want_letters}",
                letter_cell_pt(&s, page, id)
            );
            assert!((letter_size_pt(&mut renderer, &s, page, id) - want_letters).abs() < 1e-3, "{what}: the drawn letters are not {want_letters} pt");
            let want_line = if label == LABELS[0] { 1.4740157 } else { 0.24 };
            assert!(
                (line_weight_pt(&s, page, id) - want_line).abs() < 1e-4,
                "{what}: the line is {} pt, want {want_line}",
                line_weight_pt(&s, page, id)
            );
            assert_over(&mut renderer, &s, page, id, paper_point(&s, page, id), &what);
        }
    }
}

#[test]
fn the_resize_label_handle_sizes_the_letters_and_the_line_on_metric_us_and_scaled_pages() {
    let mut renderer = crate::support::untimed::renderer();
    for (units, drawing_scale) in [("metric", None), ("us", None), ("metric", Some(100.0))] {
        for label in LABELS {
            let mut s = drawing(units);
            let page = page_of(&s);
            if let Some(k) = drawing_scale {
                run(&mut s, "page.scale", json!({"page": page, "paper": 1.0, "drawing": k}));
            }
            let id = drop_at(&mut s, label, 5.0, 4.0);
            let what = format!("{label} ({units}, scale {drawing_scale:?})");
            let point = paper_point(&s, page, id);
            let reach = drop_reach(label);
            let dropped_letters = letter_cell_pt(&s, page, id);
            let dropped_em = letter_size_pt(&mut renderer, &s, page, id);
            let dropped_line = line_weight_pt(&s, page, id);
            assert_over(&mut renderer, &s, page, id, point, &format!("{what} dropped"));
            move_resize_handle(&mut s, page, id, point.0 + 2.0 * reach, point.1);
            let twice_letters = letter_cell_pt(&s, page, id);
            let twice_em = letter_size_pt(&mut renderer, &s, page, id);
            assert!((twice_letters - 2.0 * dropped_letters).abs() < 1e-3, "{what}: the letters are {twice_letters} pt, not twice {dropped_letters}");
            assert!((twice_em - 2.0 * dropped_em).abs() < 1e-3, "{what}: the drawn letters are {twice_em} pt, not twice {dropped_em}");
            let twice_line = line_weight_pt(&s, page, id);
            let want_line = if label == LABELS[0] { 2.0 * dropped_line } else { dropped_line };
            assert!((twice_line - want_line).abs() < 1e-3, "{what}: the line is {twice_line} pt, want {want_line}");
            assert_over(&mut renderer, &s, page, id, point, &format!("{what} with the handle twice as far"));
            move_resize_handle(&mut s, page, id, point.0, point.1);
            let point_letters = letter_cell_pt(&s, page, id);
            let point_em = letter_size_pt(&mut renderer, &s, page, id);
            assert!((point_letters - 1.0).abs() < 1e-3, "{what}: the letters are {point_letters} pt at the point, want 1");
            assert!((point_em - 1.0).abs() < 1e-3, "{what}: the drawn letters are {point_em} pt at the point, want 1");
            assert!(
                (line_weight_pt(&s, page, id) - 0.24).abs() < 1e-3,
                "{what}: the line at the point is {} pt, want 0.24",
                line_weight_pt(&s, page, id)
            );
            assert_eq!(check_session(&s), Ok(()), "{what}: the handle at the point");
            assert_over(&mut renderer, &s, page, id, point, &format!("{what} with the handle at the point"));
        }
    }
}

#[test]
fn one_undo_brings_the_letter_size_and_the_line_weight_back() {
    let mut renderer = crate::support::untimed::renderer();
    for units in PAGE_KINDS {
        for label in LABELS {
            let mut s = drawing(units);
            let page = page_of(&s);
            let id = drop_at(&mut s, label, 5.0, 4.0);
            let point = paper_point(&s, page, id);
            let reach = drop_reach(label);
            let letters = letter_cell_pt(&s, page, id);
            let em = letter_size_pt(&mut renderer, &s, page, id);
            let line = line_weight_pt(&s, page, id);
            move_resize_handle(&mut s, page, id, point.0 + 2.0 * reach, point.1);
            assert!((letter_cell_pt(&s, page, id) - 2.0 * letters).abs() < 1e-3, "{label} ({units}): moved");
            run(&mut s, "edit.undo", json!({}));
            let what = format!("{label} ({units}) after one undo");
            assert!(
                (letter_cell_pt(&s, page, id) - letters).abs() < 1e-3,
                "{what}: the letters are {} pt, want {letters}",
                letter_cell_pt(&s, page, id)
            );
            assert!((letter_size_pt(&mut renderer, &s, page, id) - em).abs() < 1e-3, "{what}: the drawn letters are not {em} pt");
            assert!((line_weight_pt(&s, page, id) - line).abs() < 1e-3, "{what}: the line is {} pt, want {line}", line_weight_pt(&s, page, id));
            assert_eq!(check_session(&s), Ok(()), "{what}");
        }
    }
}

#[test]
fn the_resize_label_handle_survives_saving_and_opening_vsdx_odg_and_diacraft() {
    let mut renderer = crate::support::untimed::renderer();
    let dir = Dir::new();
    for units in PAGE_KINDS {
        for extension in SAVED {
            let mut s = drawing(units);
            let page = page_of(&s);
            let ids = [drop_at(&mut s, LABELS[0], 2.0, 3.0), drop_at(&mut s, LABELS[1], 5.0, 3.0)];
            let points = [paper_point(&s, page, ids[0]), paper_point(&s, page, ids[1])];
            for (at, label) in LABELS.iter().enumerate() {
                move_resize_handle(&mut s, page, ids[at], points[at].0 + 2.0 * drop_reach(label), points[at].1);
            }
            let before: Vec<(f64, f64)> =
                ids.iter().map(|id| (letter_cell_pt(&s, page, *id), letter_size_pt(&mut renderer, &s, page, *id))).collect();
            let path = dir.path(&format!("label-handle-{units}.{extension}"));
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut again = opened(&path);
            let page_again = page_of(&again);
            for (at, id) in ids.iter().copied().enumerate() {
                let what = format!("{} ({units}.{extension})", LABELS[at]);
                let cell = letter_cell_pt(&again, page_again, id);
                let em = letter_size_pt(&mut renderer, &again, page_again, id);
                assert!((cell - before[at].0).abs() < 1e-3, "{what}: the letters are {cell} pt after opening, were {} pt", before[at].0);
                assert!((em - before[at].1).abs() < 1e-3, "{what}: the drawn letters are {em} pt after opening, were {} pt", before[at].1);
                assert_over(&mut renderer, &again, page_again, id, points[at], &format!("{what} after opening"));
                if extension != "odg" {
                    let (hx, hy) = resize_handle(&mut again, page_again, id);
                    let reached = 2.0 * drop_reach(LABELS[at]);
                    assert!(
                        (hx - (points[at].0 + reached)).abs() < 0.004 && (hy - points[at].1).abs() < 0.004,
                        "{what}: the handle after opening is at ({hx}, {hy}), want ({}, {})",
                        points[at].0 + reached,
                        points[at].1
                    );
                    move_resize_handle(&mut again, page_again, id, points[at].0 + 4.0 * drop_reach(LABELS[at]), points[at].1);
                    let twice = letter_cell_pt(&again, page_again, id);
                    assert!((twice - 2.0 * cell).abs() < 1e-3, "{what}: the handle moved the letters to {twice} pt, want twice {cell} pt");
                    assert_over(&mut renderer, &again, page_again, id, points[at], &format!("{what} after opening and moving the handle"));
                    assert_eq!(check_session(&again), Ok(()), "{what}: after moving the handle");
                }
            }
        }
    }
}

/// The size of the letters of the top shape of `spec` built for `units`, in points.
fn master_letter_pt(spec: &MasterSpec, units: Units) -> Option<f64> {
    let mut doc = Document::empty();
    let id = ensure_master_in(&mut doc, spec, units).ok()?;
    let at = ShapeRef::top(Owner::Master(id), 0);
    let found = Resolver::new(&doc).resolve(&SheetRef::Shape(at), &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"))?;
    found.value.cell?.value.as_ref()?.number().map(|size| size * 72.0)
}

/// The height of the words' block and its middle, in paper inches, of the dropped shape `id`.
fn block_inches(s: &Session, page: u32, id: u32, k: f64) -> (f64, f64) {
    (resolved(s, page, id, &CellAddr::direct("TxtHeight")) / k, resolved(s, page, id, &CellAddr::direct("TxtPinY")) / k)
}

#[test]
fn the_words_of_a_us_wall_door_are_eight_points_and_one_line_below_it() {
    let mut renderer = crate::support::untimed::renderer();
    for (master, units, points, high, middle) in [
        ("walls-shell-structure.door", "us", 8.0, 17.6 / 72.0, -17.6 / 144.0),
        ("walls-shell-structure.door", "metric", 12.0, 22.4 / 72.0, -22.4 / 144.0),
        ("walls-doors-windows.door", "us", 12.0, 22.4 / 72.0, -22.4 / 144.0),
        ("walls-doors-windows.door", "metric", 12.0, 22.4 / 72.0, -22.4 / 144.0),
        ("walls-shell-structure.slab", "us", 12.0, 22.4 / 72.0, -22.4 / 144.0),
        ("walls-shell-structure.slab", "metric", 12.0, 22.4 / 72.0, -22.4 / 144.0),
    ] {
        let mut s = drawing(units);
        let page = page_of(&s);
        let id = drop_at(&mut s, master, 5.0, 4.0);
        run(&mut s, "shape.set_text", json!({"id": id, "page": page, "text": "Word"}));
        let what = format!("{master} ({units})");
        let size = letter_cell_pt(&s, page, id);
        assert!((size - points).abs() < 1e-3, "{what}: the letters are {size} pt, want {points} pt");
        let drawn = letter_size_pt(&mut renderer, &s, page, id);
        assert!((drawn - points).abs() < 1e-3, "{what}: the drawn letters are {drawn} pt, want {points} pt");
        let k = units_per_inch(doc(&s), page);
        let (height, pin) = block_inches(&s, page, id, k);
        assert!((height - high).abs() < 0.003, "{what}: the block is {height} in high, want {high} in");
        assert!((pin - middle).abs() < 0.003, "{what}: the middle of the block is {pin} in, want {middle} in");
        let (_, _, _, laid_height, _) = words_metrics(&mut renderer, &s, page, id);
        assert!((laid_height - high).abs() < 0.003, "{what}: the drawn block is {laid_height} in high, want {high} in");
    }
}

#[test]
fn the_us_letters_of_the_wall_stencil_are_eight_points_for_the_twenty_eight_and_as_before_for_the_rest() {
    let mut looked = 0;
    for spec in all_masters().filter(|spec| spec.id.starts_with("walls-shell-structure.")) {
        looked += 1;
        let metric = master_letter_pt(spec, Units::Metric);
        let us = master_letter_pt(spec, Units::Us);
        if US_EIGHT_POINT_WALLS.contains(&spec.id) {
            assert!((metric.unwrap_or(-1.0) - 12.0).abs() < 1e-3, "{} (metric): the letters are {metric:?} pt, want 12 pt", spec.id);
            assert!((us.unwrap_or(-1.0) - 8.0).abs() < 1e-3, "{} (us): the letters are {us:?} pt, want 8 pt", spec.id);
        } else {
            assert_eq!(us, metric, "{}: the US letters differ from the metric ones", spec.id);
        }
    }
    assert_eq!(looked, 41, "every master of the stencil was looked at");
}

#[test]
fn a_us_wall_door_at_another_scale_holds_its_words_after_a_larger_second_word_and_saving() {
    let mut renderer = crate::support::untimed::renderer();
    let dir = Dir::new();
    for extension in SAVED {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"units": "us"}));
        let page = page_of(&s);
        run(&mut s, "page.scale", json!({"page": page, "paper": 0.25, "paper_unit": "in", "drawing": 12.0, "drawing_unit": "in"}));
        let id = drop_at(&mut s, "walls-shell-structure.door", 4.0, 4.0);
        run(&mut s, "shape.set_text", json!({"id": id, "page": page, "text": "One Two", "formats": [{"start": 4, "end": 7, "size": 14}]}));
        let what = format!("walls-shell-structure.door ({extension})");
        assert!((letter_cell_pt(&s, page, id) - 8.0).abs() < 1e-3, "{what}: the first letters are {} pt", letter_cell_pt(&s, page, id));
        let (lines, _, drawn) = laid_line(&mut renderer, &s, page, id);
        assert_eq!(lines, 1, "{what}: the words stand in {lines} lines");
        assert!((drawn * 72.0 - 14.0).abs() < 1e-3, "{what}: the larger letters are {} pt, want 14 pt", drawn * 72.0);
        let k = units_per_inch(doc(&s), page);
        let before = block_inches(&s, page, id, k);
        assert!((before.0 - 24.8 / 72.0).abs() < 0.003, "{what}: the block is {} in high, want {} in", before.0, 24.8 / 72.0);
        assert!((before.1 + 24.8 / 144.0).abs() < 0.003, "{what}: the middle is {} in, want {} in", before.1, -24.8 / 144.0);
        let path = dir.path(&format!("wall-door-us-other-scale.{extension}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let again = opened(&path);
        let page_again = page_of(&again);
        let k_again = units_per_inch(doc(&again), page_again);
        let after = block_inches(&again, page_again, id, k_again);
        assert!((after.0 - before.0).abs() < 0.003, "{what}: the block is {} in high after opening, was {}", after.0, before.0);
        assert!((after.1 - before.1).abs() < 0.003, "{what}: the middle is {} in after opening, was {}", after.1, before.1);
        assert!(
            (letter_cell_pt(&again, page_again, id) - 8.0).abs() < 1e-2,
            "{what}: the letters are {} pt after opening",
            letter_cell_pt(&again, page_again, id)
        );
        let (lines, _, drawn) = laid_line(&mut renderer, &again, page_again, id);
        assert_eq!(lines, 1, "{what}: the words stand in {lines} lines after opening");
        assert!((drawn * 72.0 - 14.0).abs() < 1e-2, "{what}: the larger letters are {} pt after opening", drawn * 72.0);
    }
}

/// A drawing of 0.3.0 with a Door of a US page, holding its 12-point letters and its old identity.
fn old_us_door_drawing() -> Vec<u8> {
    let cells = r#"<Cell N="PinX" V="4"/><Cell N="PinY" V="4"/><Cell N="Width" V="0.3125"/><Cell N="Height" V="0.0625"/><Cell N="LocPinX" V="0.15625" F="Width*0.5"/><Cell N="LocPinY" V="0.03125" F="Height*0.5"/><Cell N="TxtPinX" V="0.15625" F="Width*0.5"/><Cell N="TxtPinY" V="-0.1556" F="Height*-2.4888"/><Cell N="TxtWidth" V="0.098" F="MAX(TEXTWIDTH(TheText),Width*0.313548889)"/><Cell N="TxtHeight" V="0.3111" F="MAX(TEXTHEIGHT(TheText,TxtWidth),Height*4.9776)"/><Cell N="TxtLocPinX" V="0.049" F="TxtWidth*0.5"/><Cell N="TxtLocPinY" V="0.1556" F="TxtHeight*0.5"/><Section N="Character"><Row IX="0"><Cell N="Size" V="0.1666666666666667" U="PT"/></Row></Section><Text>Old door</Text>"#;
    let master = VsdMasterSpec::new(1, "Door")
        .attrs(&format!(r#" UniqueID="{OLD_US_DOOR_IDENTITY}" BaseID="{OLD_US_DOOR_IDENTITY}""#))
        .shapes(&package_shape(5, cells));
    let instance = r#"<Shape ID="1" Type="Shape" Master="1"><Cell N="PinX" V="4"/><Cell N="PinY" V="4"/></Shape>"#;
    VsdxBuilder::new().master(master).page(PageSpec::new(0, "Page-1").shapes(instance)).build()
}

#[test]
fn a_drawing_of_the_older_release_keeps_its_twelve_point_wall_door() {
    let dir = Dir::new();
    let path = dir.write("old-wall-door.vsdx", &old_us_door_drawing());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let page = page_of(&s);
    let old = letter_cell_pt(&s, page, 1);
    assert!((old - 12.0).abs() < 1e-3, "the old door keeps its letters: {old} pt, want 12 pt");
    let id = drop_at(&mut s, "walls-shell-structure.door", 6.0, 4.0);
    let fresh = letter_cell_pt(&s, page, id);
    assert!((fresh - 8.0).abs() < 1e-3, "the door dropped into the old drawing has {fresh} pt letters, want 8 pt");
    assert!((letter_cell_pt(&s, page, 1) - 12.0).abs() < 1e-3, "the old door still has its 12-point letters");
    assert_eq!(s.document().unwrap().masters.len(), 2, "the new master stands beside the old one");
}
