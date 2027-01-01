//! The findings of a file, the About box, the third-party licences, the dialogs of proofing and the notices of connection points in the pseudo language, the language
//! that writes every text it looks up between `⟦` and `⟧`, so that a word drawn without its marks was written outside the lookup. The legal lines of About, the names
//! of the licences and the list of licences stay English, as do the names the engine's tables give and what the reader of a file said.

use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

use diacraft_engine::build_info::BuildInfo;
use diacraft_i18n::{Catalogs, install};
use diacraft_render::{Rendered, SkipKind, Skipped};
use diacraft_ui_egui::licenses::TEXT;
use diacraft_ui_egui::render_worker::{Drawer, Job, MakeDrawer, bundled_drawer};
use diacraft_ui_egui::splash::TRADEMARK;
use diacraft_ui_egui::{ControlRequest, DiacraftApp, WindowButtons};
use egui::{Event, Modifiers, Pos2, Rect, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use super::audit::{
    Audit, STATUS_BAR, WIDE, away, beyond, element, escape, every_text, frames, judged, new_texts, new_texts_at, painted, pseudo_window, right_click,
    words_of,
};
use crate::files::fixture;
use crate::support::{Rest, TempDir, Window, call, click, controlled_with, fast_window, move_to, run_command, send, stepped_window};

/// The notice of Excalidraw's mark, which About says after the trademark line.
const EXCALIDRAW: &str = "Excalidraw is a trademark of Excalidraw s.r.o.; DiaCraft is not affiliated with or endorsed by Excalidraw s.r.o.";

/// The git release and the year of the build the About box shows here.
const GIT: &str = "v9.8.7-12-gabc1234";
const YEAR: &str = "2031";

/// Every kind of thing the renderer says it left out or drew by a stand-in, but the guides, which are no gap. A kind with no name, a picture that is not read and the
/// first of the list: the first of those not shown is `MetafilePlaceholder`, whose example is hovered.
const KINDS: [SkipKind; 54] = [
    SkipKind::MetafilePlaceholder,
    SkipKind::MetafileGdiFallback,
    SkipKind::MetafileEmfPlusMisplaced,
    SkipKind::MetafileRecordSkipped,
    SkipKind::MetafileGlyphIndexText,
    SkipKind::MetafileFontMissing,
    SkipKind::MetafileBitmapUndecodable,
    SkipKind::MetafileCutShort,
    SkipKind::MetafileCapReached,
    SkipKind::PictureUndecoded,
    SkipKind::PictureAdjustment,
    SkipKind::InkNoPicture,
    SkipKind::NoPicture,
    SkipKind::ObjectPlaceholder,
    SkipKind::FrameBudget,
    SkipKind::LineEndNoDirection,
    SkipKind::ShapeLimit,
    SkipKind::RowLimit,
    SkipKind::WorkLimit,
    SkipKind::OutOfRange,
    SkipKind::GeometryFailed,
    SkipKind::SectionsCut,
    SkipKind::InfiniteLine,
    SkipKind::TextBudget,
    SkipKind::TextCharBudget,
    SkipKind::GlyphsCut,
    SkipKind::MissingGlyphs,
    SkipKind::CustomLineEnd,
    SkipKind::LineEndMissing,
    SkipKind::TooDeep,
    SkipKind::ViewRefused,
    SkipKind::NoSuchPage,
    SkipKind::Recovered,
    SkipKind::ShapeFailed,
    SkipKind::GeometryRow,
    SkipKind::TextNote,
    SkipKind::FaceStandIn,
    SkipKind::PatternApproximate,
    SkipKind::CustomPattern,
    SkipKind::DashesTooMany,
    SkipKind::PatternOutsideTable,
    SkipKind::StrokeClamped,
    SkipKind::LineEndApproximate,
    SkipKind::CompoundApproximate,
    SkipKind::GradientApproximate,
    SkipKind::ShadowApproximate,
    SkipKind::ShadowInner,
    SkipKind::BlurFlattened,
    SkipKind::Glow,
    SkipKind::SoftEdges,
    SkipKind::Reflection,
    SkipKind::Bevel,
    SkipKind::Rotation3d,
    SkipKind::Sketch,
];

/// The kinds whose words are the theme's, the unsaved cells', the dead links' and the letters written as outlines, which `KINDS` leaves to this list.
const MORE_KINDS: [SkipKind; 4] = [SkipKind::ThemeUnanswered, SkipKind::UnsavedUnanswered, SkipKind::DanglingLink, SkipKind::TextAsOutlines];

/// The frames the pointer rests on a thing whose tip is judged: a second of a window whose frames are a sixtieth of one, which is more than a tip waits, and in one whose
/// frames are a quarter less than a tip stays.
const RESTS: usize = 60;

/// A drawer that answers with a lit picture and, for each of `kinds`, what the renderer says of one of them and of two.
struct EveryKind {
    kinds: Vec<SkipKind>,
}

impl Drawer for EveryKind {
    fn draw(&mut self, job: &Job) -> Rendered {
        let bytes = job.view.width as usize * job.view.height as usize * 4;
        let mut pixels = vec![0u8; bytes];
        pixels.chunks_mut(4).for_each(|p| p.copy_from_slice(&[40, 60, 90, 255]));
        let skipped = self
            .kinds
            .iter()
            .flat_map(|&kind| {
                [1, 2].map(|count| {
                    let first = if kind == SkipKind::MetafilePlaceholder { "shape 7: a picture".to_owned() } else { String::new() };
                    Skipped { kind, count, first }
                })
            })
            .collect();
        Rendered { rgba_premul: pixels, width: job.view.width, height: job.view.height, skipped }
    }
}

/// A window on a file that the reader has a note about, whose pictures say every one of `kinds`, and the notes the reader said.
fn findings_window(kinds: Vec<SkipKind>) -> (Window, Sender<ControlRequest>, Vec<String>, TempDir) {
    let dir = TempDir::new("frame-findings");
    let path = fixture::write(dir.path(), "pattern.vssx", &fixture::custom_pattern_vsdx());
    let make: MakeDrawer = Box::new(move || Box::new(EveryKind { kinds }));
    let (mut w, tx) = controlled_with(|app| app.with_inline_pictures(make));
    w.set_size(vec2(1600.0, 900.0));
    let answer = send(&tx, "engine.execute", json!({"command": "file.open", "params": {"path": path.to_str().unwrap()}}));
    let start = Instant::now();
    let opened = loop {
        w.step();
        if let Ok(reply) = answer.try_recv() {
            break reply.unwrap();
        }
        assert!(start.elapsed() < Duration::from_secs(30), "the file was not opened in 30 s");
        std::thread::sleep(Duration::from_millis(5));
    };
    w.rest();
    // The picture of full quality is the one the list reads.
    w.advance(Duration::from_millis(250));
    w.step();
    w.step();
    let notes = opened["file"]["warnings"].as_array().or_else(|| opened["warnings"].as_array()).cloned().unwrap_or_default();
    let notes = notes.iter().filter_map(Value::as_str).map(str::to_owned).collect();
    (w, tx, notes, dir)
}

/// The words of the list behind the status bar's mark, as `ui.inspect` says them.
fn lines_of(w: &mut Window, tx: &Sender<ControlRequest>) -> Vec<String> {
    let inspected = call(w, tx, "ui.inspect", json!({})).unwrap();
    inspected["findings"]["lines"].as_array().unwrap().iter().filter_map(Value::as_str).map(str::to_owned).collect()
}

fn pseudo(w: &mut Window) {
    run_command(w, "window.displayLanguage", json!({"code": "pseudo"}));
}

/// Turns the wheel over `at`, down.
fn wheel_down(w: &mut Window, at: Pos2) {
    move_to(w, at);
    w.input_mut().events.push(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: vec2(0.0, -4.0),
        modifiers: Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
    });
    frames(w, 3);
}

