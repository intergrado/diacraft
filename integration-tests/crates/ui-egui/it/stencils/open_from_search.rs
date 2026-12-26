//! Open Stencil on a heading of the search results (public issue #40), and what a screen reader hears of More Shapes.
//!
//! The results of a search stand under a heading for each stencil. The heading of a stencil that is not open has a button Open Stencil at its end and a right-click menu of the
//! same: a press opens the stencil at the end of the title list and does not put it on view, so the search stays. In More Shapes a row with a tick is a check box, and a folder that
//! holds an open stencil says so in its name.

use std::sync::Arc;

use diacraft_engine::stencil::store::Why;
use diacraft_ui_egui::StencilFetch;
use egui::accesskit::{Role, Toggled};
use egui::{Key, Modifiers, Rect, Shape, vec2};
use egui_kittest::Node;
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, key};
use crate::host::stencil_fetch::{Fake, browser_window, file, in_the_browser};
use crate::stencils::shape_search::{every_tile_name, headings, hit, open_stencil_of, rect_of, right_click, search_for, state};
use crate::support::{Rest, TempDir, Window, click, elements_named, move_to, run_command};

/// Plumbing's and the drain fittings' headings are the two that `plumbing` finds, and neither stencil is open in a new drawing.
const FITTINGS: &str = "Drain, Waste and Vent Fittings";

/// Flowers is a stencil that is a file of its own, as Plumbing is not: the browser fetches it before it can open, and the cap of open stencils counts it. `borage` finds one
/// shape, of Flowers alone.
const FLOWERS: &str = "crops-flowers";

/// A window tall enough that every heading of the searches here is in view.
fn window() -> Window {
    edit_window([1280.0, 1600.0])
}

/// The button of the heading `heading`, where it is drawn.
fn button(w: &Window, heading: &str) -> Option<Rect> {
    w.state().element(&format!("shapes.group.{heading}.open")).map(|e| e.rect)
}

/// How many times the built-in stencil `id` is among the open ones.
fn open_count(w: &Window, id: &str) -> usize {
    w.state().session().stencils().open_builtins().iter().filter(|open| **open == id).count()
}

/// The names of the stencils of the window's list that have a title row, in the order of the list.
fn listed(w: &mut Window) -> Vec<String> {
    let list = w.state_mut().stencil_list();
    list.iter().filter(|s| !s.is_gathered()).map(|s| s.name.clone()).collect()
}

/// The title rows the window draws, from the top.
fn title_rows(w: &Window) -> Vec<String> {
    let mut rows = elements_named(w, "shapes.stencil.");
    rows.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
    rows.into_iter().map(|(n, ..)| n.trim_start_matches("shapes.stencil.").to_owned()).collect()
}

/// Each line of text the last frame drew: its words, where it stands, what its painting is cut to, and whether it ends in an ellipsis.
fn painted(w: &Window) -> Vec<(String, Rect, Rect, bool)> {
    fn walk(shape: &Shape, clip: Rect, out: &mut Vec<(String, Rect, Rect, bool)>) {
        match shape {
            Shape::Text(t) => out.push((t.galley.job.text.clone(), t.galley.rect.translate(t.pos.to_vec2()), clip, t.galley.elided)),
            Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, clip, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, clipped.clip_rect, &mut out);
    }
    out
}

/// What the focus of the pane is, as the window's state says.
fn focus(w: &Window) -> String {
    state(w)["shapesFocus"].as_str().unwrap_or_default().to_owned()
}

/// The words of the search that is shown, `null` when none is.
fn searched(w: &Window) -> Value {
    state(w)["shapeSearch"]["text"].clone()
}

/// The first master the heading of the stencil `id` shows of the search `words`, as the focus word of its tile.
fn first_tile_word(w: &mut Window, words: &str, id: &str) -> String {
    let found = w.state_mut().execute("stencil.search", &json!({ "text": words })).unwrap();
    let group = found["results"].as_array().unwrap().iter().find(|g| g["id"] == id).unwrap_or_else(|| panic!("no results of {id}: {found}"));
    format!("tile:{}", group["masters"][0]["id"].as_str().unwrap())
}

