use super::super::figure_of;
use super::super::render_agreement::every_builtin_master;

/// How many closed parts the tile of the built-in master `id` has.
fn parts(id: &str) -> usize {
    let master = every_builtin_master().into_iter().find(|master| master.id == id).unwrap_or_else(|| panic!("no master {id}"));
    figure_of(&master).unwrap().areas.len()
}

/// Its 449 days and names of days are a point wide: each month is a box under its title, and the year's title stands over them all.
#[test]
fn a_year_is_drawn_as_its_months_and_a_month_as_its_days() {
    assert_eq!(parts("calendar.year"), 1 + 12 + 12);
    assert!(parts("calendar.month") > 35);
}
