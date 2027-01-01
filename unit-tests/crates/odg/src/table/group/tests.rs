use std::sync::Arc;

use diacraft_doc::{ForeignData, FormulaSlot};

use super::*;
use crate::table::{Axis, Dash, Fill, GridCell, Margins, Pen, Run, Tracks, VerticalAlign};

fn tracks(sizes: &[f64]) -> Tracks {
    Tracks { shown: sizes.to_vec(), stated: sizes.to_vec(), open: Vec::new() }
}

fn cell(row: u32, column: u32, columns_spanned: u32) -> GridCell {
    GridCell {
        row,
        column,
        rows_spanned: 1,
        columns_spanned,
        fill: None,
        margins: Margins { left: 0.1, top: 0.05, right: 0.2, bottom: 0.15 },
        vertical_align: VerticalAlign::Top,
        words: Default::default(),
    }
}

fn pen(runs: Vec<Run>) -> Pen {
    Pen { colour: "#102030".into(), width: 0.1, dash: Dash::Dashed, transparency: 0.25, runs }
}

fn run(axis: Axis, edge: u32, from: u32, to: u32) -> Run {
    Run { axis, edge, from, to, offset: 0.0 }
}

/// Two columns of 1 and 3 inches, two rows of 1 inch, the second row one cell over both columns, one pen with lines and one with none.
fn grid() -> Grid {
    let mut filled = cell(0, 1, 1);
    filled.fill = Some(Fill { colour: "#ff0000".into(), transparency: 0.5 });
    filled.vertical_align = VerticalAlign::Bottom;
    Grid {
        columns: tracks(&[1.0, 3.0]),
        rows: tracks(&[1.0, 1.0]),
        cells: vec![cell(0, 0, 1), filled, cell(1, 0, 2)],
        pens: vec![pen(Vec::new()), pen(vec![run(Axis::Across, 0, 0, 2), run(Axis::Down, 0, 0, 2), run(Axis::Across, 1, 1, 2)])],
        left_out: Default::default(),
    }
}

/// The object shape of a frame 4 by 2 inches on the layer 0, with the picture a gray box stands for.
fn object() -> Shape {
    let mut shape = Shape::new(12);
    shape.kind = ShapeType::Foreign;
    shape.foreign = Some(Arc::new(ForeignData::default()));
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in [("Width", 4.0), ("Height", 2.0), ("PinX", 3.0), ("PinY", 5.0)] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::number9(value)));
    }
    sheet.cells.insert(CellName::new("LayerMember"), Cell::constant(Value::from_text("0")));
    shape
}

fn number(shape: &Shape, name: &str) -> Option<f64> {
    shape.sheet.cell(name)?.value.as_ref()?.number()
}

fn text<'a>(shape: &'a Shape, name: &str) -> Option<&'a str> {
    shape.sheet.cell(name)?.value.as_ref().map(Value::text)
}

fn formula<'a>(shape: &'a Shape, name: &str) -> Option<&'a str> {
    match &shape.sheet.cell(name)?.formula {
        FormulaSlot::Local(formula) => Some(&formula.source),
        _ => None,
    }
}

fn members(group: &Shape) -> Vec<&Arc<Shape>> {
    group.children.iter().collect()
}

#[test]
fn a_cell_and_a_line_shape_for_each_pen_stand_at_shares_of_the_group() {
    let group = group(&grid(), &object(), 20).expect("a table");
    assert_eq!((group.id, &group.kind), (12, &ShapeType::Group));
    assert!(group.foreign.is_none());
    assert_eq!(number(&group, "PinX"), Some(3.0));
    assert_eq!((number(&group, "SelectMode"), number(&group, "DisplayMode")), (Some(0.0), Some(0.0)));
    let members = members(&group);
    assert_eq!(members.iter().map(|m| m.id).collect::<Vec<_>>(), [20, 21, 22, 23]);
    let boxes: Vec<_> = members.iter().map(|m| ["PinX", "PinY", "Width", "Height"].map(|name| number(m, name).expect(name))).collect();
    assert_eq!(boxes, [[0.5, 1.5, 1.0, 1.0], [2.5, 1.5, 3.0, 1.0], [2.0, 0.5, 4.0, 1.0], [2.0, 1.0, 4.0, 2.0]]);
    assert_eq!(formula(members[0], "PinX"), Some("Sheet.12!Width*0.125"));
    assert_eq!(formula(members[0], "PinY"), Some("Sheet.12!Height*0.75"));
    assert_eq!(formula(members[2], "Width"), Some("Sheet.12!Width*1"));
    assert_eq!((formula(members[0], "LocPinX"), number(members[0], "LocPinX")), (Some("Width*0.5"), Some(0.5)));
    for member in &members {
        assert_eq!(text(member, "LayerMember"), Some("0"));
    }
}