#[test]
fn the_findings_of_a_file_draw_no_word_outside_the_lookup() {
    let kinds: Vec<SkipKind> = KINDS.iter().chain(&MORE_KINDS).copied().collect();
    let count = kinds.len();
    let (mut w, tx, notes, _dir) = findings_window(kinds);
    pseudo(&mut w);
    let mut audit = Audit::new();
    let lines = lines_of(&mut w, &tx);
    assert!(lines.len() >= 2 * count, "a line for one and for two of each kind: {} of {count}", lines.len());
    for line in lines.iter().filter(|line| !notes.contains(line)) {
        audit.judge(std::slice::from_ref(line), "the list of findings");
    }
    let before = painted(&w);
    let mark = w.state().element("status.findings").expect("the mark of the findings").rect;
    click(&mut w, mark.center());
    w.rest();
    let inside = mark.center() - vec2(-60.0, 150.0);
    for _ in 0..60 {
        let shown: Vec<String> = new_texts(&w, &before).into_iter().filter(|t| !notes.iter().any(|n| t.contains(n.as_str()))).collect();
        audit.judge(&shown, "the list behind the mark");
        wheel_down(&mut w, inside);
    }
    judged(audit);
}

/// The tooltip of the example: the sentence around it is the window's.
#[test]
fn the_example_of_a_finding_draws_no_word_outside_the_lookup() {
    let (mut w, _tx, _notes, _dir) = findings_window(vec![SkipKind::MetafilePlaceholder]);
    pseudo(&mut w);
    let mark = w.state().element("status.findings").expect("the mark of the findings").rect;
    click(&mut w, mark.center());
    w.rest();
    let row = painted(&w).into_iter().find(|(t, _)| t.starts_with('\u{2022}')).expect("the first line of the list");
    let before = painted(&w);
    move_to(&mut w, row.1 + vec2(20.0, 6.0));
    frames(&mut w, 12);
    let mut audit = Audit::new();
    let tip = new_texts(&w, &before);
    assert!(tip.iter().any(|t| t.contains("shape 7: a picture")), "the example is shown: {tip:?}");
    audit.judge(&tip, "the example of a finding");
    judged(audit);
}

