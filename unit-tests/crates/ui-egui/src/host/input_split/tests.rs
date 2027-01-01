use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_engine::Session;
use egui::{Context, Event, ImeEvent, Key, Modifiers, PointerButton, Pos2, RawInput, ViewportEvent, ViewportId, pos2, vec2};

use super::InputSplit;
use crate::app::DiacraftApp;

/// How far a pointer may go and still click, in points.
const CLICK: f32 = 6.0;

#[derive(Debug)]
struct Dropped(PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        Err("not read".to_owned())
    }
}

fn moved(x: f32) -> Event {
    Event::PointerMoved(pos2(x, 0.0))
}

fn pressed(x: f32) -> Event {
    button(x, true)
}

fn released(x: f32) -> Event {
    button(x, false)
}

fn button(x: f32, pressed: bool) -> Event {
    Event::PointerButton { pos: Pos2::new(x, 0.0), button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
}

fn delete_key() -> Event {
    Event::Key { key: Key::Delete, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

/// What each frame is given when `events` arrive at once and nothing more follows.
fn frames(events: Vec<Event>) -> Vec<Vec<Event>> {
    let mut split = InputSplit::default();
    let mut input = events;
    let mut given = Vec::new();
    for pass in 0..64 {
        split.cut(pass, CLICK, false, &mut input);
        given.push(std::mem::take(&mut input));
        if !split.waiting() {
            break;
        }
    }
    given
}

#[test]
fn a_press_the_moves_and_the_release_are_a_frame_each() {
    let given = frames(vec![moved(0.0), pressed(0.0), moved(10.0), moved(20.0), released(20.0)]);
    assert_eq!(given, [vec![moved(0.0), pressed(0.0)], vec![moved(10.0), moved(20.0)], vec![released(20.0)]]);
}

#[test]
fn a_click_is_one_frame_with_or_without_a_small_move() {
    let still = vec![moved(0.0), pressed(0.0), released(0.0)];
    assert_eq!(frames(still.clone()), [still]);
    let jitter = vec![pressed(0.0), moved(3.0), released(3.0)];
    assert_eq!(frames(jitter.clone()), [jitter]);
}

#[test]
fn what_comes_after_the_release_waits_for_it() {
    let given = frames(vec![pressed(0.0), moved(20.0), released(20.0), delete_key()]);
    assert_eq!(given, [vec![pressed(0.0)], vec![moved(20.0)], vec![released(20.0)], vec![delete_key()]]);
}

#[test]
fn two_drags_are_given_one_after_the_other_in_order() {
    let given = frames(vec![pressed(0.0), moved(20.0), released(20.0), moved(40.0), pressed(40.0), moved(60.0), released(60.0)]);
    assert_eq!(
        given,
        [vec![pressed(0.0)], vec![moved(20.0)], vec![released(20.0)], vec![moved(40.0), pressed(40.0)], vec![moved(60.0)], vec![released(60.0)]]
    );
}

#[test]
fn a_click_before_a_drag_has_a_frame_of_its_own() {
    let given = frames(vec![pressed(0.0), released(0.0), pressed(1.0), moved(30.0), released(30.0)]);
    assert_eq!(given, [vec![pressed(0.0), released(0.0)], vec![pressed(1.0)], vec![moved(30.0)], vec![released(30.0)]]);
}

#[test]
fn a_drag_of_a_press_of_an_earlier_frame_is_left_as_it_comes() {
    let held_down = vec![moved(10.0), moved(20.0), released(20.0)];
    assert_eq!(frames(held_down.clone()), [held_down]);
}

#[test]
fn a_window_that_loses_the_focus_gives_out_what_waits() {
    let mut split = InputSplit::default();
    let mut input = vec![pressed(0.0), moved(20.0), released(20.0)];
    split.cut(0, CLICK, false, &mut input);
    assert!(split.waiting());
    let mut input = vec![Event::WindowFocused(false)];
    split.cut(1, CLICK, false, &mut input);
    assert_eq!(input, [moved(20.0), released(20.0), Event::WindowFocused(false)]);
    assert!(!split.waiting());
}

#[test]
fn input_that_no_pass_read_keeps_its_order() {
    let mut split = InputSplit::default();
    let mut input = vec![pressed(0.0), moved(20.0), released(20.0)];
    split.cut(5, CLICK, false, &mut input);
    assert_eq!(input, [pressed(0.0)]);
    // The same pass number: what was given is handed back with what is new behind it.
    input.push(delete_key());
    split.cut(5, CLICK, false, &mut input);
    assert_eq!(input, [pressed(0.0)], "nothing more is given until a pass has read the press");
    input.clear();
    split.cut(6, CLICK, false, &mut input);
    assert_eq!(input, [moved(20.0)]);
    input.clear();
    split.cut(7, CLICK, false, &mut input);
    assert_eq!(input, [released(20.0)]);
    input.clear();
    split.cut(8, CLICK, false, &mut input);
    assert_eq!(input, [delete_key()]);
    assert!(!split.waiting());
}

#[test]
fn a_flood_of_input_is_given_as_it_comes() {
    let mut flood = vec![pressed(0.0), moved(20.0), released(20.0)];
    flood.extend(std::iter::repeat_with(delete_key).take(super::MAX_HELD));
    let all = flood.clone();
    assert_eq!(frames(flood), [all]);
}

#[test]
fn input_of_the_control_channel_that_no_pass_read_waits_for_nothing() {
    // The channel's key waits for no later frame, where it would be read outside the automation roots: an input handed back with it is given whole.
    let mut app = DiacraftApp::new(Session::new(), None);
    let ctx = Context::default();
    app.synthetic.push(delete_key());
    let mut input = RawInput { events: vec![pressed(0.0), moved(20.0), released(20.0)], ..RawInput::default() };

    app.frame_input(&ctx, &mut input);
    assert_eq!(input.events, [pressed(0.0), delete_key()]);
    app.frame_input(&ctx, &mut input);

    assert!(app.synthetic_frame, "the input handed back is still the channel's");
    assert_eq!(input.events, [pressed(0.0), moved(20.0), released(20.0), delete_key()]);
    assert!(!app.ui.input_split.waiting());
}

fn delete_frames(count: usize) -> Vec<Event> {
    std::iter::repeat_with(|| [released(20.0), delete_key()]).take(count).flatten().collect()
}

fn keys_of(events: &[Event]) -> RawInput {
    RawInput { events: events.to_vec(), ..RawInput::default() }
}

#[test]
fn a_key_a_letter_or_a_paste_after_a_release_waits_a_frame() {
    let commit = Event::Ime(ImeEvent::Commit("a".to_owned()));
    let preedit = Event::Ime(ImeEvent::Preedit { text: "a".to_owned(), active_range_chars: None });
    for act in [delete_key(), Event::Text("a".to_owned()), Event::Copy, Event::Cut, Event::Paste("a".to_owned()), commit, preedit] {
        assert_eq!(frames(vec![released(20.0), act.clone()]), [vec![released(20.0)], vec![act]]);
    }
}

#[test]
fn what_no_key_follows_stays_in_the_frame_of_the_release() {
    let wheel = Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: vec2(0.0, 1.0),
        phase: egui::TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: egui::MouseWheelSource::Unknown,
    };
    let plain = vec![released(20.0), moved(30.0), wheel, pressed(30.0)];
    assert_eq!(frames(plain.clone()), [plain]);
    // An input method that types nothing holds nothing.
    let empty = vec![released(20.0), Event::Ime(ImeEvent::Preedit { text: String::new(), active_range_chars: None })];
    assert_eq!(frames(empty.clone()), [empty]);
}

#[test]
fn a_move_a_press_and_the_wheel_before_a_key_wait_with_it() {
    let given = frames(vec![released(20.0), moved(30.0), pressed(30.0), delete_key()]);
    assert_eq!(given, [vec![released(20.0)], vec![moved(30.0), pressed(30.0), delete_key()]]);
}

#[test]
fn a_key_before_the_release_and_the_release_of_another_button_hold_nothing() {
    let early = vec![delete_key(), released(20.0)];
    assert_eq!(frames(early.clone()), [early]);
    let other = vec![
        Event::PointerButton { pos: pos2(20.0, 0.0), button: PointerButton::Secondary, pressed: false, modifiers: Modifiers::NONE },
        delete_key(),
    ];
    assert_eq!(frames(other.clone()), [other]);
}

#[test]
fn a_change_of_the_keys_held_after_a_release_waits_a_frame() {
    let lifted = Event::ModifiersChanged(Modifiers::NONE);
    assert_eq!(frames(vec![released(20.0), lifted.clone()]), [vec![released(20.0)], vec![lifted]]);
}

#[test]
fn a_double_click_is_not_parted_by_the_key_after_it() {
    let clicks = [pressed(0.0), released(0.0), pressed(0.0), released(0.0)];
    let mut input = clicks.to_vec();
    input.push(delete_key());
    assert_eq!(frames(input), [clicks.to_vec(), vec![delete_key()]]);
}

#[test]
fn a_release_of_a_drag_and_a_click_elsewhere_are_parted_from_the_key_and_from_each_other() {
    let given = frames(vec![released(20.0), pressed(80.0), released(80.0), delete_key()]);
    assert_eq!(given, [vec![released(20.0)], vec![pressed(80.0), released(80.0)], vec![delete_key()]]);
}

#[test]
fn a_release_in_what_waited_parts_it_again_one_a_frame() {
    let given = frames(delete_frames(2));
    assert_eq!(given, [vec![released(20.0)], vec![delete_key(), released(20.0)], vec![delete_key()]]);
}

#[test]
fn after_a_few_frames_all_that_waits_goes_at_once_and_keeps_its_order() {
    let all = delete_frames(40);
    let given = frames(all.clone());
    assert!((3..=12).contains(&given.len()), "a few frames, then all: {}", given.len());
    assert_eq!(given.concat(), all);
}

#[test]
fn a_window_that_loses_the_focus_holds_nothing_of_what_waits_for_a_release() {
    let mut split = InputSplit::default();
    let mut input = vec![released(20.0), delete_key()];
    split.cut(0, CLICK, false, &mut input);
    assert!(split.waiting());
    let mut input = vec![Event::WindowFocused(false)];
    split.cut(1, CLICK, false, &mut input);
    assert_eq!(input, [delete_key(), Event::WindowFocused(false)]);
    assert!(!split.waiting());
}

#[test]
fn a_close_or_a_dropped_file_holds_nothing_back() {
    let both = [released(20.0), delete_key()];
    let mut closing = keys_of(&both);
    closing.viewports.entry(ViewportId::ROOT).or_default().events.push(ViewportEvent::Close);
    let mut dropping = keys_of(&both);
    dropping.dropped_files.push(Arc::new(Dropped(PathBuf::from("a.diacraft"))));
    for mut input in [closing, dropping] {
        let mut app = DiacraftApp::new(Session::new(), None);
        app.frame_input(&Context::default(), &mut input);
        assert_eq!(input.events, both);
        assert!(!app.ui.input_split.waiting());
    }
}

/// What each frame is given of `events`, and of `more` that arrives with each frame after the first, until a frame leaves nothing behind or has the first key. A button that is down and has not moved
/// far is told from one frame to the next as egui does.
fn frames_until(events: &[Event], more: &[Event], mut done: impl FnMut(&InputSplit, &[Event]) -> bool) -> Vec<Vec<Event>> {
    let mut split = InputSplit::default();
    let mut input = events.to_vec();
    let mut given = Vec::new();
    for pass in 0..1_000 {
        split.cut(pass, CLICK, false, &mut input);
        for event in &input {
            match event {
                Event::PointerButton { pos, pressed, .. } => split.clicking = pressed.then_some(*pos),
                Event::PointerMoved(at) => split.clicking = split.clicking.filter(|from| from.distance(*at) <= CLICK),
                _ => {}
            }
        }
        let ends = done(&split, &input);
        given.push(std::mem::replace(&mut input, more.to_vec()));
        if ends {
            break;
        }
    }
    given
}

/// Every list of up to five presses, moves and releases at two places and keys: each frame is given something, nothing is lost and the order stays, and in no frame does a key stand behind a release,
/// but behind the release of a click whose next click stands between the two.
#[test]
fn every_short_list_of_events_is_given_in_order_with_no_key_behind_a_release() {
    let kinds = [pressed(0.0), pressed(30.0), released(0.0), released(30.0), moved(0.0), moved(30.0), delete_key()];
    let mut lists: Vec<Vec<Event>> = vec![Vec::new()];
    let mut counted = 0;
    for _ in 0..5 {
        lists = lists.iter().flat_map(|list| kinds.iter().map(|kind| list.iter().chain([kind]).cloned().collect())).collect();
        for list in &lists {
            let given = frames_until(list, &[], |split, _| !split.waiting());
            assert_eq!(given.concat(), *list);
            assert!(given.iter().all(|frame| !frame.is_empty()), "{list:?}: {given:?}");
            for frame in &given {
                for (at, event) in frame.iter().enumerate() {
                    let Event::PointerButton { pos, pressed: false, .. } = event else { continue };
                    let rest = &frame[at + 1..];
                    let Some(key) = rest.iter().position(|event| *event == delete_key()) else { continue };
                    let again =
                        |event: &Event| matches!(event, Event::PointerButton { pos: next, pressed: true, .. } if pos.distance(*next) <= CLICK);
                    assert!(rest[..key].iter().any(again), "{list:?}: {frame:?}");
                }
            }
            counted += 1;
        }
    }
    assert_eq!(counted, 19_607);
}

/// A key behind any number of whole drags in one frame waits for each of them, a frame for the press, one for the moves and one for the release, and for no more than eight: the ninth release gives
/// all that waits. So the key comes in frame 27 at the latest, however many drags stand before it and whatever arrives behind it.
#[test]
fn a_key_behind_many_drags_comes_in_the_27th_frame_at_the_latest() {
    let drag = [pressed(0.0), moved(30.0), released(30.0)];
    for count in 1..40 {
        for more in [&drag[..0], &drag[..]] {
            let events: Vec<Event> = drag.iter().cycle().take(3 * count).cloned().chain([delete_key()]).collect();
            let given = frames_until(&events, more, |_, given| given.contains(&delete_key()));
            assert_eq!(given.len(), (3 * count + 1).min(27), "{count} drags");
        }
    }
}
