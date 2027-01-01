//! The limits of the data: what is past one is not taken, with its reason, and the file opens all the same.

use super::*;

/// `text`, `count` times.
fn times(count: usize, text: &str) -> String {
    text.repeat(count)
}

/// Asserts that a file with `inside` in its data opens, with the data when `why` is empty, and else without it and with that reason.
fn assert_taken(inside: &str, why: &str) {
    let drawing = read(&with_data(&format!("<sim:BPSimData>{inside}</sim:BPSimData>")));
    assert_eq!(drawing.pages.iter().map(|page| page.nodes.len()).sum::<usize>(), 2);
    let wanted = if why.is_empty() { (0, Vec::new()) } else { (1, vec![why.to_owned()]) };
    assert_eq!(noted(&drawing, class::SIMULATION_REFUSED), wanted);
    assert_eq!(drawing.simulation.data.len(), usize::from(why.is_empty()));
    if !why.is_empty() {
        assert_eq!(drawing.simulation, diacraft_bpmn::Simulation::default());
        assert_eq!(told(&drawing), [class::SIMULATION_REFUSED]);
    }
}

#[test]
fn a_file_may_have_64_scenarios() {
    assert_taken(&times(64, "<sim:Scenario/>"), "");
    assert_taken(&times(65, "<sim:Scenario/>"), "the simulation has more than 64 scenarios");
}

#[test]
fn a_file_may_have_100_000_entries() {
    let scenario = |count: usize| format!("<sim:Scenario>{}</sim:Scenario>", times(count, "<sim:ElementParameters/>"));
    assert_taken(&scenario(100_000), "");
    assert_taken(&format!("{}{}", scenario(100_000), scenario(1)), "the simulation has values for more than 100,000 elements");
}

#[test]
fn the_elements_of_the_data_stand_64_levels_deep_at_the_most() {
    let deep = |levels: usize| format!("{}{}", times(levels, "<acme:a>"), times(levels, "</acme:a>"));
    assert_taken(&deep(64), "");
    assert_taken(&deep(65), "the XML elements of the simulation stand more than 64 levels deep");
}

#[test]
fn the_calendars_of_a_file_have_4_mib_of_text() {
    let calendar = |bytes: usize| format!("<sim:Scenario><sim:Calendar>{}</sim:Calendar></sim:Scenario>", times(bytes, "x"));
    assert_taken(&calendar(4 << 20), "");
    assert_taken(&format!("{}{}", calendar(4 << 20), calendar(1)), "the calendars of the simulation have more than 4 MiB of text");
}

#[test]
fn a_file_may_have_500_000_elements_of_data() {
    assert_taken(&times(500_000, "<acme:a/>"), "");
    assert_taken(&times(500_001, "<acme:a/>"), "the simulation has more than 500,000 XML elements");
}

#[test]
fn the_seventeenth_data_is_refused() {
    let drawing = read(&with_data(&(1..=17).map(|at| data(&format!("S{at}"), "")).collect::<String>()));
    assert_eq!(drawing.simulation.data.len(), 16);
    assert_eq!(scenarios(&drawing).last(), Some(&vec!["S16"]));
    assert_eq!(noted(&drawing, class::SIMULATION_REFUSED), (1, vec!["the file has more than 16 parts with simulation data".to_owned()]));
}

/// The limits are those of all data together, so what comes after a large one may still be taken.
#[test]
fn data_that_does_not_fit_leaves_room_for_the_next() {
    let many = |id: &str, count: usize| format!("<sim:BPSimData>{}</sim:BPSimData>", times(count, &format!(r#"<sim:Scenario id="{id}"/>"#)));
    let drawing = read(&with_data(&format!("{}{}{}", many("a", 40), many("b", 30), many("c", 24))));
    let counts: Vec<(usize, &str)> = scenarios(&drawing).into_iter().map(|ids| (ids.len(), ids[0])).collect();
    assert_eq!(counts, [(40, "a"), (24, "c")]);
    assert_eq!(noted(&drawing, class::SIMULATION_REFUSED).0, 1);
}

/// The copy of the data is charged to the memory of the read. When there is not enough for it, the model opens without it.
#[test]
fn data_that_the_memory_does_not_hold_leaves_the_model() {
    let long = format!(r#"<sim:Scenario id="S" description="{}"/>"#, times(200_000, "x"));
    let text = with_data(&format!("<sim:BPSimData>{long}</sim:BPSimData>"));
    // The file three times, what is read of it, and not another copy of the data.
    let drawing = try_read(&text, text.len() * 3 + 60_000).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(noted(&drawing, class::SIMULATION_REFUSED), (1, vec!["there is not enough memory for it".to_owned()]));
    assert!(drawing.simulation.data.is_empty());
    let drawing = read(&text);
    assert!(size(&drawing.simulation.data[0]) == 2 && noted(&drawing, class::SIMULATION_REFUSED).0 == 0);
}
