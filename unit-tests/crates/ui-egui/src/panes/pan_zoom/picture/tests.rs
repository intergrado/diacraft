use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

use diacraft_engine::Session;
use diacraft_render::Rendered;
use egui::{pos2, vec2};
use serde_json::json;

use super::*;
use crate::canvas::picture::plan;
use crate::canvas::render_worker::{Drawer, Job};

const PAGE: (f64, f64) = (11.0, 8.5);

/// A drawer that counts its jobs and paints every pixel; one that `panics` fails instead.
struct Paints {
    jobs: Arc<Mutex<usize>>,
    panics: bool,
}

/// A drawer that answers only when the test lets it.
struct Held {
    go: Receiver<()>,
}

/// A maker on a page with a rectangle, at a time the test sets.
struct Frames {
    maker: PanPicture,
    session: Session,
    ctx: Context,
    now: Duration,
    jobs: Arc<Mutex<usize>>,
}

impl Frames {
    fn new(panics: bool) -> Frames {
        let jobs = Arc::new(Mutex::new(0));
        let drawer = Paints { jobs: Arc::clone(&jobs), panics };
        Frames::with(Pictures::inline(Box::new(move || Box::new(drawer))), jobs)
    }

    fn with(pictures: Pictures, jobs: Arc<Mutex<usize>>) -> Frames {
        let mut session = diacraft_testkit::fixtures::landscape_session();
        session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 4.0})).unwrap();
        let mut maker = PanPicture::default();
        maker.set_maker(pictures);
        Frames { maker, session, ctx: Context::default(), now: Duration::ZERO, jobs }
    }

    /// One frame at `millis` on the subject `of`, with no drag or typing when `quiet`.
    fn at(&mut self, millis: u64, of: Subject, quiet: bool) {
        self.now = Duration::from_millis(millis);
        let map = Map::new(PAGE, 200.0, pos2(0.0, 0.0)).unwrap();
        let want = want_of(&map, 1, PAGE, of.ppp, 8192.0);
        self.maker.frame(&self.ctx, self.session.document().unwrap(), of, &want, self.now, quiet);
    }

    fn jobs(&self) -> usize {
        *self.jobs.lock().unwrap()
    }

    fn shows(&self, of: Subject) -> bool {
        self.maker.image(of.generation, of.page).is_some()
    }
}

impl Drawer for Paints {
    fn draw(&mut self, job: &Job) -> Rendered {
        *self.jobs.lock().unwrap() += 1;
        assert!(!self.panics, "the drawer fails");
        painted(job)
    }
}

impl Drawer for Held {
    fn draw(&mut self, job: &Job) -> Rendered {
        // A dropped sender lets the job go too, so that the thread ends with the test.
        self.go.recv().ok();
        painted(job)
    }
}

fn painted(job: &Job) -> Rendered {
    let (width, height) = (job.view.width, job.view.height);
    Rendered { rgba_premul: vec![255; width as usize * height as usize * 4], width, height, skipped: Vec::new() }
}

fn subject(revision: u64) -> Subject {
    Subject { generation: 1, page: 1, revision, thumb: vec2(200.0, 150.0), ppp: 1.0 }
}

#[test]
fn ten_changes_in_a_row_ask_for_one_picture_and_only_after_the_wait() {
    work::reset();
    let mut frames = Frames::new(false);
    for n in 1..=10 {
        frames.at(n * 10, subject(n), true);
    }
    frames.at(399, subject(10), true);
    assert_eq!(frames.jobs(), 0, "300 ms after the last change at 100 ms is 400 ms");
    assert!(!frames.shows(subject(10)), "the outlines stand until then");
    frames.at(400, subject(10), true);
    assert_eq!((frames.jobs(), work::work().thumb_asks), (1, 1));
    assert!(frames.shows(subject(10)));
    frames.at(10_000, subject(10), true);
    assert_eq!(frames.jobs(), 1, "a still page asks no more");
}

#[test]
fn no_picture_is_asked_for_while_a_drag_or_typing_is_on() {
    let mut frames = Frames::new(false);
    frames.at(0, subject(1), false);
    frames.at(1_000, subject(1), false);
    assert_eq!(frames.jobs(), 0);
    frames.at(1_016, subject(1), true);
    assert_eq!(frames.jobs(), 1);
}

