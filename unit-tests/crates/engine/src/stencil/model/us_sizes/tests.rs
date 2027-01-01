use std::collections::BTreeSet;

use diacraft_doc::{CellAddr, Lookup, RowKey, Value};

use super::*;
use crate::stencil::store::BASIC_SET;
use crate::stencil::{MasterSpec, Units, build_master_in, catalogue, find_any, stencils};
use crate::test_support::us_sizes::declare;

macro_rules! shards {
    ($check:ident: $($name:ident => $n:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                $check($n);
            }
        )*
    };
}

shards!(metric_builds_are_as_they_were: a_metric_build_is_as_it_was_0 => 0, a_metric_build_is_as_it_was_1 => 1, a_metric_build_is_as_it_was_2 => 2, a_metric_build_is_as_it_was_3 => 3);
shards!(places_outside_the_box_are_as_read: what_stands_outside_the_box_is_where_it_was_read_0 => 0, what_stands_outside_the_box_is_where_it_was_read_1 => 1, what_stands_outside_the_box_is_where_it_was_read_2 => 2, what_stands_outside_the_box_is_where_it_was_read_3 => 3);

/// The scaled masters whose US size on paper is more than five times their metric one, or less than a fifth of it, and why that is right.
const FAR_FROM_THE_METRIC_SIZE: [(&str, &str); 8] = [
    ("garden-accessories-classic.chain-link-fence", "2 in thick where the metric one is 10 mm, as thin as a line"),
    ("garden-accessories-classic.chain-link-gate", "2 in thick where the metric one is 10 mm, as thin as a line"),
    ("garden-accessories.chain-link-fence", "2 in thick where the metric one is 10 mm, as thin as a line"),
    ("space-plan-resources.asset-report", "a report has no drawing scale on a US page and 1:100 on a metric one"),
    ("space-plan-resources.move-report", "a report has no drawing scale on a US page and 1:100 on a metric one"),
    ("space-plan-resources.space-report", "a report has no drawing scale on a US page and 1:100 on a metric one"),
    ("walls-shell-structure.door-schedule", "a report has no drawing scale on a US page and 1:100 on a metric one"),
    ("walls-shell-structure.window-schedule", "a report has no drawing scale on a US page and 1:100 on a metric one"),
];

/// The callouts and lines whose width is the way from their begin to their end, as they were read on a US page: that way, across and up, and the height, in inches of the drawing.
const READ_LINES: [(&str, (f64, f64), f64); 7] = [
    ("crime-scene-indoor.callout", (-84.0, -81.0), 60.0),
    ("crime-scene-outdoor.callout", (-108.0, -96.0), 24.0),
    ("hvac-ductwork.flexible-duct", (60.0, 60.0), 60.0),
    ("planting-classic.plant-callout", (72.0, 48.0), 48.0),
    ("planting.plant-callout", (72.0, 48.0), 48.0),
    ("walls-doors-windows.callout", (60.0, 34.0), 61.0),
    // Its height is the rise of its ends, which goes down.
    ("walls-shell-structure.grid-line", (0.0, -37.24), -37.24),
];

/// What stands outside the box of a US master, as it was read on a US page: the master, what it is and its place in inches on paper.
const OUTSIDE: &str = include_str!("outside.tsv");

/// The master whose handle stands at the middle of its words, which grow down from its line: half a line of its letters below it, and a line is not as high in every font.
const BY_ITS_WORDS: &str = "value-stream.fifo-lane";

/// The tests that share the sweep over all rows, so that they run beside each other.
const SHARDS: usize = 4;

/// Every row of the program: the basic set's, then the rest.
fn all() -> impl Iterator<Item = &'static (&'static str, UsSize)> {
    rows::BASIC.iter().chain(rows::REST)
}

/// The master `id` as the tables define it, with no index.
fn table_spec(id: &str) -> &'static MasterSpec {
    catalogue::table_spec(id).unwrap_or_else(|| panic!("{id} is no master of the tables"))
}

#[test]
fn a_row_is_found_by_the_id_of_its_master() {
    for part in [rows::BASIC, rows::REST] {
        assert!(part.windows(2).all(|pair| pair[0].0 < pair[1].0), "the rows stand in the order of the ids");
    }
    for (id, row) in all() {
        assert_eq!(of(id), Some(row), "{id}");
        assert!(find_any(id).is_some(), "{id} is a master");
    }
    assert_eq!(of("no-stencil.no-master"), None);
}

