use diacraft_report::{Align, Block, Cell, Column as Kind, Report};

use super::*;
use crate::prose::{Item, ProseOptions, Sheet};
use crate::test_support::{on_paper, report, texts};

fn cell(text: &str) -> Cell {
    Cell { runs: vec![Run::plain(text)] }
}

/// A report of one table with columns of one width.
fn table(columns: usize, header: Vec<Cell>, rows: Vec<Vec<Cell>>) -> Report {
    report(vec![Block::Table(Table { columns: vec![Kind::default(); columns], header, rows, row_heads: false })])
}

/// The rows of the cells on `sheet` in the first column, with their lines.
fn first_column(sheet: &Sheet) -> Vec<(usize, Vec<String>)> {
    let cells = texts(sheet).into_iter().filter_map(|text| match text.tag.part {
        Part::Cell { row, column: 0 } => Some((row, text.lines)),
        _ => None,
    });
    cells.collect()
}

#[test]
fn columns_are_as_wide_as_their_shares() {
    assert_eq!(widths(&[1, 3], 400_000, LEAST_WIDTH), [100_000, 300_000]);
    assert_eq!(widths(&[1, 1, 1], 400_000, LEAST_WIDTH), [133_333, 133_333, 133_334], "nothing is lost in rounding");
}

#[test]
fn no_column_is_narrower_than_the_least_while_there_is_room() {
    assert_eq!(widths(&[1, 99], 400_000, 43_200), [43_200, 356_800]);
    assert_eq!(widths(&[1, 11, 88], 400_000, 43_200), [43_200, 43_200, 313_600], "one that is too narrow only after another was widened");
    assert_eq!(widths(&[1, 1, 2], 100_000, 43_200), [25_000, 25_000, 50_000], "no room for that: the shares alone");
    assert_eq!(widths(&[1, 1], 86_400, 43_200), [43_200, 43_200]);
}

#[test]
fn any_shares_fill_the_table() {
    let mut rng = diacraft_testkit_base::rng::SplitMix(3);
    for _ in 0..2_000 {
        let shares: Vec<u16> = (0..1 + rng.below(63)).map(|_| u16::try_from(1 + rng.below(65_535)).unwrap()).collect();
        let room = u32::try_from(rng.below(900_000)).unwrap();
        let found = widths(&shares, room, LEAST_WIDTH);
        assert_eq!((found.len(), found.iter().sum::<u32>()), (shares.len(), room), "{shares:?} in {room}");
        let columns = u32::try_from(shares.len()).unwrap();
        assert!(columns * LEAST_WIDTH > room || found.iter().all(|width| *width >= LEAST_WIDTH), "{shares:?} in {room}: {found:?}");
    }
}

#[test]
fn a_table_with_a_column_without_a_share_has_columns_of_one_width() {
    let kind = |share: u16| Kind { share, align: Align::Left };
    let sides = |shares: [u16; 2]| sides(&Table { columns: shares.map(kind).to_vec(), ..Table::default() }, 144_000);
    assert_eq!(sides([1, 3]), [0.0, 0.6, 2.0], "the least width comes first");
    assert_eq!(sides([0, 3]), [0.0, 1.0, 2.0]);
}

#[test]
fn sixty_rows_take_three_sheets_with_the_header_first_on_each() {
    let rows = (1..=60).map(|row| vec![cell(&format!("Row {row}\nmore")), cell("x")]).collect();
    let (_, sheets) = on_paper(&table(2, vec![cell("Name"), cell("Value")], rows), &ProseOptions::default());
    assert_eq!(sheets.len(), 3);
    let top = 0.8 + PADDING;
    let mut found = Vec::new();
    for sheet in &sheets {
        let all = texts(sheet);
        let [name, value] = &all[..2] else { panic!("two heads") };
        assert_eq!((name.lines.as_slice(), value.lines.as_slice()), (["Name".to_owned()].as_slice(), ["Value".to_owned()].as_slice()));
        assert!((name.corner().1 - top).abs() < 1e-6, "the header is at the head of sheet {}: {:?}", sheet.number, name.corner());
        let head = if sheet.number == 1 { Part::Head { row: 0, column: 0 } } else { Part::Decoration };
        assert_eq!(name.tag, Tag { block: 0, part: head }, "a header that is shown again is decoration");
        let rows = first_column(sheet);
        assert!(
            all.iter().filter(|text| matches!(text.tag.part, Part::Cell { .. })).all(|text| text.corner().1 > name.bottom()),
            "rows are under it"
        );
        found.push(rows.len());
        assert_eq!(rows[0].1[0], format!("Row {}", rows[0].0));
    }
    assert_eq!(found, [20, 20, 20]);
}

