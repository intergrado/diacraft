use super::*;
use crate::draw::route::P;
use diacraft_testkit::fixtures::stencil_box_steps;

/// 0 freely, 1 as needed, 2 never, 3 on crossover; 4, 5, 6 and anything else read as 0.
#[test]
fn a_code_reads_as_its_setting_and_every_other_number_as_freely() {
    for (code, want) in [(0.0, Reroute::Freely), (1.0, Reroute::AsNeeded), (2.0, Reroute::Never), (3.0, Reroute::OnCrossover)] {
        assert_eq!(Reroute::from_code(code), want, "{code}");
        assert_eq!(Reroute::from_code(code + 0.4), want, "{code} and a rounding");
    }
    // (A number half way between two codes is no code's: it reads as freely.)
    for code in [4.0, 5.0, 6.0, 7.0, 255.0, -1.0, 1.5, 2.5, 1.0e300, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(Reroute::from_code(code), Reroute::Freely, "{code}");
    }
}

#[test]
fn a_setting_goes_to_its_code_and_its_word_and_back() {
    for mode in Reroute::ALL {
        assert_eq!(Reroute::from_code(f64::from(mode.code())), mode);
        assert_eq!(Reroute::from_word(mode.word()), Some(mode));
    }
    assert_eq!(Reroute::from_word(" On-Crossover "), Some(Reroute::OnCrossover));
    assert_eq!(Reroute::from_word("AS NEEDED"), Some(Reroute::AsNeeded));
    for word in ["", "sometimes", "0", "free", "reroute freely"] {
        assert_eq!(Reroute::from_word(word), None, "{word:?}");
    }
    let codes: Vec<u8> = Reroute::ALL.iter().map(|r| r.code()).collect();
    assert_eq!(codes, [0, 1, 2, 3]);
}

/// A new drawing with the commands `steps` run on it.
fn session_with(steps: &[(&str, serde_json::Value)]) -> crate::Session {
    let mut s = crate::Session::new();
    for (command, params) in std::iter::once(&("file.new", serde_json::json!({}))).chain(steps) {
        s.execute(command, params).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
    }
    s
}

/// The drawn line of connector `id` of page 1, and its begin and end as its cells hold them.
fn drawn_and_ends(s: &crate::Session, id: u32) -> (Vec<P>, P, P) {
    let doc = s.document().unwrap();
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(reader.find(1, id).unwrap());
    let at = |x: &str, y: &str| (reader.number(&sheet, x), reader.number(&sheet, y));
    (crate::draw::hand::connector_path(doc, 1, id).unwrap().points, at("BeginX", "BeginY"), at("EndX", "EndY"))
}

fn apart(a: P, b: P) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The route of a connector that is never routed again follows its ends, a centre-to-centre one that a command made too (only a file's keeps its rows).
#[test]
fn a_centre_to_centre_connector_set_to_never_reroute_still_reaches_the_shape_that_moved() {
    use serde_json::json;
    for style in ["straight", "network", "centre_to_centre"] {
        let steps = [
            &stencil_box_steps(1, [[1.0, 1.0], [2.0, 2.0]])[..],
            &stencil_box_steps(2, [[6.0, 6.0], [7.0, 7.0]]),
            &[
                ("connector.add", json!({"from": {"id": 1, "point": 2}, "to": {"id": 2, "point": 0}})),
                ("connector.style", json!({"style": style, "ids": [3]})),
                ("connector.reroute", json!({"ids": [3], "mode": "never"})),
            ],
        ];
        let mut s = session_with(&steps.concat());
        s.execute("shape.move", &json!({"ids": [2], "dx": 1, "dy": -1})).unwrap();
        let (line, begin, end) = drawn_and_ends(&s, 3);
        assert!(
            apart(line[0], begin) < 1.0e-6 && apart(line[line.len() - 1], end) < 1.0e-6,
            "{style}: the line {line:?} does not reach the ends {begin:?} and {end:?}"
        );
    }
}

/// A path edited by hand, or set never to reroute, is carried by the two shapes it joins when they move together, and a command that names the
/// connector with them, as Select All does, moves nothing else.
#[test]
fn a_path_edited_by_hand_is_kept_when_the_connector_is_moved_together_with_both_its_shapes() {
    use serde_json::json;
    for mode in ["as_needed", "never", "on_crossover"] {
        for ids in [vec![1, 2], vec![1, 2, 3]] {
            let mut s = session_with(&[
                ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 1], [2, 2]]})),
                ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[3, 6], [4, 7]]})),
                ("connector.add", json!({"from": {"id": 1}, "to": {"id": 2}})),
                ("connector.edit_path", json!({"id": 3, "leg": 1, "to": 3.4})),
                ("connector.reroute", json!({"ids": [3], "mode": mode})),
            ]);
            let carried: Vec<P> = drawn_and_ends(&s, 3).0.iter().map(|p| (p.0 + 5.0, p.1)).collect();
            s.execute("shape.move", &json!({"ids": ids, "dx": 5, "dy": 0})).unwrap();
            let line = drawn_and_ends(&s, 3).0;
            assert!(
                line.len() == carried.len() && line.iter().zip(&carried).all(|(a, b)| apart(*a, *b) < 1.0e-6),
                "{mode}, {ids:?} moved: the line {line:?} is not the one that was edited, {carried:?}"
            );
        }
    }
}