// ------------------------------------------------------------------------------------------------------------------------- which headings

#[test]
fn a_closed_stencils_heading_has_open_stencil_and_an_open_ones_has_none() {
    let mut w = window();
    search_for(&mut w, "process");
    let answer = w.state_mut().execute("stencil.search", &json!({ "text": "process" })).unwrap();
    let groups: Vec<(String, bool)> =
        answer["results"].as_array().unwrap().iter().map(|g| (g["name"].as_str().unwrap().to_owned(), g["open"].as_bool().unwrap())).collect();
    assert!(groups.iter().any(|(_, open)| *open) && groups.iter().any(|(_, open)| !*open), "both kinds: {groups:?}");
    for (name, open) in &groups {
        assert!(w.state().element(&format!("shapes.group.{name}")).is_some(), "{name} has its heading");
        assert_eq!(button(&w, name).is_some(), !*open, "{name}: a button for a closed stencil only");
    }
    // The button is at the right end of its heading.
    let (closed, _) = groups.iter().find(|(_, open)| !*open).unwrap();
    let (heading, at) = (rect_of(&w, &format!("shapes.group.{closed}")), button(&w, closed).unwrap());
    assert!(at.center().x > heading.center().x && heading.contains_rect(at), "{closed}: {at:?} in {heading:?}");
    assert!(w.query_all(By::new().role(Role::Button).label(&format!("Open Stencil {closed}"))).next().is_some(), "{closed}: its name says which");
}

#[test]
fn the_heading_of_an_open_stencil_says_so_in_its_tooltip() {
    let mut w = window();
    search_for(&mut w, "process");
    let at = rect_of(&w, "shapes.group.Basic Shapes").left_center() + vec2(40.0, 0.0);
    move_to(&mut w, at);
    for _ in 0..120 {
        w.step();
    }
    assert!(painted(&w).iter().any(|(text, ..)| text == "This stencil is open"), "{:?}", painted(&w).iter().map(|p| &p.0).collect::<Vec<_>>());
}

#[test]
fn an_open_stencil_file_and_the_quick_shapes_headings_have_no_button() {
    let dir = TempDir::new("open-from-search-file");
    let mut w = window();
    open_stencil_of(&mut w, &dir, "gadgets.vssx", &(1..=2).map(|n| format!("Gadget {n}")).collect::<Vec<_>>());
    search_for(&mut w, "gadget");
    assert_eq!(headings(&w), ["gadgets"]);
    assert!(button(&w, "gadgets").is_none(), "a file that is open has nothing to open");
    run_command(&mut w, "window.stencil", json!({ "stencil": "quick" }));
    assert!(state(&w)["shapeSearch"].is_null());
    assert!(!headings(&w).is_empty(), "the Quick Shapes are headed by their stencils");
    assert!(elements_named(&w, "shapes.group.").iter().all(|(name, ..)| !name.ends_with(".open")), "{:?}", elements_named(&w, "shapes.group."));
}

// ----------------------------------------------------------------------------------------------------------------------------- the press