/// A program without the tables builds the basic set, so it needs those rows and no other.
#[test]
fn the_rows_every_program_holds_are_those_of_the_basic_set() {
    let basic: BTreeSet<&str> = catalogue::with_tables(|| {
        stencils().iter().filter(|stencil| BASIC_SET.contains(&stencil.id)).flat_map(|stencil| stencil.masters()).map(|master| master.id).collect()
    });
    for (id, _) in rows::BASIC {
        assert!(basic.contains(id), "{id} is in no stencil of the basic set");
    }
    for (id, _) in rows::REST {
        assert!(!basic.contains(id), "{id} is in the basic set, and a program without the tables would not know its US size");
    }
}

#[test]
fn a_length_of_a_row_is_a_length_and_a_line_runs_as_long_as_it_is() {
    for (id, row) in all() {
        assert!(row.width.is_finite() && row.width >= 0.0 && row.height.is_none_or(|high| high.is_finite() && high >= 0.0), "{id}");
        assert!(row.scale.0 > 0.0 && row.scale.1 >= row.scale.0, "{id}: {:?}", row.scale);
        assert_eq!(row.run.is_some(), table_spec(id).look().is_some(), "{id}: a line has a run, and nothing else has one");
        if let Some((across, up)) = row.run {
            assert!((across.hypot(up) - row.width).abs() < 1.0e-6, "{id}: {across}, {up} is not {} long", row.width);
        }
    }
}

/// The side of the metric master on paper against that of the US one, the one further apart: 1 where they are the same. A line of no thickness says nothing of its height.
fn times_apart(id: &str, row: &UsSize) -> f64 {
    let spec = table_spec(id);
    let (width, height) = spec.size_in(Units::Metric);
    let (metric, us) = (spec.master_scale(Units::Metric).denominator(), row.scale.1 / row.scale.0);
    let sides = [(width / metric, row.width / us), (height / metric, row.height.unwrap_or(0.0) / us)];
    sides.into_iter().filter(|(a, b)| a.abs() > 1e-6 && b.abs() > 1e-6).map(|(a, b)| (a / b).abs().max((b / a).abs())).fold(1.0, f64::max)
}

/// **A master that is drawn at the size of the real thing on every page shows that size on a page without a scale, and it is no size on paper**: times the scale it makes an elevator of 576 feet. The metric
/// twin tells it, for a door and an office chair are about as large on the paper of either page.
#[test]
fn a_scaled_master_is_about_as_large_on_paper_as_its_metric_twin() {
    let scaled = |id: &str, row: &UsSize| row.scale.1 > row.scale.0 * 1.001 || !table_spec(id).master_scale(Units::Metric).is_one();
    let far: Vec<&str> = all().filter(|(id, row)| scaled(id, row) && times_apart(id, row) > 5.0).map(|(id, _)| *id).collect();
    assert_eq!(
        far,
        FAR_FROM_THE_METRIC_SIZE.map(|(id, _)| id),
        "a size on paper more than five times off: the reading is none on paper, or the list says why it is right"
    );
    // The bend that was read at 30 in on a page without a scale, as a row that takes this for its size on paper.
    let read = UsSize { width: 2880.0, height: Some(2880.0), run: None, scale: (0.125, 12.0) };
    assert!(times_apart("hvac-ductwork.variable-bend", &read) > 90.0);
}

