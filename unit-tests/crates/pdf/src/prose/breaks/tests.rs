use diacraft_testkit_base::rng::SplitMix;

use super::*;

const INCH: u32 = 72_000;

/// Sheets of 9 inches, whichever way they are turned.
const NINE: Rooms = Rooms { upright: 9 * INCH, turned: 9 * INCH };

/// A band of `inches` that is not cut.
fn block(inches: u32) -> Extent {
    Extent { line: inches * INCH, lines: 1, whole: true, ..Extent::default() }
}

/// A text of `lines` lines of an inch.
fn text(lines: u32) -> Extent {
    Extent { line: INCH, lines, ..Extent::default() }
}

fn heading() -> Extent {
    Extent { leads: true, ..block(1) }
}

/// The sheet, the band, the lines and the height down in inches of each piece.
fn placed(bands: &[Extent]) -> Vec<(usize, usize, Range<u32>, u32)> {
    let found = breaks(bands, NINE, usize::MAX).unwrap();
    found.pieces.into_iter().map(|piece| (piece.sheet, piece.band, piece.lines, piece.y / INCH)).collect()
}

#[test]
fn ten_blocks_stand_on_the_sheets_their_heights_say() {
    let bands: Vec<Extent> = [4, 3, 3, 5, 4, 9, 1, 2, 7, 1].into_iter().map(block).collect();
    let sheets: Vec<(usize, u32)> = placed(&bands).into_iter().map(|(sheet, _, _, y)| (sheet, y)).collect();
    assert_eq!(sheets, [(0, 0), (0, 4), (1, 0), (1, 3), (2, 0), (3, 0), (4, 0), (4, 1), (5, 0), (5, 7)]);
}

#[test]
fn the_room_above_a_band_is_left_out_at_the_head_of_a_sheet() {
    let spaced = Extent { before: INCH, ..block(4) };
    assert_eq!(placed(&[spaced, spaced, spaced]), [(0, 0, 0..1, 0), (0, 1, 0..1, 5), (1, 2, 0..1, 0)]);
}

#[test]
fn a_heading_whose_first_two_lines_do_not_fit_moves_with_them() {
    assert_eq!(placed(&[block(7), heading(), text(5)]), [(0, 0, 0..1, 0), (1, 1, 0..1, 0), (1, 2, 0..5, 1)]);
    assert_eq!(placed(&[block(6), heading(), text(5)]), [(0, 0, 0..1, 0), (0, 1, 0..1, 6), (0, 2, 0..2, 7), (1, 2, 2..5, 0)], "two lines fit");
}

#[test]
fn headings_in_a_row_stand_with_the_first_lines_under_the_last() {
    let found = placed(&[block(6), heading(), heading(), text(4)]);
    assert_eq!(found, [(0, 0, 0..1, 0), (1, 1, 0..1, 0), (1, 2, 0..1, 1), (1, 3, 0..4, 2)]);
}

#[test]
fn a_heading_stands_with_the_whole_picture_under_it() {
    assert_eq!(placed(&[block(2), heading(), block(7)]), [(0, 0, 0..1, 0), (1, 1, 0..1, 0), (1, 2, 0..1, 1)]);
}

#[test]
fn a_heading_above_what_fits_no_sheet_with_it_stays_where_it_is() {
    assert_eq!(placed(&[block(2), heading(), block(9)]), [(0, 0, 0..1, 0), (0, 1, 0..1, 2), (1, 2, 0..1, 0)]);
}

#[test]
fn a_text_of_three_lines_with_room_for_two_moves_as_a_whole() {
    assert_eq!(placed(&[block(7), text(3)]), [(0, 0, 0..1, 0), (1, 1, 0..3, 0)]);
}

#[test]
fn a_text_leaves_no_single_line_behind_or_ahead() {
    assert_eq!(placed(&[block(8), text(4)]), [(0, 0, 0..1, 0), (1, 1, 0..4, 0)], "one line would stay behind");
    assert_eq!(placed(&[block(6), text(4)]), [(0, 0, 0..1, 0), (0, 1, 0..2, 6), (1, 1, 2..4, 0)], "one line would go ahead");
}

#[test]
fn a_row_taller_than_a_sheet_is_cut_under_the_header_shown_again() {
    let header = Extent { leads: true, ..block(1) };
    let row = Extent { again: INCH, whole: true, ..text(17) };
    let found = breaks(&[header, row], NINE, usize::MAX).unwrap();
    let pieces: Vec<(usize, Range<u32>, u32, bool)> =
        found.pieces.into_iter().map(|piece| (piece.sheet, piece.lines, piece.y / INCH, piece.again)).collect();
    assert_eq!(pieces, [(0, 0..1, 0, false), (0, 0..8, 1, false), (1, 8..15, 1, true), (2, 15..17, 1, true)]);
}

