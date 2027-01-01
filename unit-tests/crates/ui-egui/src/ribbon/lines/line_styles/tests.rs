use super::*;

/// Each row names the design of its index, in the engine's order: a macro's literal id that slipped would run another design under this one's name and picture.
#[test]
fn every_row_runs_the_design_of_its_own_index() {
    assert_eq!((BEGIN_MARKER_ITEMS.len(), END_MARKER_ITEMS.len(), DASH_STYLE_ITEMS.len()), (30, 30, 20));
    for (n, design) in END_DESIGNS.iter().enumerate() {
        for (items, key) in [(BEGIN_MARKER_ITEMS, "begin_marker"), (END_MARKER_ITEMS, "end_marker")] {
            let row = items[n];
            assert_eq!(row.label, design.name);
            assert_eq!(row.args, format!("{{\"{key}\":\"{}\"}}", design.id));
            assert!(matches!(row.sample, Sample::Marker { index, begin } if usize::from(index) == n && begin == (key == "begin_marker")));
        }
    }
    for (n, style) in DASH_STYLES.iter().enumerate() {
        let row = DASH_STYLE_ITEMS[n];
        assert_eq!(row.label, style.name);
        assert_eq!(row.args, format!("{{\"dash_style\":\"{}\"}}", style.id));
    }
}

/// A filled figure is drawn as a fan from its first point: each triangle of the fan turns the same way, so the fan covers the figure and nothing beside it.
#[test]
fn every_filled_figure_is_a_fan_from_its_first_point() {
    for design in &END_DESIGNS {
        for part in design.parts.iter().filter(|p| p.stroke.is_none()) {
            for figure in part.shapes {
                let (points, closed) = outline(figure);
                assert!(closed, "{}: a filled figure is closed", design.id);
                let (first, rest) = points.split_first().unwrap();
                let turns: Vec<f64> = rest
                    .windows(2)
                    .map(|w| (w[0].0 - first.0) * (w[1].1 - first.1) - (w[0].1 - first.1) * (w[1].0 - first.0))
                    .filter(|t| t.abs() > 1.0e-6)
                    .collect();
                assert!(turns.iter().all(|t| *t > 0.0) || turns.iter().all(|t| *t < 0.0), "{}: {turns:?}", design.id);
            }
        }
    }
}
