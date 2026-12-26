//! The bodies of the solid masters: every line of the table finds what it names, and each way of a body fills what it says and no more.

use std::collections::BTreeSet;

use super::*;
use crate::stencil::meta::Units;
use crate::stencil::{build_master_in, find_any};

fn built(id: &str) -> Shape {
    let master = build_master_in(find_any(id).unwrap_or_else(|| panic!("no master {id}")), 1, Units::Us);
    Shape::clone(master.shapes.get(0).unwrap())
}

/// A square from (`from`, `from`) to (`to`, `to`), closed.
fn square(from: f64, to: f64) -> Vec<(&'static str, f64, f64)> {
    vec![("MoveTo", from, from), ("LineTo", to, from), ("LineTo", to, to), ("LineTo", from, to), ("LineTo", from, from)]
}

/// A section of lines alone that holds `runs`.
fn section(ix: u32, runs: &[Vec<(&'static str, f64, f64)>]) -> Section {
    let mut section = flagged_section(ix, false);
    for (at, (kind, x, y)) in (1..).zip(runs.concat()) {
        section.rows.push(row(at, Some(kind), vec![("X", plain(x)), ("Y", plain(y))]));
    }
    section
}

fn shape_of(sections: Vec<Section>) -> Shape {
    let mut sheet = Sheet::default();
    for section in sections {
        sheet.push_section(Arc::new(section));
    }
    Shape { sheet: Arc::new(sheet), ..Shape::new(MASTER_SHAPE_ID) }
}

/// The sections of `shape`: whether each fills, whether it draws its line, and how many rows it has.
fn sections(shape: &Shape) -> Vec<(bool, bool, usize)> {
    let is_set = |section: &Section, name: &str| number(&section.cells, name) == Some(1.0);
    shape.sheet.sections.iter().map(|section| (!is_set(section, "NoFill"), !is_set(section, "NoLine"), section.rows.len())).collect()
}

fn no_show(shape: &Shape, ix: u32) -> Option<String> {
    section_at(&shape.sheet, ix).and_then(|section| section.cells.get("NoShow")).and_then(|cell| cell.formula.text()).map(str::to_owned)
}

#[test]
fn every_line_of_the_table_names_a_master_a_part_and_pieces_that_there_are() {
    let mut seen = BTreeSet::new();
    let mut last = "";
    for Figure { master, part, body, .. } in figures() {
        assert!(last <= master, "the lines are in the order of the ids: {master} after {last}");
        last = master;
        assert!(seen.insert((master, part)), "{master} has two lines for {part}");
        let mut shape = built(master);
        let pieces = pieces_of(body);
        assert_eq!(
            pieces.len(),
            body.split('M').next().unwrap().split_whitespace().count() + body.matches('M').count(),
            "{master}: every word of {body:?} is a piece"
        );
        let host = part_of(&mut shape, part).unwrap_or_else(|| panic!("{master} has no part {part}"));
        for piece in &pieces {
            let found = match piece {
                Piece::Section(section) => section_at(&host.sheet, *section).is_some_and(|section| !section.rows.is_empty()),
                Piece::Runs { section, run, unless } => {
                    let other = unless.is_none_or(|other| no_show(host, other).is_some());
                    other && section_at(&host.sheet, *section).is_some_and(|section| runs(section).len() > run.unwrap_or(0))
                }
                Piece::Outline(places) => places.len() > 2,
            };
            assert!(found, "{master}: {piece:?} names nothing in {part}");
        }
    }
    assert!(seen.len() > 300, "the table holds {} lines", seen.len());
}

/// A lead that a family adds to a section of lines joins the outlines there, and a fill would run from its end to theirs: then the table names the runs, not the section.
#[test]
fn a_whole_section_that_is_a_body_holds_closed_runs_alone() {
    let mut open = Vec::new();
    for figure in figures() {
        let mut shape = built(figure.master);
        let marked = shape.children.iter().any(|member| member.name.as_deref() == Some(BODY));
        let host = part_of(&mut shape, figure.part).unwrap();
        for piece in pieces_of(figure.body) {
            let Piece::Section(ix) = piece else { continue };
            let section = section_at(&host.sheet, ix).unwrap();
            let end = |row: &Row| ["X", "Y"].map(|name| row.cells.get(name).map(|cell| (cell.formula.text().map(str::to_owned), cell.value.clone())));
            let closed = |rows: &[Arc<Row>]| rows.len() == 1 || rows.first().map(|row| end(row)) == rows.last().map(|row| end(row));
            let found = runs(section);
            let count = found.len();
            if !found.iter().all(|run| closed(run)) {
                open.push(format!("{} section {ix} of {count} runs{}", figure.master, if marked { ", behind" } else { "" }));
            }
        }
    }
    assert!(open.is_empty(), "name the runs of these: {}", open.join("\n"));
}

/// The rows of a run copied to a member read the member's own box and the shape's cells by its name: a cell of its own that is not there would be read as 0.
#[test]
fn a_body_behind_reads_nothing_but_its_box_and_the_group() {
    for figure in figures() {
        let shape = built(figure.master);
        let Some(body) = shape.children.iter().find(|member| member.name.as_deref() == Some(BODY)) else { continue };
        let of_rows = body.sheet.sections.iter().flat_map(|section| section.rows.iter().flat_map(|row| row.cells.iter()).chain(section.cells.iter()));
        for (name, cell) in of_rows {
            let Some(text) = cell.formula.text() else { continue };
            let own = text.replace(&format!("Sheet.{MASTER_SHAPE_ID}!"), "~");
            let named = own
                .split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '~' | '_')))
                .filter(|word| word.contains('.') && word.parse::<f64>().is_err());
            let named: Vec<&str> = named.filter(|word| !word.starts_with('~') && !word.starts_with('.')).collect();
            assert!(named.is_empty(), "{}: `{name}` reads {named:?} of the member, in {text:?}", figure.master);
        }
    }
}