#[test]
fn a_row_of_two_hundred_lines_is_cut_between_lines_and_each_is_shown_once() {
    let lines: Vec<String> = (1..=200).map(|line| format!("line {line}")).collect();
    let row = vec![cell(&lines.join("\n")), cell("beside")];
    let (_, sheets) = on_paper(&table(2, vec![cell("Name"), cell("Value")], vec![vec![cell("first"), cell("")], row]), &ProseOptions::default());
    let shown: Vec<String> = sheets.iter().flat_map(first_column).filter(|(row, _)| *row == 2).flat_map(|(_, lines)| lines).collect();
    assert_eq!(shown, lines);
    assert_eq!(sheets.len(), 5);
    let beside = |sheet: &Sheet| texts(sheet).iter().filter(|text| text.lines == ["beside"]).count();
    assert_eq!(sheets.iter().map(beside).collect::<Vec<_>>(), [1, 0, 0, 0, 0], "a short cell beside it is shown once");
    for sheet in &sheets {
        let area = sheet.height - 0.8;
        assert!(
            texts(sheet).iter().filter(|text| text.tag.block == 0).all(|text| text.bottom() <= area + 1e-6),
            "nothing runs over sheet {}",
            sheet.number
        );
    }
}

#[test]
fn a_header_that_takes_most_of_a_sheet_is_shown_once() {
    let header = vec![cell(&"many words\n".repeat(30))];
    let rows = (0..80).map(|_| vec![cell("x")]).collect();
    let (_, sheets) = on_paper(&table(1, header, rows), &ProseOptions::default());
    assert!(sheets.len() > 2);
    assert!(sheets[1..].iter().all(|sheet| texts(sheet).iter().all(|text| text.lines[0] != "many words")));
}

#[test]
fn a_cell_that_names_its_row_is_a_head_with_a_shade_behind_it() {
    let rows = vec![vec![cell("Kind"), cell("Task")]];
    let named = Table { columns: vec![Kind::default(); 2], header: Vec::new(), rows, row_heads: true };
    let (_, sheets) = on_paper(&report(vec![Block::Table(named)]), &ProseOptions::default());
    let parts: Vec<Part> = texts(&sheets[0]).iter().map(|text| text.tag.part).collect();
    assert_eq!(parts, [Part::Head { row: 0, column: 0 }, Part::Cell { row: 0, column: 1 }]);
    let fills = sheets[0].items.iter().filter(|item| matches!(item, Item::Fill { color, .. } if *color == SHADE)).count();
    let borders = sheets[0].items.iter().filter(|item| matches!(item, Item::Stroke { .. })).count();
    assert_eq!((fills, borders), (1, 1));
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the test's three columns are 0 to 2, exact in f64")]
fn a_column_puts_its_text_where_it_says() {
    let columns = [Align::Left, Align::Center, Align::Right].map(|align| Kind { share: 1, align }).to_vec();
    let rows = vec![vec![cell("x"), cell("x"), cell("x")]];
    let (_, sheets) = on_paper(&report(vec![Block::Table(Table { columns, header: Vec::new(), rows, row_heads: false })]), &ProseOptions::default());
    let all = texts(&sheets[0]);
    let third = (sheets[0].width - 1.6) / 3.0;
    let (left, width) = (|nth: usize| all[nth].corner().0 - 0.8 - third * nth as f64, all[0].laid.lines[0].width);
    assert!((left(0) - PADDING).abs() < 1e-3);
    assert!((left(1) - (third - width) / 2.0).abs() < 1e-3);
    assert!((left(2) - (third - width - PADDING)).abs() < 1e-3);
}

#[test]
fn a_cell_with_text_for_many_sheets_is_laid_out_in_parts_and_loses_nothing() {
    let words: Vec<String> = (0..9_000).map(|word| format!("w{word}")).collect();
    let rows = vec![vec![cell(&words.join(" ")), cell("beside")]];
    let (_, sheets) = on_paper(&table(2, Vec::new(), rows), &ProseOptions::default());
    let shown: Vec<String> = sheets.iter().flat_map(first_column).flat_map(|(_, lines)| lines).collect();
    assert_eq!(shown.join(" "), words.join(" "));
}