/// The press opens the stencil last in the title list, leaves the search as it was, and takes the button away; after Stop search the stencil that was on view is
/// on view again and the new one stands last.
#[test]
fn a_press_opens_the_stencil_last_and_the_search_stays_without_the_button() {
    let mut w = window();
    let before = listed(&mut w);
    let shown = state(&w)["stencil"].clone();
    search_for(&mut w, "plumbing");
    let (heads, tiles) = (headings(&w), every_tile_name(&w));
    let (heading, basin) = (rect_of(&w, "shapes.group.Plumbing"), rect_of(&w, "shapes.tile.Basin"));
    assert_eq!(open_count(&w, "plumbing"), 0);
    hit(&mut w, "shapes.group.Plumbing.open");
    assert_eq!(open_count(&w, "plumbing"), 1, "opened, once");
    assert_eq!((searched(&w), state(&w)["stencil"].clone()), (json!("plumbing"), json!("search")), "the search stays");
    assert_eq!((headings(&w), every_tile_name(&w)), (heads, tiles), "the results are as they were");
    assert_eq!((rect_of(&w, "shapes.group.Plumbing"), rect_of(&w, "shapes.tile.Basin")), (heading, basin), "in their places");
    assert!(button(&w, "Plumbing").is_none(), "the button goes");
    assert!(button(&w, FITTINGS).is_some(), "the other group keeps its own");
    let after = listed(&mut w);
    assert_eq!(after.last().map(String::as_str), Some("Plumbing"), "{after:?}");
    assert_eq!(after.len(), before.len() + 1);
    // A second stencil can be opened.
    hit(&mut w, &format!("shapes.group.{FITTINGS}.open"));
    assert_eq!(open_count(&w, "dwv-fittings"), 1);
    assert_eq!(searched(&w), "plumbing");
    hit(&mut w, "shapes.search.button");
    assert!(state(&w)["shapeSearch"].is_null());
    assert_eq!(state(&w)["stencil"], shown, "the stencil that was on view before the search");
    let rows = title_rows(&w);
    assert_eq!(&rows[rows.len() - 2..], ["Plumbing", FITTINGS], "{rows:?}");
}

#[test]
fn tab_reaches_the_button_and_enter_and_space_press_it() {
    let mut w = window();
    search_for(&mut w, "plumbing");
    let plumbing = first_tile_word(&mut w, "plumbing", "plumbing");
    hit(&mut w, "shapes.tile.Basin");
    // The buttons and More results take the keyboard in the order they are drawn, with the tile the keyboard was last on in its place: from Basin, the first of Plumbing's, the
    // walk goes on to Plumbing's More results, round past the search box to the top of the gallery and down again.
    let mut order = Vec::new();
    for _ in 0..5 {
        key(&mut w, Key::Tab, Modifiers::NONE);
        order.push(focus(&w));
    }
    assert_eq!(order, ["moreResults:plumbing", "collapse", "search", "openStencil:dwv-fittings", "moreResults:dwv-fittings"]);
    key(&mut w, Key::Tab, Modifiers::NONE);
    assert_eq!(focus(&w), "openStencil:plumbing");
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    assert_eq!(open_count(&w, "plumbing"), 1, "Enter presses it");
    assert_eq!(searched(&w), "plumbing");
    assert!(button(&w, "Plumbing").is_none());
    assert_eq!(focus(&w), plumbing, "the button went with the press: the keyboard is on the heading's first shape");
    // Space presses it too: Shift+Tab goes up from the tile to the button of the other group.
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    key(&mut w, Key::Tab, Modifiers::SHIFT);
    assert_eq!(focus(&w), "openStencil:dwv-fittings");
    key(&mut w, Key::Space, Modifiers::NONE);
    w.rest();
    assert_eq!(open_count(&w, "dwv-fittings"), 1, "Space presses it");
    assert!(w.state().session().document().unwrap().pages.get(0).unwrap().shapes.is_empty(), "no key reached the drawing");
}

#[test]
fn the_right_click_menu_of_a_heading_opens_the_stencil() {
    let mut w = window();
    search_for(&mut w, "plumbing");
    let at = rect_of(&w, "shapes.group.Plumbing").left_center() + vec2(40.0, 0.0);
    right_click(&mut w, at);
    hit(&mut w, "shapes.headingMenu.open");
    assert_eq!(open_count(&w, "plumbing"), 1);
    assert_eq!(searched(&w), "plumbing");
    assert!(w.state().element("shapes.headingMenu.open").is_none(), "the menu closes");
    // A right click on the button itself opens the same menu.
    let at = button(&w, FITTINGS).unwrap().center();
    right_click(&mut w, at);
    hit(&mut w, "shapes.headingMenu.open");
    assert_eq!(open_count(&w, "dwv-fittings"), 1);
}