#[test]
fn a_section_that_is_the_body_is_filled_and_the_figures_on_it_are_lines() {
    let mut shape = shape_of(vec![section(0, &[square(0.0, 4.0)]), section(1, &[square(1.0, 2.0)])]);
    // The inner square was filled: with the body it would be a hole.
    put(&mut Arc::make_mut(Arc::make_mut(&mut shape.sheet).sections.get_mut(1).unwrap()).cells, "NoFill", plain(0.0));
    filled(&pieces_of("0"), false, &mut shape);
    assert_eq!(sections(&shape), [(true, true, 5), (false, true, 5)]);
}

/// A fill joins the runs of one section by straight edges: the starts of three runs enclose an area that is no part of any. A filled section of a master is one closed run, so two are parted as well.
#[test]
fn the_runs_of_one_section_are_filled_each_by_a_section_of_its_own() {
    let three = [square(0.0, 1.0), square(2.0, 3.0), vec![("MoveTo", 5.0, 0.0), ("LineTo", 6.0, 0.0), ("LineTo", 6.0, 1.0), ("LineTo", 5.0, 0.0)]];
    for body in ["0", "0.0 0.1 0.2"] {
        let mut shape = shape_of(vec![section(0, &three)]);
        filled(&pieces_of(body), false, &mut shape);
        assert_eq!(sections(&shape), [(false, true, 14), (true, false, 5), (true, false, 5), (true, false, 4)], "{body}");
    }
    let mut shape = shape_of(vec![section(0, &three[..2])]);
    filled(&pieces_of("0"), false, &mut shape);
    assert_eq!(sections(&shape), [(false, true, 10), (true, false, 5), (true, false, 5)]);
}

#[test]
fn a_run_that_ends_elsewhere_is_closed_where_it_is_filled_and_open_where_it_is_drawn() {
    let cabin = vec![("MoveTo", 1.0, 0.0), ("LineTo", 1.0, 2.0), ("LineTo", 3.0, 2.0), ("LineTo", 3.0, 0.0)];
    let mut shape = shape_of(vec![section(0, &[cabin, square(5.0, 6.0)])]);
    filled(&pieces_of("0.0 0.1"), false, &mut shape);
    assert_eq!(sections(&shape), [(false, true, 9), (true, false, 5), (true, false, 5)], "the closed square gets no row more");
    let copy = section_at(&shape.sheet, 1).unwrap();
    let place = |at: usize| ["X", "Y"].map(|name| number(&copy.rows.get(at).unwrap().cells, name).unwrap());
    assert_eq!((place(4), copy.rows.get(4).unwrap().row_type.as_deref()), (place(0), Some("LineTo")));
}

