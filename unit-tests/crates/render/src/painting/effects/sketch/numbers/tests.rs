use super::*;

#[test]
fn a_shapes_numbers_start_at_the_number_after_its_seed_plus_its_id() {
    assert_eq!(Numbers::start(2006, 3), Numbers(669_694_554));
    assert_eq!(Numbers::start(4000, 4), Numbers(982_095_709));
    assert_eq!(Numbers::start(9514, 2), Numbers(870_240_029));
}

#[test]
fn a_draw_gives_the_next_number_below_2_to_the_30() {
    let mut numbers = Numbers(0);
    assert_eq!(numbers.draw(), 12_345);
    assert_eq!(numbers.draw(), (12_345_u64 * 1_103_515_245 + 12_345) as u32 & ((1 << 30) - 1));
    let mut largest = Numbers((1 << 30) - 1);
    for _ in 0..1_000 {
        assert!(largest.draw() < 1 << 30);
    }
}

#[test]
fn a_huge_id_wraps() {
    let mut numbers = Numbers::start(u16::MAX, u32::MAX);
    assert!(numbers.draw() < 1 << 30);
    assert_eq!(Numbers::start(0, u32::MAX).0, (12_345_u64 + u64::from(u32::MAX)) as u32 & ((1 << 30) - 1));
}

#[test]
fn skipping_is_drawing_that_many_times() {
    for count in [0_u64, 1, 2, 3, 7, 26, 1_000, 65_537] {
        let mut drawn = Numbers::start(9, 1);
        let mut skipped = drawn;
        for _ in 0..count {
            drawn.draw();
        }
        skipped.skip(count);
        assert_eq!(skipped, drawn, "{count} draws");
    }
}