#[test]
fn a_drawer_that_fails_leaves_the_outlines_and_the_next_change_asks_again_after_twice_the_wait() {
    let mut frames = Frames::new(true);
    frames.at(0, subject(1), true);
    frames.at(300, subject(1), true);
    assert_eq!(frames.jobs(), 1);
    assert!(!frames.shows(subject(1)));
    frames.at(20_000, subject(1), true);
    assert_eq!(frames.jobs(), 1, "the same subject is not asked for again");
    frames.at(20_000, subject(2), true);
    frames.at(20_599, subject(2), true);
    assert_eq!(frames.jobs(), 1, "the wait is 600 ms now");
    frames.at(20_600, subject(2), true);
    assert_eq!(frames.jobs(), 2);
    assert!(!frames.shows(subject(2)));
    assert!(frames.maker.take_panics() >= 1, "the failure is counted");
}

#[test]
fn a_picture_waited_for_over_two_seconds_is_given_up_and_its_late_answer_is_not_shown() {
    let (let_go, go) = channel();
    let pictures = Pictures::threaded(Box::new(move || Box::new(Held { go })));
    let mut frames = Frames::with(pictures, Arc::new(Mutex::new(0)));
    frames.at(0, subject(1), true);
    frames.at(300, subject(1), true);
    assert!(!frames.shows(subject(1)));
    frames.at(2_299, subject(1), true);
    frames.at(2_300, subject(1), true);
    let_go.send(()).ok();
    frames.at(2_400, subject(1), true);
    assert!(!frames.shows(subject(1)), "the answer that came late is not shown");
}

#[test]
fn a_picture_of_another_drawing_or_page_is_never_shown() {
    let mut frames = Frames::new(false);
    frames.at(0, subject(1), true);
    frames.at(300, subject(1), true);
    assert!(frames.shows(subject(1)));
    let other = Subject { generation: 2, ..subject(1) };
    assert!(!frames.shows(other), "not before the pane looks at it");
    frames.at(310, other, true);
    assert!(!frames.shows(other) && !frames.shows(subject(1)));
}

#[test]
fn another_drawing_opened_while_the_picture_is_made_does_not_get_its_late_answer() {
    let (let_go, go) = channel();
    let pictures = Pictures::threaded(Box::new(move || Box::new(Held { go })));
    let mut frames = Frames::with(pictures, Arc::new(Mutex::new(0)));
    frames.at(0, subject(1), true);
    frames.at(300, subject(1), true);
    let other = Subject { generation: 2, ..subject(1) };
    frames.at(310, other, true);
    let_go.send(()).ok();
    frames.at(320, other, true);
    assert!(!frames.shows(other) && !frames.shows(subject(1)));
}

#[test]
fn a_page_with_nothing_on_it_asks_for_nothing() {
    let mut frames = Frames::new(false);
    frames.session = diacraft_testkit::fixtures::landscape_session();
    frames.at(0, subject(1), true);
    frames.at(300, subject(1), true);
    assert_eq!(frames.jobs(), 0);
    assert!(!frames.shows(subject(1)));
}

#[test]
fn the_picture_asked_for_is_the_whole_thumb_and_never_more_than_600_pixels_a_side() {
    let map = Map::new(PAGE, 900.0, pos2(50.0, 80.0)).unwrap();
    for ppp in [1.0, 2.0, 8.0] {
        let want = want_of(&map, 1, PAGE, ppp, 8192.0);
        let plan = plan(&want).unwrap();
        assert!(plan.width <= 600 && plan.height <= 600, "{} by {} at {ppp}", plan.width, plan.height);
        // The paper and a fifth of its size past it on every side, whatever the scale of the screen.
        assert!(plan.covers.x0 <= -2.19 && plan.covers.x1 >= 13.19, "{:?} at {ppp}", plan.covers);
        assert!(plan.covers.y0 <= -1.69 && plan.covers.y1 >= 10.19, "{:?} at {ppp}", plan.covers);
        let paper = want.page_rect;
        assert!((f64::from(paper.width() / paper.height()) - PAGE.0 / PAGE.1).abs() < 0.01, "{paper:?}");
    }
}

#[test]
fn the_wait_doubles_with_each_failure_to_ten_seconds() {
    let waits: Vec<u128> = [0, 1, 2, 5, 6, 255].map(|n| wait_after(n).as_millis()).to_vec();
    assert_eq!(waits, [300, 600, 1_200, 9_600, 10_000, 10_000]);
}

#[test]
fn a_picture_is_too_slow_after_two_seconds_and_on_the_windows_own_thread_after_30_ms() {
    assert!(in_time(Duration::from_secs(2), false) && !in_time(Duration::from_millis(2_001), false));
    assert!(in_time(Duration::from_millis(30), true) && !in_time(Duration::from_millis(31), true));
}