/// The legal lines of About and the names of the licences, which stay English: the version and the build line, the © line, the licence line and the trademarks.
fn legal_lines() -> Vec<String> {
    vec![
        format!("DiaCraft {}", env!("CARGO_PKG_VERSION")),
        GIT.to_owned(),
        format!("\u{a9} {YEAR} the DiaCraft contributors"),
        "Licensed under the ".to_owned(),
        "MIT License".to_owned(),
        "or the ".to_owned(),
        "Apache License 2.0".to_owned(),
        "GitHub".to_owned(),
        format!("{TRADEMARK} {EXCALIDRAW}"),
    ]
}

/// The audit of About: the legal lines are let through.
fn legal_audit() -> Audit {
    let mut audit = Audit::new();
    audit.exempt.extend(legal_lines().iter().map(|line| line.trim_end().to_owned()));
    audit
}

fn about_window(size: [f32; 2]) -> Window {
    let session = diacraft_testkit::fixtures::landscape_session();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_build_info(BuildInfo::new(GIT, YEAR));
    let mut w = fast_window(app, size);
    w.rest();
    w
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// Rests the pointer on the element called `name` and judges what it shows. The tip of a part of the status bar stands against the bar, so every text counts.
fn judge_tip(w: &mut Window, audit: &mut Audit, name: &str) {
    let before = every_text(w);
    let at = rect_of(w, name).center();
    move_to(w, at);
    frames(w, RESTS);
    let tip = words_of(beyond(every_text(w), &before));
    assert!(!tip.is_empty(), "{name} has no tip");
    audit.judge(&tip, &format!("tip of {name}"));
}

#[test]
fn about_and_the_third_party_licences_draw_no_word_outside_the_lookup() {
    let mut w = about_window([1280.0, 800.0]);
    pseudo(&mut w);
    let before = painted(&w);
    run_command(&mut w, "app.about", json!({}));
    let mut audit = legal_audit();
    audit.judge(&new_texts(&w, &before), "About");
    assert!(w.query_by_label("DiaCraft, Diagramming software").is_none(), "the name of the picture for a screen reader is looked up");
    judge_tip(&mut w, &mut audit, "splash.link.licenses");
    run_command(&mut w, "app.about", json!({"close": true}));
    let before = painted(&w);
    run_command(&mut w, "app.licenses", json!({}));
    let list = rect_of(&w, "licenses.list");
    let card = words_of(new_texts_at(&w, &before).into_iter().filter(|(_, at)| !list.contains(*at)).collect());
    assert!(card.len() >= 3, "the title, the words over the list and Close: {card:?}");
    audit.judge(&card, "Third-party licenses");
    // The list itself is the file's: every row of it is a piece of the text.
    let rows = new_texts_at(&w, &before).into_iter().filter(|(_, at)| list.contains(*at));
    assert!(rows.map(|(t, _)| t).all(|t| TEXT.contains(t.trim())), "the list shows the file");
    judged(audit);
}

#[test]
fn the_dialogs_of_proofing_draw_no_word_outside_the_lookup() {
    let mut w = pseudo_window(WIDE);
    let mut audit = Audit::new();
    for (dialog, at) in
        [("window.language", "Language of the shapes"), ("window.language", "Language of the drawing"), ("window.spelling", "Spelling")]
    {
        if at == "Language of the drawing" {
            run_command(&mut w, "edit.select", json!({"ids": []}));
        }
        let before = painted(&w);
        run_command(&mut w, dialog, json!({}));
        let shown = new_texts(&w, &before);
        assert!(!shown.is_empty(), "{at} opened nothing");
        audit.judge(&shown, at);
        escape(&mut w);
        w.rest();
    }
    judged(audit);
}

#[test]
fn the_notices_of_connection_points_draw_no_word_outside_the_lookup() {
    let mut w = pseudo_window(WIDE);
    let mut audit = Audit::new();
    let mut judge_notice = |w: &mut Window, action: &str, at: &str| {
        run_command(w, "window.connectionPointsDo", json!({"action": action, "target": "all"}));
        let notice = w.state().notice().map(str::to_owned).unwrap_or_default();
        assert!(!notice.is_empty(), "{at}: {action} said nothing");
        audit.judge(&[notice], &format!("{action}, {at}"));
    };
    judge_notice(&mut w, "double", "two shapes");
    judge_notice(&mut w, "halve", "two shapes");
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    judge_notice(&mut w, "double", "one shape");
    judge_notice(&mut w, "halve", "one shape");
    judged(audit);
}

/// The legal lines of About as a window in `code` paints them: every one of them, to the letter.
fn painted_legal(code: &str) -> Vec<String> {
    let mut w = about_window([1280.0, 800.0]);
    run_command(&mut w, "window.displayLanguage", json!({"code": code}));
    run_command(&mut w, "app.about", json!({}));
    let shown = words_of(painted(&w));
    legal_lines().into_iter().filter(|line| shown.contains(line)).collect()
}

/// The names of the licences, the copyright, the version and the trademark sentences are the same to the letter. The words around the two licences are a sentence of the window.
#[test]
fn the_legal_lines_are_the_same_in_every_language() {
    let english = painted_legal("en");
    assert_eq!(english, legal_lines(), "About says every legal line");
    let around = ["Licensed under the ", "or the "];
    let kept: Vec<String> = english.into_iter().filter(|line| !around.contains(&line.as_str())).collect();
    assert_eq!(kept.len() + around.len(), legal_lines().len());
    assert_eq!(painted_legal("pseudo"), kept, "and says them the same in another language, but for the words around the licences");
    let notice = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../NOTICE"));
    assert!(notice.lines().any(|line| line == TRADEMARK) && notice.lines().any(|line| line == EXCALIDRAW), "the trademark lines are NOTICE's");
    assert!(notice.contains("the DiaCraft contributors") && notice.contains("MIT License"), "the copyright and the licence are NOTICE's");
}

/// The controls of `names` are inside the window and none lies over another.
fn inside_and_apart(w: &Window, names: &[&str]) {
    let screen = w.ctx.content_rect();
    let found: Vec<(&str, Rect)> = names.iter().map(|name| (*name, rect_of(w, name))).collect();
    for (name, rect) in &found {
        assert!(screen.contains_rect(*rect), "{name} at {rect:?} is outside {screen:?}");
        for (other, at) in &found {
            let over = rect.intersect(*at);
            assert!(name == other || over.width() <= 0.5 || over.height() <= 0.5, "{name} lies over {other}: {over:?}");
        }
    }
}

#[test]
fn the_cards_of_the_frame_hold_their_buttons_in_a_narrow_window() {
    let mut w = about_window([720.0, 600.0]);
    pseudo(&mut w);
    run_command(&mut w, "app.about", json!({}));
    inside_and_apart(&w, &["splash.link.mit", "splash.link.apache", "splash.link.licenses", "splash.link.project"]);
    run_command(&mut w, "app.about", json!({"close": true}));
    run_command(&mut w, "app.licenses", json!({}));
    inside_and_apart(&w, &["licenses.title", "licenses.list", "licenses.close"]);
    run_command(&mut w, "app.licenses", json!({"close": true}));
    run_command(&mut w, "window.language", json!({}));
    inside_and_apart(&w, &["language.filter", "language.ok", "language.cancel"]);
}

/// A catalog's rows for a count and for a plain word are what the window says.
#[test]
fn the_findings_take_a_catalogs_rows_for_one_and_for_two() {
    let rows = "@plural\t{n} shape left out because DiaCraft met an internal problem drawing it|{n} shapes left out because DiaCraft met an internal problem drawing it\t{n} Form nicht gezeichnet|{n} Formen nicht gezeichnet\n\tNot shown\tNicht angezeigt\n";
    install(Catalogs::from_owned("de", rows));
    let (mut w, tx, _notes, _dir) = findings_window(vec![SkipKind::ShapeFailed]);
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    let lines = lines_of(&mut w, &tx);
    assert!(lines.iter().any(|l| l == "1 Form nicht gezeichnet") && lines.iter().any(|l| l == "2 Formen nicht gezeichnet"), "{lines:?}");
    let mark = rect_of(&w, "status.findings");
    click(&mut w, mark.center());
    w.rest();
    assert!(painted(&w).iter().any(|(t, _)| t == "Nicht angezeigt"), "the heading of the group is the catalog's");
}

/// The texts of the status bar, which `painted` leaves out, and where.
fn foot(w: &Window) -> Vec<(String, Pos2)> {
    let top = w.ctx.content_rect().bottom() - STATUS_BAR;
    every_text(w).into_iter().filter(|(_, at)| at.y >= top).collect()
}

/// The texts painted now, the status bar's among them, that were not painted in `before`.
fn new_of_every(w: &Window, before: &[(String, Pos2)]) -> Vec<String> {
    let mut old: Vec<&str> = before.iter().map(|(t, _)| t.as_str()).collect();
    every_text(w).into_iter().map(|(t, _)| t).filter(|t| old.iter().position(|o| *o == t).map(|at| old.swap_remove(at)).is_none()).collect()
}

/// The names of the drawing's pages and the window's title, which are no words of the window.
fn drawing_audit(w: &Window) -> Audit {
    let mut audit = Audit::new();
    let title = w.state().window_title();
    audit.exempt.insert(title.clone());
    audit.exempt.insert(format!("*{title}"));
    let doc = w.state().session().document().expect("a drawing is open");
    for page in &doc.pages {
        audit.exempt.insert(page.name.to_string());
    }
    for number in 1..=doc.pages.len() {
        for page in &doc.pages {
            audit.exempt.insert(format!("{number} {}", page.name));
        }
    }
    audit
}

/// Fails when a node of the tree a screen reader reads is named, or says, one of `english` as it stands: a looked-up name carries the marks of the
/// pseudo language.
fn said_nowhere(w: &Window, english: &[&str]) {
    for name in english {
        assert!(w.query_all_by_label(name).next().is_none(), "a screen reader is told {name:?} outside the lookup");
        assert!(w.query_all(By::new().value(name)).next().is_none(), "a screen reader is given the value {name:?} outside the lookup");
    }
}

/// What a screen reader is told by the first node whose words hold `part`, with the marks it has, if it has them.
fn told(w: &Window, part: &str) -> String {
    let node = w.query_all_by_label_contains(part).next().unwrap_or_else(|| panic!("nothing says {part:?}"));
    let node = node.accesskit_node();
    node.label().filter(|label| label.contains(part)).or_else(|| node.value()).unwrap_or_default()
}

/// Runs `command` and takes its answer's `id`.
fn made(w: &mut Window, command: &str, params: Value) -> u32 {
    let answer = w.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("{command}: {e}"));
    frames(w, 2);
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{command} answered no id: {answer}"))).unwrap()
}

