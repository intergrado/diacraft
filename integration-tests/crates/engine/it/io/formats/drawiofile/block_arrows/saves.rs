//! A wide arrow, a pair of lines and a plain arrow saved as a draw.io file: the keys are the file's, and three saves and opens give the same drawing.

use diacraft_doc::Document;
use serde_json::json;

use super::{ARROW, P, assert_follows_headed, between, outline};
use crate::io::formats::drawiofile::drawio_edge_glue::{doc, drawn, edge, ids_in_order, near, opened, way};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reader_classes, reopen, save, style_of};
use crate::run;

/// A free connector of `style` through three points.
fn bent(style: &str) -> String {
    let ends = "<mxPoint x=\"100\" y=\"100\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"300\" as=\"targetPoint\"/>";
    edge("e", style, "", "", &format!("{ends}{}", way(&[(300.0, 100.0), (300.0, 300.0)])))
}

/// The only connector's outline after each of three saves and opens, with the file.
fn three_times(cells: &str, mut check: impl FnMut(usize, &str, &str)) -> Vec<Vec<P>> {
    let (s, _dir) = opened(cells);
    let connector = |doc: &Document| *ids_in_order(doc).last().expect("a connector");
    let mut now = doc(&s).clone();
    let mut outlines = vec![outline(&now, connector(&now))];
    for round in 1..=3 {
        let (xml, saved) = save(&now);
        assert!(saved.written.notes.is_empty(), "round {round}: {:?}", saved.written.notes);
        check(round, &xml, &format!("s{}", connector(&now)));
        assert_eq!(reader_classes(&xml), Vec::<String>::new(), "round {round}: nothing of it is left out or drawn as something near");
        now = reopen(&xml);
        outlines.push(outline(&now, connector(&now)));
    }
    outlines
}

/// Every outline is the first, to the hundredth of a px that a file holds.
fn assert_one(outlines: &[Vec<P>], what: &str) {
    for (round, got) in outlines.iter().enumerate() {
        assert_eq!(got.len(), outlines[0].len(), "{what}, round {round}");
        for (got, want) in got.iter().zip(&outlines[0]) {
            near(*got, *want, 0.03, &format!("{what}, round {round}"));
        }
    }
}

#[test]
fn every_key_of_a_wide_arrow_is_written_as_it_was() {
    let keys = [
        ("shape", "flexArrow"),
        ("startArrow", "block"),
        ("endArrow", "classic"),
        ("startFill", "0"),
        ("width", "24"),
        ("startWidth", "12.5"),
        ("endWidth", "30"),
        ("startSize", "4"),
        ("endSize", "9.33"),
        ("fillColor", "#FFEEAA"),
        ("strokeColor", "#336699"),
        ("strokeWidth", "2"),
        ("fillOpacity", "60"),
        ("dashed", "1"),
        ("rounded", "1"),
    ];
    let style: String = keys.iter().map(|(key, value)| format!("{key}={value};")).collect();
    let outlines = three_times(&bent(&style), |round, xml, id| {
        for (key, value) in keys {
            assert_eq!(key_of(xml, id, key).as_deref(), Some(value), "round {round}: {}", style_of(xml, id));
        }
        assert_eq!(xml.matches("edge=\"1\"").count(), 1, "round {round}: it is an edge, glued at no end as it is");
        assert_eq!(key_of(xml, id, "arcSize"), None, "round {round}");
    });
    assert_one(&outlines, "every key");
}

#[test]
fn a_hollow_arrow_stays_hollow_and_one_with_no_heads_has_none() {
    let outlines = three_times(&bent("shape=flexArrow;endArrow=none;rounded=0;width=16;"), |round, xml, id| {
        for (key, value) in [("startArrow", "none"), ("endArrow", "none"), ("rounded", "0"), ("width", "16")] {
            assert_eq!(key_of(xml, id, key).as_deref(), Some(value), "round {round}: {}", style_of(xml, id));
        }
        assert!(key_of(xml, id, "fillColor").is_none_or(|colour| colour == "none"), "round {round}: {}", style_of(xml, id));
    });
    assert_one(&outlines, "hollow");
}