/// The size, the scale and the identity a master has with a row, in place of whatever its family says.
#[test]
fn a_row_gives_the_us_size_and_a_metric_page_is_as_it_was() {
    let pentagon = table_spec("pentagon");
    let (before, one) = {
        let _none = declare("pentagon", None);
        (build_master_in(pentagon, 1, Units::Metric), pentagon.guid())
    };
    let _row = declare("pentagon", Some(UsSize { width: 30.0, height: Some(6.0), run: None, scale: (0.125, 12.0) }));
    assert_eq!(pentagon.size_in(Units::Us), (30.0, 6.0));
    assert_eq!(pentagon.size_in(Units::Metric), (pentagon.width, pentagon.height));
    let us = build_master_in(pentagon, 1, Units::Us);
    let cell = |name: &str| us.sheet.cell(name).unwrap().value.as_ref().unwrap().number().unwrap();
    assert_eq!((cell("PageScale"), cell("DrawingScale"), cell("PageWidth"), cell("PageHeight")), (0.125, 12.0, 30.0, 6.0));
    let metric = build_master_in(pentagon, 1, Units::Metric);
    assert_eq!((metric.unique_id.as_ref(), metric.raw.get("BaseID")), (before.unique_id.as_ref(), before.raw.get("BaseID")));
    assert_eq!(metric.raw.get("BaseID"), Some(one.as_str()), "the metric size keeps the identity of the master with one size");
    assert_eq!(us.raw.get("BaseID"), Some(one.replacen("-0000-", "-0001-", 1).as_str()));
    assert_eq!(pentagon.identities(), [us.raw.get("BaseID").unwrap().to_owned(), one]);
}

/// A master whose family holds two sizes keeps the two identities it had, and the row's size wins.
#[test]
fn a_row_wins_over_the_us_size_of_the_family() {
    let rectangle = table_spec("rectangle");
    let identities = rectangle.identities();
    let metric = rectangle.size_in(Units::Metric);
    let _row = declare("rectangle", Some(UsSize { width: 2.0, height: Some(3.0), run: None, scale: (1.0, 1.0) }));
    assert_eq!((rectangle.size_in(Units::Us), rectangle.size_in(Units::Metric)), ((2.0, 3.0), metric));
    assert_eq!(rectangle.identities(), identities);
}