/// A point of the status bar with nothing on it.
fn bar_point(w: &Window) -> Pos2 {
    let screen = w.ctx.content_rect();
    egui::pos2(screen.center().x, screen.bottom() - 14.0)
}

#[test]
fn the_status_bar_and_its_menu_draw_no_word_outside_the_lookup() {
    let mut w = pseudo_window(WIDE);
    run_command(&mut w, "window.statusBar", json!({"item": "pan_zoom_window", "shown": true}));
    let mut audit = drawing_audit(&w);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    frames(&mut w, 2);
    audit.judge(&words_of(foot(&w)), "the bar with a shape selected");
    let line = made(&mut w, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 5], [3, 6]]}));
    run_command(&mut w, "edit.select", json!({"ids": [line]}));
    frames(&mut w, 2);
    audit.judge(&words_of(foot(&w)), "the bar with a line selected");
    for part in
        ["snap", "language", "zoom_percent", "zoom_in", "zoom_out", "zoom_slider", "fit", "presentation", "switch_windows", "pan_zoom", "macro"]
    {
        judge_tip(&mut w, &mut audit, &format!("status.{part}"));
    }
    let snap = rect_of(&w, "status.snap");
    click(&mut w, snap.center());
    w.rest();
    audit.judge(&words_of(foot(&w)), "the bar with Snap off");
    // The click has shut the tip until the pointer comes again.
    away(&mut w);
    judge_tip(&mut w, &mut audit, "status.snap");
    said_nowhere(
        &w,
        &["Snap on", "Snap off", "Macro Recording", "Zoom In", "Zoom Out", "Zoom to Fit", "Presentation Mode", "Switch Windows", "Pan & Zoom Window"],
    );
    let before = every_text(&w);
    let at = bar_point(&w);
    right_click(&mut w, at);
    w.rest();
    let menu = new_of_every(&w, &before);
    assert!(menu.len() >= 16, "the title and the fifteen items: {menu:?}");
    audit.judge(&menu, "Customize Status Bar");
    said_nowhere(&w, &["Customize Status Bar", "Page Number", "Permissions", "Upload Status", "Not Recording", "Off", "1 of 1", "View Shortcuts"]);
    escape(&mut w);
    w.rest();
    let before = every_text(&w);
    let switch = rect_of(&w, "status.switch_windows");
    click(&mut w, switch.center());
    w.rest();
    let windows = new_of_every(&w, &before);
    assert!(windows.len() >= 2, "the window and Close Window: {windows:?}");
    audit.judge(&windows, "Switch Windows");
    said_nowhere(&w, &["Close Window"]);
    judged(audit);
}