#[test]
fn the_heading_of_an_open_stencil_has_no_menu() {
    let mut w = window();
    search_for(&mut w, "process");
    let at = rect_of(&w, "shapes.group.Basic Shapes").left_center() + vec2(40.0, 0.0);
    right_click(&mut w, at);
    assert!(w.state().element("shapes.headingMenu.open").is_none());
}

#[test]
fn shift_f10_and_the_menu_key_open_the_menu_of_the_heading() {
    let mut w = window();
    search_for(&mut w, "plumbing");
    let basin = rect_of(&w, "shapes.tile.Basin").center();
    // Shift+Tab from Basin goes up past Plumbing's own button and the More results of the fittings to the button of the fittings.
    let to_the_button = |w: &mut Window| {
        click(w, basin);
        w.rest();
        for _ in 0..3 {
            key(w, Key::Tab, Modifiers::SHIFT);
        }
        assert_eq!(focus(w), "openStencil:dwv-fittings");
    };
    to_the_button(&mut w);
    key(&mut w, Key::F10, Modifiers::SHIFT);
    w.rest();
    assert!(w.state().element("shapes.headingMenu.open").is_some(), "Shift+F10");
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert!(w.state().element("shapes.headingMenu.open").is_none());
    assert_eq!(open_count(&w, "dwv-fittings"), 0, "Escape opened nothing");
    to_the_button(&mut w);
    key(&mut w, Key::Menu, Modifiers::NONE);
    w.rest();
    hit(&mut w, "shapes.headingMenu.open");
    assert_eq!(open_count(&w, "dwv-fittings"), 1, "the Menu key, and its item");
}

/// A refusal is told in the window's notice in the engine's words, and the button stays.
#[test]
fn a_refusal_is_told_in_the_engines_words_and_the_button_stays() {
    let dir = TempDir::new("open-from-search-full");
    let mut w = window();
    for n in 0..16 {
        open_stencil_of(&mut w, &dir, &format!("gadgets{n}.vssx"), &[format!("Gadget {n}")]);
    }
    search_for(&mut w, "borage");
    hit(&mut w, "shapes.group.Flowers.open");
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("16 stencils are open"), "{notice}");
    assert_eq!(open_count(&w, FLOWERS), 0);
    assert!(button(&w, "Flowers").is_some());
    assert_eq!(searched(&w), "borage");
}

// ------------------------------------------------------------------------------------------------------------------------- the browser's files

/// The file has not come: the window says it is fetching, and opens the stencil when it is here. The search stays all along.
#[test]
fn a_stencil_file_that_has_not_come_is_fetched_and_the_stencil_opens_when_it_is_here() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 1000.0]);
        run_command(&mut w, "shapes.search", json!({ "text": "borage" }));
        hit(&mut w, "shapes.group.Flowers.open");
        assert_eq!(w.state().notice(), Some("Loading Flowers…"));
        assert_eq!(open_count(&w, FLOWERS), 0, "not yet");
        assert_eq!(searched(&w), "borage", "the search stays while it waits");
        assert!(button(&w, "Flowers").is_some(), "and the button is there until the stencil is open");
        hit(&mut w, "shapes.group.Flowers.open");
        host.answer(FLOWERS, file(FLOWERS));
        w.rest();
        assert_eq!(open_count(&w, FLOWERS), 1, "opened once");
        assert_eq!(searched(&w), "borage", "and the search stays when the file comes");
        assert_eq!(state(&w)["stencil"], "search");
        assert!(button(&w, "Flowers").is_none());
        assert_eq!(listed(&mut w).last().map(String::as_str), Some("Flowers"));
        assert_eq!(w.state().ui_panics(), 0);
    });
}

