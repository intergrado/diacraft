use super::*;

#[test]
fn every_unit_has_its_word_and_no_other_word_is_one() {
    for unit in UNITS {
        assert_eq!(read(write(unit)), Some(unit));
    }
    assert_eq!(read(" min "), Some(TimeUnit::Minute));
    for word in ["", "week", "Min", "minute", "hours"] {
        assert_eq!(read(word), None, "{word}");
    }
}

#[test]
fn a_cost_for_a_minute_is_sixty_times_as_much_for_an_hour() {
    for (cost, hour) in [(0.1, 6.0), (0.07, 4.2), (1.0 / 3.0, 20.0), (0.0, 0.0)] {
        assert_eq!(cost_for_each(cost, TimeUnit::Minute, TimeUnit::Hour), hour, "{cost}");
        assert_eq!(cost_for_each(hour, TimeUnit::Hour, TimeUnit::Minute), cost, "{cost}");
    }
    assert_eq!(cost_for_each(-0.1, TimeUnit::Minute, TimeUnit::Hour), -6.0);
}