#[test]
fn the_page_tabs_and_their_menu_draw_no_word_outside_the_lookup() {
    let mut w = pseudo_window(WIDE);
    let back = made(&mut w, "page.add", json!({"background": true}));
    run_command(&mut w, "page.background", json!({"page": 1, "background": back}));
    frames(&mut w, 2);
    let mut audit = drawing_audit(&w);
    let row = rect_of(&w, "page-tabs.add").center().y;
    let strip: Vec<String> = painted(&w).into_iter().filter(|(_, at)| (at.y - row).abs() < 14.0).map(|(t, _)| t).collect();
    assert!(strip.len() >= 3, "two tabs and All: {strip:?}");
    audit.judge(&strip, "the row of page tabs");
    for part in ["page-tabs.add", "page-tabs.all", &format!("page-tab.{back}")] {
        judge_tip(&mut w, &mut audit, part);
    }
    let before = every_text(&w);
    let tab = rect_of(&w, "page-tab.1").center();
    right_click(&mut w, tab);
    w.rest();
    let menu = new_of_every(&w, &before);
    assert!(menu.len() >= 7, "the seven rows of the menu: {menu:?}");
    audit.judge(&menu, "the menu of a page tab");
    let (rename, _) = element(&w, "page-menu.Rename").expect("the menu has Rename");
    click(&mut w, rename);
    w.rest();
    said_nowhere(&w, &["Page name", "All", "Insert Page", "Insert Page (Shift+F11)"]);
    escape(&mut w);
    w.rest();
    // The background page goes through its own tab, whose Delete says what let go of it.
    let tab = rect_of(&w, &format!("page-tab.{back}")).center();
    right_click(&mut w, tab);
    w.rest();
    let (delete, _) = element(&w, "page-menu.Delete").expect("the menu has Delete");
    click(&mut w, delete);
    w.rest();
    let notice = w.state().notice().map(str::to_owned).unwrap_or_default();
    assert!(!notice.is_empty(), "a page let go of its background");
    audit.judge(&[notice], "a deleted background page");
    judged(audit);
}