/// A fetch that fails leaves the button, and pressing it again asks for the file once more.
#[test]
fn a_fetch_that_fails_leaves_the_button_and_a_second_press_asks_again() {
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 1000.0]);
        run_command(&mut w, "shapes.search", json!({ "text": "borage" }));
        hit(&mut w, "shapes.group.Flowers.open");
        host.answer(FLOWERS, StencilFetch::Failed(Why::Server(404)));
        w.rest();
        let notice = w.state().notice().unwrap_or_default().to_owned();
        assert!(notice.contains("could not be loaded") && notice.contains("404"), "{notice}");
        assert_eq!(open_count(&w, FLOWERS), 0);
        assert!(button(&w, "Flowers").is_some(), "the button stays");
        assert_eq!(searched(&w), "borage");
        let asked = host.wanted(FLOWERS);
        hit(&mut w, "shapes.group.Flowers.open");
        assert_eq!(host.wanted(FLOWERS), asked + 1, "asked once more");
        host.answer(FLOWERS, file(FLOWERS));
        w.rest();
        assert_eq!(open_count(&w, FLOWERS), 1);
        assert_eq!(searched(&w), "borage");
    });
}

// ------------------------------------------------------------------------------------------------------------------------------ narrow panes

/// The heading at a narrow, a middling and a wide pane: the button stands clear of the name, both are whole or end in an ellipsis, and the narrowest pane has the icon alone.
#[test]
fn the_button_never_covers_the_name_at_any_width_of_the_pane() {
    for (width, words) in [(160.0, Some(false)), (220.0, None), (400.0, Some(true))] {
        let mut w = edit_window([1280.0, 1400.0]);
        run_command(
            &mut w,
            "window.paneFloat",
            json!({ "pane": "shapes", "floating": true, "x": 20.0, "y": 40.0, "width": width, "height": 1200.0 }),
        );
        search_for(&mut w, "plumbing");
        let pane = rect_of(&w, "shapes.pane");
        assert!(pane.width() <= width && pane.width() > width - 24.0, "{width}: the pane is {pane:?}");
        for name in [FITTINGS, "Plumbing"] {
            let (heading, at) = (rect_of(&w, &format!("shapes.group.{name}")), button(&w, name).unwrap());
            assert!(heading.contains_rect(at) && at.max.x <= pane.max.x + 0.5, "{width} {name}: {at:?} in {heading:?}");
            let lines = painted(&w);
            let (_, text, clip, elided) =
                lines.iter().find(|(text, r, ..)| text == name && heading.contains(r.center())).unwrap_or_else(|| panic!("{width} {name}: no name"));
            assert!(text.max.x <= at.min.x + 0.5, "{width} {name}: the name ({text:?}) is under the button ({at:?})");
            assert!(clip.expand(0.5).contains_rect(*text), "{width} {name}: the name is cut without an ellipsis: {text:?} in {clip:?}");
            assert!(*elided || text.width() <= at.min.x - heading.min.x, "{width} {name}: {text:?}");
            let shown = lines.iter().find(|(text, r, ..)| text == "Open Stencil" && at.contains(r.center()));
            if let Some(words) = words {
                assert_eq!(shown.is_some(), words, "{width} {name}: the words of the button");
            }
            if let Some((_, text, clip, elided)) = shown {
                assert!(
                    !*elided && at.expand(0.5).contains_rect(*text) && clip.expand(0.5).contains_rect(*text),
                    "{width} {name}: {text:?} in {at:?}"
                );
            }
        }
    }
}

// ----------------------------------------------------------------------------------------------------------------------------- More Shapes

/// What a screen reader has at the row noted `element`: the node of this role and name that stands there.
fn node_at<'a>(w: &'a Window, element: &str, role: Role, label: &'a str) -> Option<Node<'a>> {
    let row = rect_of(w, element).expand(1.0);
    w.query_all(By::new().role(role).label(label)).find(|n| row.contains(n.rect().center()))
}

/// What the row `shapes.more.<name>` says: whether its check box is on, or nothing when it is no check box of that name.
fn ticked(w: &Window, element: &str, name: &str) -> Option<Toggled> {
    node_at(w, element, Role::CheckBox, name).and_then(|n| n.accesskit_node().toggled())
}

fn button_at(w: &Window, element: &str, label: &str) -> bool {
    node_at(w, element, Role::Button, label).is_some()
}

