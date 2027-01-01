//! A timeline's bar is a thing: each of its forms is filled white, under a theme too, so that a click inside it takes it and what lies behind it is hidden.

use diacraft_engine::formatting::{Rgb, look_of};
use serde_json::json;

use crate::draw::shapes::edit::id_of;
use crate::{blank_session, run};

/// Every bar, the block timeline first: the expanded one is dropped on a page that holds a timeline to zoom into.
const BARS: [&str; 6] = [
    "timeline.block-timeline",
    "timeline.line-timeline",
    "timeline.cylindrical-timeline",
    "timeline.expanded-timeline",
    "timeline.rule-timeline",
    "timeline.divided-timeline",
];

#[test]
fn the_bar_of_every_timeline_is_filled_white_under_a_theme_too() {
    for theme in [None, Some("tidepool")] {
        let mut s = blank_session();
        if let Some(theme) = theme {
            run(&mut s, "theme.apply", json!({"theme": theme}));
        }
        for bar in BARS {
            let id = id_of(&run(&mut s, "shape.drop", json!({"master": bar, "page": 1, "x": 5.0, "y": 4.0})));
            let looks = look_of(s.document().expect("a drawing"), 1, &[id]).expect("the look of the bar");
            assert_eq!(looks.first().and_then(|look| look.fill), Some(Rgb(255, 255, 255)), "{bar} under {theme:?}");
        }
    }
}