/// A window that draws its own frame, in the pseudo language, at `size`.
fn framed_window(size: [f32; 2]) -> Window {
    let session = diacraft_testkit::fixtures::landscape_session();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_window_buttons(WindowButtons::default());
    let mut w = stepped_window(app, size, 0.25);
    frames(&mut w, 3);
    pseudo(&mut w);
    frames(&mut w, 3);
    w
}

/// Judges the tip of the node of the title bar whose name holds `name`, which is looked up with its marks or stands as it is.
fn judge_named_tip(w: &mut Window, audit: &mut Audit, name: &str) {
    // The title bar's own: a ribbon or a pane lower down has nodes of the same words.
    let at = w.query_all_by_label_contains(name).map(|node| node.rect().center()).find(|at| at.y < 40.0);
    let at = at.unwrap_or_else(|| panic!("no node of the title bar named {name}"));
    let before = painted(w);
    move_to(w, at);
    frames(w, 20);
    let tip = new_texts(w, &before);
    assert!(!tip.is_empty(), "{name} has no tip");
    audit.judge(&tip, &format!("tip of {name}"));
}

#[test]
fn the_title_bar_draws_no_word_outside_the_lookup() {
    let mut w = framed_window(WIDE);
    let mut audit = drawing_audit(&w);
    for name in ["Minimize", "Maximize", "Close", "Account"] {
        judge_named_tip(&mut w, &mut audit, name);
    }
    judge_tip(&mut w, &mut audit, "qat.customize");
    said_nowhere(&w, &["Minimize", "Maximize", "Close", "Account", "Customize Quick Access Toolbar"]);
    for add in ["Cut", "Copy", "Paste", "FormatPainter", "Bold", "Italic", "Underline", "Strikethrough"] {
        run_command(&mut w, "window.quickAccess", json!({"add": add}));
    }
    w.set_size(vec2(520.0, 600.0));
    frames(&mut w, 4);
    judge_tip(&mut w, &mut audit, "qat.more");
    said_nowhere(&w, &["More Controls"]);
    judged(audit);
}

