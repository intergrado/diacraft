use super::*;

#[test]
fn every_family_draws_each_position_with_a_frame_and_steps_its_ink_by_rank() {
    for look in Look::ALL {
        let inks: Vec<Rgb> = Kind::POSITIONS.iter().map(|k| rank_ink(look, *k)).collect();
        assert_ne!(inks.first(), inks.get(1), "{look:?}: the manager is lighter than the executive");
        for kind in Kind::POSITIONS {
            let design = position(look, kind, (1.6, 0.9));
            let frames = design.members.iter().filter(|m| m.part == "frame").count();
            assert_eq!(frames, usize::from(look != Look::Compact), "{look:?} {kind:?}: one frame, none on a Compact card");
            let count = design.members.len();
            let want = match look {
                Look::Stack | Look::Tab => 3,
                Look::Compact => 4,
                _ => 2,
            };
            assert_eq!(count, want, "{look:?} {kind:?}: M4's members");
            assert!(!design.card.paths.is_empty(), "{look:?} {kind:?}");
            if let Some(at) = band(look, kind) {
                assert_eq!(design.members[at].part, "look", "{look:?} {kind:?}: the band is a look");
            }
        }
    }
}

#[test]
fn the_words_of_a_round_card_take_the_width_of_its_circle_and_stay_inside_it_down_to_the_foot_of_the_names_block() {
    // The sizes of the six positions that hold a name, in inches (M5).
    for (kind, size) in [
        (Kind::Executive, 1.75),
        (Kind::Manager, 1.480_787_4),
        (Kind::Position, 1.346_141_7),
        (Kind::Assistant, 1.346_141_7),
        (Kind::Consultant, 1.211_535_4),
        (Kind::Vacancy, 1.211_535_4),
    ] {
        let place = place(Look::Round, kind, (size, size));
        let (left, right) = (place.wide.0.0, place.wide.1.0);
        assert!(right - left > 0.6, "{kind:?}: the words are as wide as the circle allows: {left} to {right}");
        for x in [left, right] {
            for y in [place.foot, place.title.1] {
                assert!((x - 0.5).powi(2) + (y - 0.5).powi(2) <= 0.25, "{kind:?}: the corner ({x}, {y}) of the words is outside the circle");
            }
        }
    }
}
