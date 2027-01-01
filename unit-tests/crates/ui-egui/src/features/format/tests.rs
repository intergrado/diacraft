use super::*;

#[test]
fn a_step_goes_to_the_next_size_of_the_list() {
    assert_eq!(step_size(12.0, true), 14.0);
    assert_eq!(step_size(12.0, false), 11.0);
    assert_eq!(step_size(11.5, true), 12.0);
    assert_eq!(step_size(11.5, false), 11.0);
    assert_eq!(step_size(72.0, true), 84.0);
    assert_eq!(step_size(6.0, false), 5.0);
    assert_eq!(step_size(1.0, false), 1.0);
    assert_eq!(step_size(999.0, true), 1000.0);
    assert_eq!(step_size(f64::NAN, true), 14.0);
    // The size a file holds as inches times 72 is a little off a whole number.
    assert_eq!(step_size(11.999999999999998, true), 14.0);
}

#[test]
fn a_mixed_selection_shows_nothing_and_a_toggle_is_half_pressed() {
    let look = |id: u32, bold: bool| ShapeLook {
        id,
        fill: None,
        line: None,
        weight: 0.75,
        pattern: 1,
        begin_arrow: 0,
        end_arrow: 0,
        begin_arrow_size: 2,
        end_arrow_size: 2,
        dash_style: None,
        begin_marker: None,
        end_marker: None,
        begin_arrow_master: None,
        end_arrow_master: None,
        rounding: 0.0,
        weight_unit: diacraft_units::Unit::Point,
        rounding_unit: diacraft_units::Unit::Inch,
        font: None,
        size: 12.0,
        bold,
        italic: false,
        underline: false,
        strike: false,
        double_underline: false,
        double_strike: false,
        color: Rgb(0, 0, 0),
        align: Align::Center,
        valign: VAlign::Middle,
        bullet: 0,
        ind_left: 0.0,
        case: Case::Normal,
        direction: Direction::LeftToRight,
        position: diacraft_engine::formatting::Position::Normal,
        vertical: false,
        open_body: None,
        fx: diacraft_engine::formatting::FxLook {
            fill_pattern: 0,
            fill_transparency: 0.0,
            fill_background: None,
            line_transparency: 0.0,
            line_cap: 0,
            compound: 0,
            gradient: None,
            line_gradient: None,
            shadow: None,
            shadow_theme: None,
            sketch: None,
            sketch_held: Default::default(),
            fill_pattern_master: None,
            line_pattern_master: None,
            effects: Default::default(),
            effect_themes: Vec::new(),
        },
    };
    let view = |bolds: &[bool]| FormatView {
        key: (0, 0, 1, Vec::new(), true, true),
        looks: bolds.iter().enumerate().map(|(i, b)| look(u32::try_from(i).unwrap_or(0), *b)).collect(),
    };
    assert_eq!(view(&[]).mix(|l| l.bold), Mix::Nothing);
    assert_eq!(view(&[true, true]).mix(|l| l.bold), Mix::One(true));
    assert_eq!(view(&[true, false]).mix(|l| l.bold), Mix::Mixed);
    assert_eq!(view(&[true, true]).pressed(|l| l.bold), Pressed::On);
    assert_eq!(view(&[true, false]).pressed(|l| l.bold), Pressed::Part);
    assert_eq!(view(&[false, false]).pressed(|l| l.bold), Pressed::Off);
}

/// The next shape shown follows Apply Theme to New Shapes at once, though the change of it is no revision of the drawing.
#[test]
fn the_next_shapes_look_is_read_again_when_apply_theme_to_new_shapes_changes() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &serde_json::json!({})).unwrap();
    session.execute("theme.apply", &serde_json::json!({"theme": "tidepool"})).unwrap();
    let mut app = DiacraftApp::new(session, None);
    app.refresh_next_view();
    let themed = app.ui.format.next.as_ref().unwrap().looks[0].fill;
    app.session.set_apply_theme_to_new_shapes(false);
    app.refresh_next_view();
    let plain = app.ui.format.next.as_ref().unwrap().looks[0].fill;
    assert_ne!(themed, plain);
}