#[test]
fn the_cells_of_a_member_say_its_look() {
    let group = group(&grid(), &object(), 20).expect("a table");
    let members = members(&group);
    assert_eq!((number(members[0], "FillPattern"), number(members[0], "LinePattern")), (Some(0.0), Some(0.0)));
    assert_eq!(number(members[0], "VerticalAlign"), Some(0.0));
    let margins = ["LeftMargin", "TopMargin", "RightMargin", "BottomMargin"].map(|name| number(members[0], name));
    assert_eq!(margins, [Some(0.1), Some(0.05), Some(0.2), Some(0.15)]);
    assert_eq!((number(members[1], "FillPattern"), text(members[1], "FillForegnd")), (Some(1.0), Some("#ff0000")));
    assert_eq!((number(members[1], "FillForegndTrans"), number(members[1], "VerticalAlign")), (Some(0.5), Some(2.0)));
    let lines = members[3];
    assert_eq!((number(lines, "FillPattern"), number(lines, "LinePattern"), number(lines, "LineCap")), (Some(0.0), Some(2.0), Some(1.0)));
    assert_eq!((text(lines, "LineColor"), number(lines, "LineWeight"), number(lines, "LineColorTrans")), (Some("#102030"), Some(0.1), Some(0.25)));
}

#[test]
fn a_line_goes_on_by_half_the_line_that_crosses_its_end() {
    let group = group(&grid(), &object(), 20).expect("a table");
    let outline = &members(&group)[3].sheet.sections[0];
    let points: Vec<(String, f64, f64)> = outline
        .rows
        .iter()
        .map(|row| {
            let at = |name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(Value::number).expect("a point");
            (row.row_type.as_deref().unwrap_or("").to_owned(), at("X"), at("Y"))
        })
        .collect();
    // The top edge and the left edge cross at the corner; the piece on row line 1 starts where no line crosses.
    let expected = [
        ("RelMoveTo", -0.0125, 1.0),
        ("RelLineTo", 1.0, 1.0),
        ("RelMoveTo", 0.25, 0.5),
        ("RelLineTo", 1.0, 0.5),
        ("RelMoveTo", 0.0, 1.025),
        ("RelLineTo", 0.0, 0.0),
    ];
    assert_eq!(points.len(), expected.len(), "{points:?}");
    for ((kind, x, y), (want, want_x, want_y)) in points.iter().zip(expected) {
        assert!(kind == want && (x - want_x).abs() < 1e-8 && (y - want_y).abs() < 1e-8, "{points:?}");
    }
}

#[test]
fn the_mark_says_the_tracks_and_stamps_the_members() {
    let mut grid = grid();
    grid.columns.stated = vec![2.0, 6.0];
    let group = group(&grid, &object(), 20).expect("a table");
    let mark = TableMark::of(&group.ext.get().expect("data").odf).expect("a mark");
    assert_eq!((mark.rows, mark.columns), (2, 2));
    assert_eq!((mark.column_widths, mark.row_heights), (vec![2.0, 6.0], vec![1.0, 1.0]));
    let held = || group.children.iter().map(|m| &**m);
    assert_eq!((mark.looks, mark.words), (looks_stamp(held()), words_stamp(held())));
    let marks: Vec<_> = held().map(|m| MemberMark::of(&m.ext.get().expect("data").odf)).collect();
    assert!(
        matches!(marks[..], [Some(MemberMark::Cell(_)), Some(MemberMark::Cell(_)), Some(MemberMark::Cell(third)), Some(MemberMark::Lines)] if third.columns_spanned == 2)
    );
}

#[test]
fn what_is_no_table_to_draw_makes_no_group() {
    let without = |change: fn(&mut Grid)| {
        let mut grid = grid();
        change(&mut grid);
        group(&grid, &object(), 20)
    };
    let changes: [fn(&mut Grid); 8] = [
        |g| g.cells.clear(),
        |g| g.columns = Tracks::default(),
        |g| g.rows.shown = vec![0.0, 0.0],
        |g| g.rows.shown[0] = -1.0,
        |g| g.columns.stated[1] = f64::NAN,
        |g| g.cells[1].column = 0,
        |g| g.cells[2].columns_spanned = 3,
        |g| g.cells[2].rows_spanned = 2_000_000_000,
    ];
    for (n, change) in changes.into_iter().enumerate() {
        assert!(without(change).is_none(), "change {n}");
    }
    assert!(group(&grid(), &Shape::new(12), 20).is_none(), "a frame with no size");
    assert!(group(&grid(), &object(), u32::MAX - 1).is_none(), "IDs past 32 bits");
}

#[test]
fn a_table_of_the_most_cells_is_drawn_and_one_more_is_not() {
    let row = |columns: u32| {
        let sizes = vec![0.01; columns as usize];
        let cells = (0..columns).map(|column| cell(0, column, 1)).collect();
        Grid { columns: tracks(&sizes), rows: tracks(&[1.0]), cells, ..Grid::default() }
    };
    let columns = u32::try_from(MAX_TABLE_CELLS).expect("a small number");
    assert_eq!(group(&row(columns), &object(), 20).map(|g| g.children.len()), Some(MAX_TABLE_CELLS));
    assert!(group(&row(columns + 1), &object(), 20).is_none());
}