/// Every section that fills is one run that comes back to its start, in any master of the table.
#[test]
fn every_filled_section_of_a_body_is_one_closed_run() {
    let mut wrong = Vec::new();
    for figure in figures() {
        let mut shape = built(figure.master);
        let body = shape.children.iter().find(|member| member.name.as_deref() == Some(BODY)).map(|member| Shape::clone(member));
        let host = body.unwrap_or_else(|| part_of(&mut shape, figure.part).unwrap().clone());
        let filled = host.sheet.sections.iter().filter(|section| is_geometry(section) && number(&section.cells, "NoFill") == Some(0.0));
        let one = |section: &Section| runs(section).len() == 1 && runs(section).into_iter().all(|rows| closed(rows.clone()).len() == rows.len());
        wrong.extend(filled.filter(|section| !one(section)).map(|section| format!("{} section {:?}", figure.master, section.ix)));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_run_among_lines_is_filled_by_a_copy_that_draws_no_line() {
    let stroke = vec![("MoveTo", 9.0, 0.0), ("LineTo", 9.0, 4.0)];
    let mut shape = shape_of(vec![section(0, &[stroke, square(0.0, 4.0), square(1.0, 2.0)])]);
    put(&mut Arc::make_mut(&mut shape.sheet).cells, "FillPattern", plain(0.0));
    filled(&pieces_of("0.1"), false, &mut shape);
    assert_eq!(sections(&shape), [(false, true, 12), (true, false, 5)], "the lines stay as they were, and the body follows them");
    let copy = section_at(&shape.sheet, 1).unwrap();
    assert_eq!(copy.rows.iter().map(|row| row.ix).collect::<Vec<_>>(), (1..=5).map(Some).collect::<Vec<_>>());
    assert_eq!(number(&shape.sheet.cells, "FillPattern"), Some(1.0));
}

#[test]
fn a_body_that_a_menu_hides_leaves_its_place_to_the_figures_on_it() {
    let hide = |section: &mut Section, text: &str| put(&mut section.cells, "NoShow", Cell::with_formula(text, None));
    let (mut case, mut part) = (section(1, &[square(0.0, 4.0)]), section(2, &[square(2.0, 3.0)]));
    hide(&mut case, "User.Open=1");
    hide(&mut part, "User.Parts<2");
    let mut shape = shape_of(vec![section(0, &[square(1.0, 2.0)]), case, part]);
    filled(&pieces_of("1 0~1 2~1"), false, &mut shape);
    assert_eq!(sections(&shape), [(false, true, 5), (true, true, 5), (false, true, 5), (true, false, 5), (true, false, 5)]);
    assert_eq!(no_show(&shape, 3).as_deref(), Some("NOT(User.Open=1)"));
    assert_eq!(no_show(&shape, 4).as_deref(), Some("OR(User.Parts<2,NOT(User.Open=1))"));
}

#[test]
fn an_outline_of_its_own_is_a_closed_section_in_shares_of_the_box() {
    let mut shape = shape_of(vec![section(0, &[square(0.0, 2.0)]), section(1, &[square(1.0, 3.0)])]);
    filled(&pieces_of("M.0,.0 1.0,.0 .5,1.0"), false, &mut shape);
    assert_eq!(sections(&shape), [(false, true, 5), (false, true, 5), (true, false, 4)]);
    let outline = section_at(&shape.sheet, 2).unwrap();
    let kinds: Vec<_> = outline.rows.iter().map(|row| row.row_type.as_deref().unwrap()).collect();
    assert_eq!(kinds, ["RelMoveTo", "RelLineTo", "RelLineTo", "RelLineTo"]);
    let place = |at: usize| ["X", "Y"].map(|name| number(&outline.rows.get(at).unwrap().cells, name).unwrap());
    assert_eq!(place(0), place(3), "it ends where it began");
}

#[test]
fn a_symbol_with_solid_marks_keeps_their_ink_and_has_its_body_behind_them() {
    let shape = built("ee-semiconductors.diode");
    let names: Vec<_> = shape.children.iter().map(|member| member.name.as_deref().unwrap_or_default()).collect();
    assert_eq!(names.first(), Some(&BODY), "behind all others: {names:?}");
    let ids: BTreeSet<u32> = shape.children.iter().map(|member| member.id).chain([shape.id]).collect();
    assert_eq!(ids.len(), names.len() + 1, "each part has an id of its own");
    let member = |name: &str| shape.children.iter().find(|member| member.name.as_deref() == Some(name)).unwrap();
    let text = |shape: &Shape, cell: &str| shape.sheet.cell(cell).and_then(|cell| cell.formula.text()).map(str::to_owned);
    assert!(text(member("Figure"), "FillForegnd").is_some_and(|text| text.ends_with("!LineColor")), "the triangle has the colour of the line");
    let body = member(BODY);
    assert!(body.sheet.cell("FillForegnd").is_none(), "the body has the fill of any shape");
    assert_eq!(number(&body.sheet.cells, "LinePattern"), Some(0.0));
    assert!(body.sheet.cell("Rounding").is_none(), "a theme rounds it with the outline over it");
    // The case is hidden from the symbol's data, and its body with it.
    assert!(no_show(body, 0).is_some_and(|text| text.contains("Prop.Envelope")), "{:?}", no_show(body, 0));
}

#[test]
fn a_symbol_of_one_piece_with_solid_marks_is_a_group_that_is_picked_as_one() {
    let shape = built("ee-rotating-mechanical.armature");
    assert_eq!(shape.kind, ShapeType::Group);
    assert_eq!(number(&shape.sheet.cells, "SelectMode"), Some(0.0));
    assert_eq!(shape.children.len(), 1);
    assert!(shape.sheet.section(&diacraft_doc::SectionKey::new("Geometry", Some(0))).is_some(), "it draws its lines and marks itself");
}

#[test]
fn a_symbol_of_lines_alone_loses_the_ink_that_would_fill_its_body() {
    let shape = built("ee-composite-assemblies.amplifier");
    let figure = shape.children.iter().find(|member| member.name.as_deref() == Some("Figure")).unwrap();
    assert!(figure.sheet.cell("FillForegnd").is_none(), "its fill is the style's");
    assert_eq!(number(&figure.sheet.cells, "FillPattern"), Some(1.0));
    assert!(shape.children.iter().all(|member| member.name.as_deref() != Some(BODY)));
}

/// The lines of a shape along a line have the colour that a theme gives such a shape's fill: on it no line of its own would be seen. Only those with nothing drawn on their body, or whose spec has the fill
/// follow, take the theme's.
#[test]
fn a_shape_along_a_line_stays_white_under_a_theme_but_for_block_arrows_and_charts() {
    const FOLLOW: [&str; 5] = ["arrows.", "blocks.", "charting.", "process-steps.", "value-stream.shipment-arrow"];
    let along = |figure: &Figure| find_any(figure.master).is_some_and(MasterSpec::is_connector);
    let wrong: Vec<_> = figures()
        .filter(|figure| along(figure) && figure.white == FOLLOW.iter().any(|stencil| figure.master.starts_with(stencil)))
        .map(|figure| figure.master)
        .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
    assert!(figures().filter(along).count() > 100);
}

#[test]
fn a_body_that_stays_white_says_so_itself() {
    for (id, holder) in [("me-fluid-power-equipment.accumulator", ITSELF), ("drawing-tools.circle-ellipse", ITSELF)] {
        let mut shape = built(id);
        let text = part_of(&mut shape, holder).unwrap().sheet.cell("FillForegnd").and_then(|cell| cell.formula.text()).map(str::to_owned);
        assert_eq!(text.as_deref(), Some("RGB(255,255,255)"), "{id}");
        assert_eq!(
            number(&part_of(&mut shape, holder).unwrap().sheet.cells, "FillGradientEnabled"),
            Some(0.0),
            "{id}: no gradient of a theme's variant"
        );
    }
    assert!(built("servers-3d.web-server").sheet.cell("FillForegnd").is_none(), "the box follows a theme");
}

/// A group draws its own figure over its members (`DisplayMode` 2) unless it says otherwise, and a filled one would cover them and their words.
#[test]
fn a_group_whose_own_figure_is_filled_draws_it_behind_its_members() {
    let mut looked = 0;
    for figure in figures().filter(|figure| figure.part == ITSELF) {
        let shape = built(figure.master);
        // A body behind is the one member that lies under the group's own lines and marks.
        if shape.children.iter().all(|member| member.name.as_deref() == Some(BODY)) {
            continue;
        }
        looked += 1;
        assert_eq!(number(&shape.sheet.cells, "DisplayMode"), Some(1.0), "{}", figure.master);
    }
    assert!(looked >= 4, "{looked} such groups");
}

/// The lines of these two are bands on a member of their own, over the three faces of the block. A panel on the front has the front's fill, and a path of it here would show nothing.
#[test]
fn the_front_of_a_block_whose_lines_are_a_member_is_filled_with_its_top_and_its_side() {
    for id in ["network-symbols-3d.host", "network-symbols-3d.atm-fastgb-etherswitch"] {
        let mut shape = built(id);
        let body = part_of(&mut shape, BODY).unwrap();
        assert_eq!(sections(body), [(true, true, 5); 3], "{id}: the top, the side and the front");
        assert!(!is_filled_as_a_line(body) && number(&body.sheet.cells, "FillPattern") != Some(0.0), "{id}: the fill of the group");
    }
}

#[test]
fn a_master_that_the_table_does_not_name_is_left_as_it_is() {
    let spec = find_any("symbols.no-sign").unwrap();
    let mut shape = built(spec.id);
    let before = shape.clone();
    assert!(!fill(spec, &mut shape));
    assert_eq!(shape, before);
    assert!(!drops_filled(spec));
}

#[test]
fn a_figure_along_a_line_that_the_table_names_drops_filled() {
    for (id, drops) in [
        ("arrows.block-single", true),
        ("me-fluid-power-equipment.accumulator", true),
        ("drawing-tools.rectangle", false),
        ("network.comm-link", false),
    ] {
        assert_eq!(drops_filled(find_any(id).unwrap_or_else(|| panic!("no master {id}"))), drops, "{id}");
    }
}
