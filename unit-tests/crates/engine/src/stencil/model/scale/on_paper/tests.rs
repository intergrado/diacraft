use diacraft_doc::{CellAddr, Lookup, RowKey};

use super::*;
use crate::stencil::scale::TABLE;
use crate::stencil::{build_master_in, builtin_stencil, find_master};

/// The formula of the cell at `addr` of the own shape of the master `id` on a page of `units`.
fn formula(id: &str, units: Units, addr: &CellAddr) -> String {
    let master = build_master_in(find_master(id).unwrap(), 1, units);
    let Lookup::Found(cell) = master.shapes.get(0).unwrap().sheet.lookup(addr) else { panic!("{id} holds no {addr:?}") };
    cell.formula.text().unwrap_or_default().to_owned()
}

/// Every formula of the shape and of its members, with the name of its cell.
fn formulas(shape: &Shape, found: &mut Vec<String>) {
    let mut look = |cell: &Cell| found.extend(cell.formula.text().map(str::to_owned));
    shape.sheet.cells.values().for_each(&mut look);
    for section in shape.sheet.sections.iter() {
        section.cells.values().for_each(&mut look);
        section.rows.iter().for_each(|row| row.cells.values().for_each(&mut look));
    }
    shape.children.iter().for_each(|member| formulas(member, found));
}

#[test]
fn a_size_on_paper_is_written_in_the_unit_it_was_given_in() {
    for (id, units, width, height) in [
        ("me-welding-symbols.flare-v-groove", Units::Metric, "5 mm", "3 mm"),
        ("me-welding-symbols.flare-v-groove", Units::Us, "0.25 in", "0.125 in"),
        ("me-gdt.datum-old", Units::Metric, "11.25 mm", "5 mm"),
        ("me-gdt.surface-finish", Units::Us, "0.25 in", "0.25 in"),
        // One master for both pages, so one formula.
        ("me-gdt.diameter", Units::Metric, "4 mm", "5 mm"),
        ("me-gdt.diameter", Units::Us, "4 mm", "5 mm"),
    ] {
        for (name, length) in [("Width", width), ("Height", height)] {
            assert_eq!(formula(id, units, &CellAddr::direct(name)), format!("{length}*{BY_THE_PAGE}"), "{id} {name} {}", units.word());
        }
    }
}

/// The arrow of a weld symbol has a handle past its box: 10 mm from its right side on every page.
#[test]
fn a_distance_from_the_box_goes_by_the_scale_of_the_page() {
    let at = CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X");
    let held = formula("me-welding-symbols.arrow", Units::Metric, &at);
    assert!(held.starts_with("Width-") && held.ends_with(&format!("({BY_THE_PAGE})")), "{held}");
}

/// The distance across a bus, the height of a Note and that of the Gantt title are lengths on paper: the other side is as it was.
#[test]
fn a_master_with_one_side_on_paper_holds_the_formula_on_that_side_alone() {
    for (id, units, height) in [
        ("ee-transmission-paths.3-line-bus", Units::Us, "0.125 in"),
        ("ee-transmission-paths.3-line-bus", Units::Metric, "3 mm"),
        ("gantt.title", Units::Us, "0.25 in"),
        ("gantt.title", Units::Metric, "7.5 mm"),
    ] {
        assert_eq!(formula(id, units, &CellAddr::direct("Height")), format!("{height}*{BY_THE_PAGE}"), "{id}");
        assert_eq!(formula(id, units, &CellAddr::direct("Width")), "", "{id}: the width stays in the drawing");
    }
}

/// The metric Ball plunger is on paper and its US form keeps its size in the drawing, so it has an identity for each.
#[test]
fn a_ball_plunger_is_on_paper_on_a_metric_page_alone() {
    let id = "me-fasteners-2.ball-plunger";
    assert!(find_master(id).unwrap().has_unit_sizes());
    let width = CellAddr::direct("Width");
    assert_eq!(formula(id, Units::Metric, &width), format!("User.SizeD*3*({BY_THE_PAGE})"));
    assert_eq!(formula(id, Units::Us, &width), "User.SizeD*3*IF(DropOnPageScale>0,DropOnPageScale,1)");
}

/// The cells of a House of Quality are lengths on paper, so the width and the height that count them follow the page with no formula of their own.
#[test]
fn a_house_of_quality_keeps_working_its_size_out_of_its_cells() {
    for units in [Units::Metric, Units::Us] {
        assert_eq!(formula("house-of-quality.matrix", units, &CellAddr::direct("Width")), "User.numCols*User.wCol", "{}", units.word());
        assert_eq!(formula("house-of-quality.matrix", units, &CellAddr::direct("Height")), "User.numRows*User.hRow", "{}", units.word());
    }
}

/// These symbols keep their size in the drawing in their metric form, so a metric master is built as one that no row holds.
#[test]
fn a_row_that_says_nothing_of_a_metric_page_leaves_the_metric_master_as_it_was() {
    for id in ["ee-fundamental-items-classic.battery", "ee-analog-digital-logic.integrator"] {
        let spec = find_master(id).unwrap();
        assert_eq!(of(spec, Units::Metric), None, "{id}");
        assert_eq!(formula(id, Units::Metric, &CellAddr::direct("Height")), "", "{id}");
    }
}

/// A master of one identity is one master in a drawing, so it reads the metric word of its row on a metric and on a US page.
#[test]
fn a_master_of_one_identity_reads_the_metric_word_on_every_page() {
    for id in ["house-of-quality.matrix", "ee-semiconductors-classic.tube-triode", "annotations.level"] {
        let spec = find_master(id).unwrap();
        assert!(!spec.has_unit_sizes(), "{id}");
        for units in [Units::Metric, Units::Us] {
            assert_eq!(of(spec, units).map(|found| found.scale.follows_page), Some(PageSides::Both), "{id} {}", units.word());
        }
    }
}

/// The factor of a drop is 1 within the range of eight, where the size of these masters follows the page: no length of theirs may read it. The others of the stencils read it as before.
#[test]
fn no_length_of_a_master_of_a_size_on_paper_reads_the_factor_of_a_drop() {
    let (mut wrong, mut others) = (Vec::new(), 0);
    let stencils = TABLE.iter().map(|row| row.stencil);
    for spec in stencils.filter_map(builtin_stencil).flat_map(|stencil| stencil.masters()) {
        for units in [Units::Metric, Units::Us] {
            let master = build_master_in(spec, 1, units);
            let mut found = Vec::new();
            formulas(master.shapes.get(0).unwrap(), &mut found);
            let reads = found.iter().filter(|formula| formula.contains(FACTOR)).count();
            if of(spec, units).is_some_and(|found| found.scale.follows_page != PageSides::Neither) {
                wrong.extend((reads > 0).then(|| format!("{} {}: {reads} formulas", spec.id, units.word())));
            } else {
                others += reads;
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(others > 0, "a callout has lengths that follow the factor");
}