/// The ends of every line with a row stand as far from each other as the row says, on the master's US page.
#[test]
fn a_line_runs_from_its_begin_to_its_end_as_its_row_says() {
    let mut wrong = Vec::new();
    for (id, row) in all() {
        let Some((across, up)) = row.run else { continue };
        let master = build_master_in(table_spec(id), 1, Units::Us);
        let shape = master.shapes.get(0).unwrap();
        let cell = |name: &str| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(f64::NAN);
        let run = (cell("EndX") - cell("BeginX"), cell("EndY") - cell("BeginY"));
        if !((run.0 - across).abs() < 1.0e-6 && (run.1 - up).abs() < 1.0e-6) {
            wrong.push(format!("{id}: {run:?} and not {:?}", (across, up)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A callout is as long as the way to the thing it points at, and a US page has that way in feet, not the metric one.
#[test]
fn a_callout_or_line_that_is_as_long_as_its_width_runs_as_it_was_read_on_a_us_page() {
    let mut wrong = Vec::new();
    for (id, (across, up), high) in READ_LINES {
        let master = build_master_in(table_spec(id), 1, Units::Us);
        let shape = master.shapes.get(0).unwrap();
        let cell = |name: &str| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(f64::NAN);
        let got = (cell("EndX") - cell("BeginX"), cell("EndY") - cell("BeginY"), cell("Width"), cell("Height"));
        let want = (across, up, across.hypot(up), high);
        let apart = [got.0 - want.0, got.1 - want.1, got.2 - want.2, got.3 - want.3];
        if !apart.iter().all(|by| by.abs() < 1.0e-6) {
            wrong.push(format!("{id}: {got:?} and not {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The end shelf and the blind corner of the older cabinets have the figures of the newer ones, so they take the same US boxes.
#[test]
fn an_older_cabinet_with_the_figure_of_a_newer_one_is_as_large_on_a_us_page() {
    for (name, size) in [("base-end-shelf", (24.0, 12.0)), ("base-blind-corner", (27.0, 48.0))] {
        for stencil in ["cabinets", "cabinets-classic"] {
            let id = format!("{stencil}.{name}");
            assert_eq!(table_spec(&id).size_in(Units::Us), size, "{id}");
        }
    }
}

/// The number the cell `cell` of the row `row` of `section` holds on the shape of the master `id` on a page of `units`.
fn in_row(id: &str, units: Units, section: &str, row: &str, cell: &str) -> f64 {
    let master = build_master_in(table_spec(id), 1, units);
    let at = CellAddr::in_row(section, None, RowKey::name(row), cell);
    let shape = master.shapes.get(0).unwrap();
    match shape.sheet.lookup(&at) {
        Lookup::Found(cell) => cell.value.as_ref().and_then(Value::number).unwrap_or(f64::NAN),
        _ => panic!("{id} has no {section}.{row}.{cell}"),
    }
}

/// The three Concentric layers and the three Partial layers each make one ring round the next: a ring is as thick as the radii step, 10 mm on a metric page and a quarter of an inch on a US one.
#[test]
fn the_rings_of_a_set_lie_edge_to_edge_on_both_pages() {
    for units in [Units::Metric, Units::Us] {
        let radius = |id: &str| table_spec(id).size_in(units).0 / 2.0;
        for (outer, next) in [("blocks.concentric-layer-1", "blocks.concentric-layer-2"), ("blocks.concentric-layer-2", "blocks.concentric-layer-3")]
        {
            let inner = radius(outer) - in_row(outer, units, "User", "Thickness", "Value");
            assert!((inner - radius(next)).abs() < 0.002, "{outer} ends at {inner} and {next} begins at {} on a {} page", radius(next), units.word());
        }
        for (outer, next) in [("blocks.partial-layer-1", "blocks.partial-layer-2"), ("blocks.partial-layer-2", "blocks.partial-layer-3")] {
            let (inner, long) = (in_row(outer, units, "User", "Inner", "Value"), table_spec(next).size_in(units).0);
            assert!((inner - long).abs() < 0.002, "{outer} ends at {inner} and {next} begins at {long} on a {} page", units.word());
        }
    }
}

/// A handle that keeps its distance from an edge or the middle starts there at the same place of the box on both pages: the title of a chip over its middle, and the words of a milestone where its leader
/// goes straight up to them.
#[test]
fn a_handle_that_keeps_a_distance_starts_at_the_same_place_of_the_box() {
    for (id, row) in [("timeline.diamond-milestone", "Row_1"), ("timeline.x-milestone", "Row_1")] {
        let share = |units: Units| {
            let (width, height) = table_spec(id).size_in(units);
            (in_row(id, units, "Control", row, "X") / width, in_row(id, units, "Control", row, "Y") / height)
        };
        let (metric, us) = (share(Units::Metric), share(Units::Us));
        assert!((metric.0 - us.0).abs() < 0.005 && (metric.1 - us.1).abs() < 0.005, "{id}: {metric:?} and {us:?}");
    }
}

/// What stands outside the box is as far from it as on a metric page, unless the box takes it along.
#[test]
fn a_place_outside_the_box_keeps_its_distance_and_one_inside_goes_with_the_box() {
    // A box of 2 by 1 in on a metric page and of 4 by 2 in on a US one.
    let row = || Some(UsSize { width: 4.0, height: Some(2.0), run: None, scale: (1.0, 1.0) });
    let _row = declare("rectangle", row());
    let read = |x: f64, y: f64, codes: (u8, u8)| outside("rectangle", Units::Us, (2.0, 1.0)).unwrap().handle("Row_1", (x, y), codes);
    assert_eq!(read(-0.5, -0.2, (2, 2)), (-0.25, -0.1), "1 in to the left and 0.2 in under it");
    assert_eq!(read(1.5, 1.2, (4, 4)), (1.25, 1.1), "1 in to the right and 0.2 in over it");
    assert_eq!(read(0.5, 0.25, (2, 4)), (0.5, 0.25), "in the box");
    assert_eq!(read(-0.5, 1.2, (0, 1)), (-0.5, 1.2), "one that moves with the shape in proportion");
    let words = |y: f64| outside("rectangle", Units::Us, (2.0, 1.0)).unwrap().words((y, 0.4));
    assert_eq!((words(-0.2), words(1.2), words(0.5)), ((-0.1, 0.2), (1.1, 0.2), (0.5, 0.4)));
    assert!(outside("rectangle", Units::Metric, (2.0, 1.0)).is_none(), "a metric page has nothing to keep");
    // A master of the lists holds its places with the box.
    let _listed = declare("pe-instruments.flowmeter", row());
    let listed = outside("pe-instruments.flowmeter", Units::Us, (2.0, 1.0)).unwrap();
    assert_eq!((listed.handle("Row_1", (0.5, -0.2), (2, 2)), listed.words((-0.2, 0.4))), ((0.5, -0.2), (-0.1, 0.2)));
}

/// The rows of the single handles stand in the order of their masters and handles, name a master with a US form, and finite places of a handle that master has.
#[test]
fn the_handle_places_stand_in_order_and_name_a_handle_of_their_master() {
    assert!(rows::HANDLE_PLACES.windows(2).all(|pair| (pair[0].0, pair[0].1) < (pair[1].0, pair[1].1)), "the rows stand in order");
    for &(id, row, x, y) in rows::HANDLE_PLACES {
        assert!(x.is_finite() && y.is_finite(), "{id} {row}: {x}, {y}");
        assert!(table_spec(id).has_unit_sizes(), "{id} has no US form");
        let place = (in_row(id, Units::Us, "Control", row, "X"), in_row(id, Units::Us, "Control", row, "Y"));
        assert!(place.0.is_finite() && place.1.is_finite(), "{id} has no handle {row}");
    }
}

/// The masters of the two lists have a row, for a list says nothing of any other.
#[test]
fn a_master_of_the_lists_has_a_us_size() {
    for part in [rows::HANDLES_WITH_BOX, rows::WORDS_WITH_BOX] {
        assert!(part.windows(2).all(|pair| pair[0] < pair[1]), "the ids stand in order");
        assert!(part.iter().all(|id| of(id).is_some()));
    }
}

/// The handles and the words outside the box of every US master they were read for.
fn places_outside_the_box_are_as_read(shard: usize) {
    let mut read: std::collections::BTreeMap<&str, Vec<(&str, f64)>> = std::collections::BTreeMap::new();
    for line in OUTSIDE.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let [master, what, at] = line.split('\t').collect::<Vec<_>>()[..] else { panic!("{line:?}") };
        read.entry(master).or_default().push((what, at.parse().unwrap()));
    }
    let mut wrong = Vec::new();
    for (id, places) in read.iter().skip(shard).step_by(SHARDS) {
        let master = build_master_in(table_spec(id), 1, Units::Us);
        let shape = master.shapes.get(0).unwrap();
        let drawn = of(id).map_or(1.0, |row| row.scale.1 / row.scale.0);
        let number = |at: &CellAddr| match shape.sheet.lookup(at) {
            Lookup::Found(cell) => cell.value.as_ref().and_then(Value::number).unwrap_or(f64::NAN) / drawn,
            _ => f64::NAN,
        };
        let cell = |name: &str| number(&CellAddr::direct(name));
        let newer = |row: Option<&str>| rows::HANDLE_PLACES.iter().any(|&(master, name, _, _)| master == *id && row.is_none_or(|row| row == name));
        for &(what, want) in places {
            // A handle with a row in the newer reading is judged by that row alone, and the top of the words it moves goes with it.
            let (row, _) = what.split_once(' ').unwrap();
            if (row != "words" && newer(Some(row))) || (what == "words top" && newer(None)) {
                continue;
            }
            let want = if *id == BY_ITS_WORDS { -cell("TxtHeight") / 2.0 } else { want };
            let got = match what.split_once(' ').unwrap() {
                ("words", "top") => cell("TxtPinY") - cell("TxtLocPinY") + cell("TxtHeight"),
                ("words", _) => cell("TxtHeight"),
                (row, axis) => number(&CellAddr::in_row("Control", None, RowKey::name(row), axis)),
            };
            if (got - want).abs().is_nan() || (got - want).abs() > 0.006 {
                wrong.push(format!("{id}: {what} at {got:.4} in, read {want:.4}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of them:\n{}", wrong.len(), wrong.join("\n"));
}

/// The metric build of every master with a row, against the one it would have with none: the `UniqueID` is made of all that a master holds.
fn metric_builds_are_as_they_were(shard: usize) {
    let mut other = Vec::new();
    for (id, _) in all().skip(shard).step_by(SHARDS) {
        let spec = table_spec(id);
        let with = build_master_in(spec, 1, Units::Metric);
        let _none = declare(id, None);
        let without = build_master_in(spec, 1, Units::Metric);
        if with.unique_id != without.unique_id || with.raw.get("BaseID") != without.raw.get("BaseID") {
            other.push(*id);
        }
    }
    assert!(other.is_empty(), "the metric build changed: {other:?}");
}
