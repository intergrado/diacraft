use serde_json::json;

use super::*;

fn pane(side: &str) -> PanePrefs {
    PanePrefs { open: true, side: side.to_owned(), share: 1.0, ..PanePrefs::default() }
}

#[test]
fn what_the_window_does_not_know_is_left_out_and_said_and_the_rest_holds() {
    let mut kept = DocksPrefs {
        sizes: DockSizes { left: 300.0, right: f64::NAN, top: -5.0, bottom: 200.0 },
        panes: BTreeMap::from([
            ("pan_zoom".to_owned(), pane("left")),
            ("Pan & Zoom".to_owned(), pane("left")),
            ("no_such_pane".to_owned(), pane("left")),
            ("shapes".to_owned(), pane("top")),
            ("comments".to_owned(), pane("middle")),
            ("issues".to_owned(), PanePrefs { x: f64::INFINITY, width: 1.0e9, ..pane("right") }),
        ]),
        ..DocksPrefs::default()
    };
    let notes = kept.bring_into_range();
    assert_eq!(notes, ["The arrangement of the panes left out 7 values of the settings: unknown or out of range."]);
    assert_eq!(kept.sizes, DockSizes { left: 300.0, bottom: 200.0, ..DockSizes::default() });
    assert_eq!(kept.panes.keys().collect::<Vec<_>>(), ["comments", "issues", "pan_zoom", "shapes"], "a window is named by its word");
    assert_eq!((kept.panes["comments"].side.as_str(), kept.panes["comments"].open), ("", true));
    assert_eq!((kept.panes["issues"].x, kept.panes["issues"].width, kept.panes["issues"].side.as_str()), (0.0, 0.0, "right"));
    assert_eq!(kept.panes["shapes"], pane("top"));
    assert!(kept.bring_into_range().is_empty(), "once is enough");
}

/// A word where a number belongs, a number where a table belongs: each costs itself, and what stands beside it is read.
#[test]
fn a_value_of_another_kind_costs_itself_alone() {
    let mut kept = DocksPrefs::from(json!({
        "sizes": {"top": "high", "left": 320},
        "shapes_sizes": 3,
        "panes": {
            "size_position": {"open": true, "side": "left", "share": "much", "a_key_of_tomorrow": 1},
            "format_shape": {"open": 3, "side": "top"},
            "comments": [],
        },
    }));
    assert_eq!((kept.sizes, kept.shapes_sizes), (DockSizes { left: 320.0, ..DockSizes::default() }, DockSizes::default()));
    assert_eq!(kept.panes["size_position"], PanePrefs { share: 0.0, ..pane("left") });
    assert_eq!(kept.panes["format_shape"], PanePrefs { side: "top".to_owned(), ..PanePrefs::default() });
    assert_eq!(kept.bring_into_range(), ["The arrangement of the panes left out 5 values of the settings: unknown or out of range."]);
    assert!(kept.bring_into_range().is_empty(), "once is enough");
    assert!(DocksPrefs::from(json!({})).bring_into_range().is_empty());
    assert_eq!(DocksPrefs::from(json!("left")).bring_into_range().len(), 1);
}

#[test]
fn an_arrangement_that_holds_is_not_touched() {
    let mut kept = DocksPrefs { panes: BTreeMap::from([("pan_zoom".to_owned(), pane("bottom"))]), ..DocksPrefs::default() };
    let before = kept.clone();
    assert!(kept.bring_into_range().is_empty());
    assert_eq!(kept, before);
    assert!(DocksPrefs::default().bring_into_range().is_empty());
}

#[test]
fn a_place_on_the_desktop_can_be_less_than_0_and_has_a_bound_on_both_sides() {
    let outside = |x: f64, y: f64| {
        let outside = OutsidePrefs { now: true, at: Some([x, y]), unit: 1.0, width: 300.0, height: 0.0 };
        let mut kept = DocksPrefs {
            panes: BTreeMap::from([("pan_zoom".to_owned(), PanePrefs { outside: Some(outside), ..pane("left") })]),
            ..DocksPrefs::default()
        };
        let notes = kept.bring_into_range();
        assert_eq!(notes.is_empty(), kept.panes["pan_zoom"].outside == Some(outside), "what is left out is said: {notes:?}");
        kept.panes["pan_zoom"].outside.is_some()
    };
    assert!(outside(-400.0, -1080.0) && outside(3840.0, 60.0));
    assert!(!outside(-1.0e6, 0.0) && !outside(0.0, 1.0e6) && !outside(f64::NAN, 0.0));
}