#[test]
fn a_link_and_a_plain_arrow_go_back_by_their_names() {
    let outlines = three_times(&bent("shape=link;width=9;rounded=0;strokeWidth=2;"), |round, xml, id| {
        for (key, value) in [("shape", "link"), ("width", "9"), ("strokeWidth", "2")] {
            assert_eq!(key_of(xml, id, key).as_deref(), Some(value), "round {round}: {}", style_of(xml, id));
        }
    });
    assert_one(&outlines, "a link");
    let outlines = three_times(&bent("shape=arrow;fillColor=#00ff00;"), |round, xml, id| {
        assert_eq!(key_of(xml, id, "shape").as_deref(), Some("arrow"), "round {round}: {}", style_of(xml, id));
        assert_eq!(key_of(xml, id, "width"), None, "round {round}: draw.io reads none");
        assert_eq!(key_of(xml, id, "fillColor").as_deref(), Some("#00FF00"), "round {round}");
    });
    assert_one(&outlines, "a plain arrow");
}

/// A plain arrow made wider is written as a wide arrow without the bends of its route, so its outline runs from end to end.
#[test]
fn a_wider_plain_arrow_is_written_without_the_bends_of_its_route() {
    let (mut s, _dir) = opened(&bent("shape=arrow;"));
    let id = *ids_in_order(doc(&s)).last().expect("a connector");
    run(&mut s, "shape.size", json!({"ids": [id], "height": 0.44}));
    let (xml, _) = save(doc(&s));
    assert_eq!(key_of(&xml, &format!("s{id}"), "shape").as_deref(), Some("flexArrow"), "{}", style_of(&xml, &format!("s{id}")));
    let back = reopen(&xml);
    let connector = *ids_in_order(&back).last().expect("a connector");
    let route = drawn(&back, connector);
    assert_eq!(route.len(), 2, "the route of a plain arrow has no bends: {route:?}");
    // (It keeps the head of a plain arrow, which is longer than a wide arrow's own.)
    assert_follows_headed(&back, connector, (44.0, 10.0), "a wider plain arrow");
}

#[test]
fn a_glued_arrow_and_a_curved_one_come_back() {
    let outlines = three_times(&between(ARROW), |round, xml, id| {
        assert!(xml.contains("source=") && xml.contains("target="), "round {round}: glued at both ends");
        assert_eq!(key_of(xml, id, "shape").as_deref(), Some("flexArrow"), "round {round}");
    });
    assert_one(&outlines, "glued");
    let outlines = three_times(&bent("shape=flexArrow;curved=1;endArrow=classic;width=20;"), |round, xml, id| {
        assert_eq!((key_of(xml, id, "curved").as_deref(), key_of(xml, id, "shape").as_deref()), (Some("1"), Some("flexArrow")), "round {round}");
    });
    assert_one(&outlines, "curved");
}

#[test]
fn an_action_that_a_person_gave_an_arrow_is_told_as_lost_and_its_own_handle_is_not() {
    let (mut s, _dir) = opened(&bent("shape=flexArrow;endArrow=classic;"));
    let told = |doc: &Document| save(doc).1.written.notes.iter().map(|note| (note.class.clone(), note.count)).collect::<Vec<_>>();
    assert!(told(doc(&s)).is_empty(), "{:?}", told(doc(&s)));
    let id = *ids_in_order(doc(&s)).last().expect("a connector");
    run(&mut s, "sheet.add_section", json!({"id": id, "section": "Actions"}));
    run(&mut s, "sheet.add_row", json!({"id": id, "section": "Actions", "name": "Mine"}));
    assert_eq!(told(doc(&s)), [("drawio_write_behaviour_dropped".to_owned(), 1)]);
}