#[test]
fn a_turned_band_has_a_sheet_of_its_kind_and_the_next_band_does_not_stand_on_it() {
    let turned = Extent { turned: true, ..block(2) };
    let found = breaks(&[text(2), turned, text(2)], Rooms { upright: 9 * INCH, turned: 6 * INCH }, usize::MAX).unwrap();
    assert_eq!(found.sheets, [false, true, false]);
    assert_eq!(found.pieces.iter().map(|piece| piece.sheet).collect::<Vec<_>>(), [0, 1, 2]);
    let first = breaks(&[turned], NINE, usize::MAX).unwrap();
    assert_eq!(first.sheets, [true], "the first sheet too");
}

#[test]
fn a_band_that_starts_a_sheet_starts_no_second_one() {
    let start = Extent { starts: true, ..block(1) };
    assert_eq!(placed(&[start, start]), [(0, 0, 0..1, 0), (1, 1, 0..1, 0)]);
}

#[test]
fn more_sheets_than_the_most_are_none_at_all() {
    let bands = [block(9), block(9), block(9)];
    assert!(breaks(&bands, NINE, 2).is_none());
    assert_eq!(breaks(&bands, NINE, 3).unwrap().sheets.len(), 3);
    assert_eq!(breaks(&[], NINE, 1).unwrap().sheets, [false], "a report of nothing has a sheet");
}

/// A band of any small heights.
fn any(rng: &mut SplitMix) -> Extent {
    let mut below = |most: usize| u32::try_from(rng.below(most)).unwrap();
    Extent {
        before: below(4),
        around: below(3),
        line: below(6),
        lines: 1 + below(30),
        again: below(4),
        starts: below(9) == 0,
        leads: below(4) == 0,
        whole: below(3) == 0,
        turned: below(6) == 0,
    }
}

#[test]
fn any_heights_give_every_line_one_sheet_in_order_and_leave_no_sheet_empty() {
    let mut rng = SplitMix(7);
    for _ in 0..4_000 {
        let bands: Vec<Extent> = (0..rng.below(14)).map(|_| any(&mut rng)).collect();
        let mut room = || u32::try_from(rng.below(40)).unwrap();
        let rooms = Rooms { upright: room(), turned: room() };
        let found = breaks(&bands, rooms, usize::MAX).unwrap();
        let said = format!("{bands:?} on {rooms:?}: {found:?}");
        // How far each sheet is filled, none while nothing stands on it: a line may have no height.
        let (mut next, mut sheet, mut filled) = ((0, 0), 0, vec![None; found.sheets.len()]);
        for piece in &found.pieces {
            let band = bands[piece.band];
            assert_eq!((piece.band, piece.lines.start), next, "the lines are in order: {said}");
            next = if piece.lines.end == band.lines { (piece.band + 1, 0) } else { (piece.band, piece.lines.end) };
            assert!(piece.sheet == sheet || piece.sheet == sheet + 1, "no sheet is passed over: {said}");
            sheet = piece.sheet;
            assert_eq!(found.sheets[sheet], band.turned, "a band stands on a sheet of its kind: {said}");
            assert!(piece.y >= filled[sheet].unwrap_or(0), "nothing lies over the band above: {said}");
            let end = piece.y + height(&band, piece.lines.end - piece.lines.start);
            let room = if band.turned { rooms.turned } else { rooms.upright };
            assert!(end <= room || (filled[sheet].is_none() && piece.lines.len() == 1), "only one line that no sheet holds runs over: {said}");
            filled[sheet] = Some(end);
        }
        assert_eq!(next, (bands.len(), 0), "every line stands somewhere: {said}");
        assert!(bands.is_empty() || filled.iter().all(Option::is_some), "no sheet is empty: {said}");
    }
}

#[test]
fn any_heights_keep_a_heading_with_what_follows_and_two_lines_together() {
    let mut rng = SplitMix(11);
    for _ in 0..4_000 {
        let bands: Vec<Extent> = (0..rng.below(14)).map(|_| any(&mut rng)).collect();
        // Room for four lines of any band under a header, so that only the rules part them.
        let rooms = Rooms { upright: 30, turned: 32 };
        let found = breaks(&bands, rooms, usize::MAX).unwrap();
        let said = format!("{bands:?}: {found:?}");
        for piece in found.pieces.iter().filter(|piece| bands[piece.band].lines > 1) {
            assert!(piece.lines.len() >= 2, "a line stands alone: {said}");
        }
        for (at, pair) in bands.windows(2).enumerate() {
            let [heading, next] = pair else { continue };
            let least = heading.again + height(heading, heading.lines) + next.before + height(next, next.lines);
            if heading.leads && !next.leads && !next.starts && next.turned == heading.turned && least <= 30 {
                let last = found.pieces.iter().rfind(|piece| piece.band == at).unwrap();
                let first = found.pieces.iter().find(|piece| piece.band == at + 1).unwrap();
                assert_eq!(last.sheet, first.sheet, "a heading stands alone: {said}");
            }
        }
    }
}