/// Opens a new drawing beside those that are open, in front of them.
fn beside(w: &mut Window) {
    w.state_mut().open_beside(diacraft_testkit::fixtures::landscape_session()).expect("another drawing fits");
    frames(w, 4);
}

#[test]
fn the_tabs_of_the_drawings_draw_no_word_outside_the_lookup() {
    let mut w = framed_window(WIDE);
    // A program's `file.new` takes the place of the drawing in front: a tab of its own is what a person's New gives.
    beside(&mut w);
    let mut audit = drawing_audit(&w);
    let tab = w.state().elements().iter().find(|e| e.name.starts_with("view-tab.") && !e.name.ends_with(".close")).expect("a row of tabs").rect;
    said_nowhere(&w, &["Close Drawing1", "Close Drawing2"]);
    let before = painted(&w);
    right_click(&mut w, tab.center());
    w.rest();
    let menu = new_texts(&w, &before);
    assert!(menu.len() >= 4, "Close, Close Others, New Window and Copy Path: {menu:?}");
    audit.judge(&menu, "the menu of a tab");
    escape(&mut w);
    w.set_size(vec2(420.0, 600.0));
    for _ in 0..4 {
        beside(&mut w);
    }
    audit = audit_with_drawings(audit, &w);
    judge_tip(&mut w, &mut audit, "drawing-tabs.all");
    said_nowhere(&w, &["All tabs"]);
    judged(audit);
}

/// `audit` with the titles of the windows that are open now.
fn audit_with_drawings(mut audit: Audit, w: &Window) -> Audit {
    let title = w.state().window_title();
    audit.exempt.insert(format!("*{title}"));
    audit.exempt.insert(title);
    audit
}

#[test]
fn the_presentations_menu_draws_no_word_outside_the_lookup() {
    let mut w = pseudo_window(WIDE);
    made(&mut w, "page.add", json!({"background": true}));
    let mut audit = drawing_audit(&w);
    run_command(&mut w, "window.presentation", json!({"on": true}));
    frames(&mut w, 4);
    audit.judge(&[told(&w, "Presentation Mode, ")], "what a screen reader says of the mode");
    let before = painted(&w);
    let middle = w.ctx.content_rect().center();
    right_click(&mut w, middle);
    w.rest();
    let menu = new_texts(&w, &before);
    assert!(menu.len() >= 5, "Previous Page, Next Page, Go To, Close and its key: {menu:?}");
    audit.judge(&menu, "the presentation's menu");
    let before = painted(&w);
    let go_to = rect_of(&w, "presentation.menu.goto").center();
    move_to(&mut w, go_to);
    frames(&mut w, 8);
    let list = new_texts(&w, &before);
    assert!(list.len() >= 4, "the two labels, the pages and Page...: {list:?}");
    audit.judge(&list, "Go To's list");
    judged(audit);
}

#[test]
fn a_selection_with_guides_and_the_places_of_guides_draw_no_word_outside_the_lookup() {
    let mut w = pseudo_window(WIDE);
    let guide = made(&mut w, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 4.0}));
    let point = made(&mut w, "guide.add", json!({"page": 1, "x": 2.0, "y": 3.0}));
    let mut audit = drawing_audit(&w);
    for (id, at) in [(guide, "one guide"), (point, "one guide point")] {
        run_command(&mut w, "window.explorerPick", json!({"id": id, "page": 1}));
        frames(&mut w, 2);
        assert_eq!(w.state().selected_guide_ids(), [id], "{at} is selected");
        audit.judge(&words_of(foot(&w)), at);
        assert!(words_of(foot(&w)).iter().any(|t| t.contains('4') || t.contains('2')), "the place of {at} is on the bar");
    }
    let before = painted(&w);
    run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
    run_command(&mut w, "edit.selectByType", json!({"types": ["shape", "guide"]}));
    frames(&mut w, 4);
    let pane = new_texts(&w, &before);
    assert!(pane.iter().any(|t| t.contains('2')), "the pane says how many are selected: {pane:?}");
    audit.judge(&pane, "shapes and guides selected together");
    judged(audit);
}