#[test]
fn more_shapes_says_which_stencils_are_open_and_which_folders_hold_one() {
    let mut w = window();
    hit(&mut w, "shapes.more");
    let held: Vec<String> =
        elements_named(&w, "shapes.holdsOpen.").into_iter().map(|(n, ..)| n.trim_start_matches("shapes.holdsOpen.").to_owned()).collect();
    let folders: Vec<String> =
        elements_named(&w, "shapes.category.").into_iter().map(|(n, ..)| n.trim_start_matches("shapes.category.").to_owned()).collect();
    assert!(held.contains(&"General".to_owned()) && held.len() < folders.len(), "some hold an open stencil and some do not: {held:?} of {folders:?}");
    for folder in &folders {
        let row = format!("shapes.category.{folder}");
        let plain = button_at(&w, &row, folder);
        let marked = button_at(&w, &row, &format!("{folder}, has open stencils"));
        assert_eq!((plain, marked), if held.contains(folder) { (false, true) } else { (true, false) }, "{folder}");
    }
    for (row, name) in
        [("shapes.moreMenu.myShapes", "My Shapes"), ("shapes.moreMenu.newMetric", "New Stencil (Metric)"), ("shapes.more.open", "Open Stencil")]
    {
        assert!(button_at(&w, row, name), "{name} is still a button");
    }
    hit(&mut w, "shapes.category.General");
    assert_eq!(ticked(&w, "shapes.more.Basic Shapes", "Basic Shapes"), Some(Toggled::True), "open");
    assert_eq!(ticked(&w, "shapes.more.Blocks", "Blocks"), Some(Toggled::False), "closed");
    assert!(!button_at(&w, "shapes.more.Basic Shapes", "Basic Shapes"), "the row is a check box and no button beside it");
    // A press turns it.
    hit(&mut w, "shapes.more.Blocks");
    assert_eq!(ticked(&w, "shapes.more.Blocks", "Blocks"), Some(Toggled::True));
}

/// A folder that loses its last open stencil loses the words. With every stencil closed no folder has them; General gets and loses them with one stencil, opened and closed from
/// its own menu.
#[test]
fn a_folder_that_loses_its_last_open_stencil_loses_the_words() {
    let mut w = window();
    let open: Vec<&'static str> = w.state().session().stencils().open_builtins().to_vec();
    for id in open {
        run_command(&mut w, "stencil.close", json!({ "id": id }));
    }
    hit(&mut w, "shapes.more");
    assert!(elements_named(&w, "shapes.holdsOpen.").is_empty(), "no stencil is open");
    assert!(button_at(&w, "shapes.category.General", "General"), "no words with nothing open");
    hit(&mut w, "shapes.category.General");
    hit(&mut w, "shapes.more.Basic Shapes");
    assert!(button_at(&w, "shapes.category.General", "General, has open stencils"), "one is open now");
    hit(&mut w, "shapes.more.Basic Shapes");
    assert!(button_at(&w, "shapes.category.General", "General"), "the words go with the last of them");
    assert!(!button_at(&w, "shapes.category.General", "General, has open stencils"));
}

#[test]
fn the_strip_menu_says_which_stencil_is_on_view() {
    let mut w = window();
    hit(&mut w, "shapes.collapse");
    hit(&mut w, "shapes.stripMore");
    assert_eq!(ticked(&w, "shapes.stripMenu.Basic Shapes", "Basic Shapes"), Some(Toggled::True), "the stencil on view");
    assert_eq!(ticked(&w, "shapes.stripMenu.Basic Flowchart", "Basic Flowchart"), Some(Toggled::False));
}

/// The first menu of More Shapes opens beside its row and not over it, in a tall window and in one too short to hold the menu under the row.
#[test]
fn the_menu_of_more_shapes_opens_beside_its_row() {
    for size in [[1280.0, 1200.0], [1280.0, 520.0]] {
        let mut w = edit_window(size);
        hit(&mut w, "shapes.more");
        let (row, first) = (rect_of(&w, "shapes.more"), rect_of(&w, "shapes.moreMenu.myShapes"));
        assert!(first.min.x >= row.max.x - 0.5, "{size:?}: the menu ({first:?}) is over its row ({row:?})");
    }
}
