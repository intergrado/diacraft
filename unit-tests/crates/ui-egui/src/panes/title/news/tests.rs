use egui::accesskit::{Action, ActionRequest, NodeId, TreeId};
use egui::{Key, Modifiers, PointerButton, pos2};

use super::*;

/// The panes `open`, and no other.
fn only(open: &[Pane]) -> Open {
    Pane::ALL.map(|pane| open.contains(&pane))
}

#[test]
fn the_panes_of_the_first_look_are_no_news_and_every_change_after_it_is_said() {
    let mut news = PaneNews::default();
    assert_eq!(news.look(only(&[Pane::PanZoom])), None);
    assert_eq!(news.said, "");
    assert_eq!(news.look(only(&[Pane::PanZoom, Pane::SizePosition])), Some(Pane::SizePosition));
    assert_eq!(news.said, "Size & Position pane open");
    assert_eq!(news.look(only(&[Pane::PanZoom, Pane::SizePosition])), None);
    assert_eq!(news.said, "Size & Position pane open", "a frame that changes nothing leaves the words");
    assert_eq!(news.look(only(&[Pane::SizePosition])), None, "nothing opened");
    assert_eq!(news.said, "Pan & Zoom pane closed");
    assert_eq!(news.look(only(&[Pane::Issues])), Some(Pane::Issues));
    assert_eq!(news.said, "Size & Position pane closed, Issues pane open");
}

#[test]
fn a_key_counts_only_when_nothing_else_was_pressed_with_it() {
    let key = |pressed| Event::Key { key: Key::F3, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE };
    let click = Event::PointerButton { pos: pos2(1.0, 1.0), button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE };
    let asked = Event::AccessKitActionRequest(ActionRequest { action: Action::Click, target_tree: TreeId::ROOT, target_node: NodeId(1), data: None });
    let by_key = |events: &[Event]| {
        let mut news = PaneNews { by_key: true, ..PaneNews::default() };
        news.read_input(events);
        news.by_key
    };
    assert!(by_key(&[key(true)]));
    assert!(by_key(&[Event::PointerMoved(pos2(1.0, 1.0)), key(true), Event::Text("o".to_owned())]));
    for events in [vec![], vec![key(false)], vec![click.clone()], vec![key(true), click], vec![asked.clone()], vec![key(true), asked]] {
        assert!(!by_key(&events), "{events:?}");
    }
}

#[test]
fn the_title_asked_for_takes_the_keyboard_once() {
    let mut news = PaneNews { takes_keyboard: Some(Pane::Help), ..PaneNews::default() };
    assert!(news.asks_for(Pane::Help) && !news.asks_for(Pane::Issues));
    assert!(!news.take_keyboard_for(Pane::Issues));
    assert!(news.take_keyboard_for(Pane::Help));
    assert!(!news.take_keyboard_for(Pane::Help));
}