#[test]
fn the_places_of_the_vertices_and_the_fields_of_a_text_are_looked_up() {
    let mut w = pseudo_window(WIDE);
    let mut audit = drawing_audit(&w);
    let line = made(&mut w, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 5], [3, 6]]}));
    run_command(&mut w, "edit.select", json!({"ids": [line]}));
    run_command(&mut w, "tool.pencil", json!({}));
    w.rest();
    audit.judge(&[told(&w, "vertex 1 of")], "the vertex editor");
    run_command(&mut w, "tool.pointer", json!({}));
    run_command(&mut w, "text.insert_field", json!({"id": 1, "page": 1, "category": "page", "field": "page_number", "at": 0}));
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    let before = painted(&w);
    run_command(&mut w, "window.editText", json!({"id": 1}));
    frames(&mut w, 4);
    let chips = new_texts(&w, &before);
    audit.judge(&chips, "the box of a text with a field");
    judge_tip(&mut w, &mut audit, "shape.text.field.0");
    said_nowhere(&w, &["Shape text", "Field 1", "Fields:"]);
    judged(audit);
}

#[test]
fn the_window_with_no_document_draws_no_word_outside_the_lookup() {
    let app = DiacraftApp::new(diacraft_engine::Session::new(), None).with_inline_pictures(bundled_drawer());
    let mut w = stepped_window(app, WIDE, 0.25);
    frames(&mut w, 3);
    pseudo(&mut w);
    frames(&mut w, 3);
    let mut audit = Audit::new();
    let message: Vec<String> = words_of(every_text(&w)).into_iter().filter(|t| t.contains("No drawing open")).collect();
    assert!(!message.is_empty(), "the drawing area says no drawing is open");
    audit.judge(&message, "no document");
    audit.judge(&words_of(foot(&w)), "the bar with no document");
    audit.judge(&[w.state().status_text()], "what the status line says");
    said_nowhere(&w, &["No drawing open. Choose File, then New."]);
    judged(audit);
}

#[test]
fn the_parts_of_the_frame_stay_inside_a_narrow_window() {
    let mut w = framed_window([720.0, 600.0]);
    run_command(&mut w, "edit.selectAll", json!({}));
    frames(&mut w, 2);
    inside_and_apart(&w, &["status.page", "status.snap", "status.fit", "status.zoom_percent"]);
    inside_and_apart(&w, &["page-tab.1", "page-tabs.all", "page-tabs.add"]);
    inside_and_apart(&w, &["qat.customize", "titlebar.account"]);
}

/// A catalog's rows are what the bar, its size fields and the status line say: clearing Height takes the catalog's word for it out of the size.
#[test]
fn the_frame_takes_a_catalogs_rows() {
    let rows = "\tPage {n} of {of}\tSeite {n} von {of}\n\tSnap on\tEinrasten an\n\tWidth: {width}\tBreite: {width}\n\tHeight: {height}\tH\u{f6}he: {height}\n\tAngle: {angle}\tWinkel: {angle}\n@plural\t{name} \u{b7} {n} page|{name} \u{b7} {n} pages\t{name} \u{b7} {n} Seite|{name} \u{b7} {n} Seiten\n";
    install(Catalogs::from_owned("de", rows));
    let mut w = pseudo_window(WIDE);
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    frames(&mut w, 2);
    let bar = words_of(foot(&w));
    assert!(bar.iter().any(|t| t == "Seite 1 von 1") && bar.iter().any(|t| t == "Einrasten an"), "{bar:?}");
    assert!(bar.iter().any(|t| t.starts_with("Breite: ") && t.contains("H\u{f6}he: ") && t.contains("Winkel: ")), "{bar:?}");
    run_command(&mut w, "window.statusBar", json!({"item": "height", "shown": false}));
    frames(&mut w, 2);
    let bar = words_of(foot(&w));
    assert!(bar.iter().any(|t| t.starts_with("Breite: ") && !t.contains("H\u{f6}he") && t.contains("Winkel: ")), "{bar:?}");
    assert_eq!(w.state().status_text(), "Drawing1 \u{b7} 1 Seite");
}
