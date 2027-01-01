use super::*;

use diacraft_engine::Session;
use diacraft_help::fold::Casing;

use super::ranking::ranked;
use crate::backstage::options_dialog::OptionsTab;
use crate::test_support::notice::LAST_FAILURE;

/// Commands the sweep of search rows leaves out: they end the window, ask for a file with the system's dialog, print, or reach the network.
const SWEEP_LEFT_OUT: [(&str, &str); 12] = [
    ("app.closeWindow", "ends the window"),
    ("app.feedback", "opens the feedback page in the browser"),
    ("OfficeFeedbackHelpTab", "opens the feedback page in the browser"),
    ("file.export", "asks for a file with the system's save dialog"),
    ("file.print", "prints"),
    ("file.save", "asks for a file with the system's save dialog"),
    ("file.save_as", "asks for a file with the system's save dialog"),
    ("orgchart.import", "asks for a file with the system's open dialog"),
    ("OrgChartDataImport", "asks for a file with the system's open dialog"),
    ("print.start", "prints"),
    ("shapes.openStencil", "asks for a file with the system's open dialog"),
    ("window.insertPicture", "asks for a file with the system's open dialog"),
];

/// Commands the sweep knows answer with a parameter error when run from search, with why each is left as it is.
const SWEEP_KNOWN: [(&str, &str); 3] = [
    ("swimlane.insert", "refuses while the page has no swimlanes"),
    ("swimlane.insert_phase", "refuses while the page has no swimlanes"),
    ("window.calloutFields", "refuses while the selected shape is not a data callout"),
];

/// The states the sweep chooses every row of the box in.
const STATES: [&str; 3] = ["no drawing", "an empty drawing", "one shape selected"];

/// What a person can see of the window: its state, the drawing, the words of the status bar, what the box has open, the cards over the window and
/// what was asked of the system, the clipboard with it.
type Sight = (Value, u64, Option<String>, [bool; 8], [u64; 2]);

/// A window on a new drawing with one rectangle selected.
fn app_with_rectangle() -> DiacraftApp {
    let mut app = DiacraftApp::new(Session::new(), None);
    app.execute("file.new", &json!({})).expect("a new drawing");
    let made = app.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0})).expect("a rectangle");
    let id = u32::try_from(made["id"].as_u64().expect("the rectangle's id")).expect("a shape id");
    app.select(&[id]);
    assert_eq!(app.selection(), [id], "the rectangle is selected");
    app
}

#[test]
fn options_with_no_tab_opens_on_general_and_a_wrong_tab_is_refused_with_the_names() {
    let mut app = app_with_rectangle();
    let opened = app.execute("window.options", &json!({}));
    assert!(opened.is_ok(), "window.options with no parameters: {:?}", opened.err());
    assert_eq!(app.options_dialog_tab(), Some("General"), "the dialog opens on its first page");
    let refused = app.execute("window.options", &json!({"tab": "No Such Tab"})).unwrap_err().to_string();
    assert!(refused.contains("No Such Tab"), "the refusal names the tab: {refused}");
    for tab in OptionsTab::ALL {
        assert!(refused.contains(tab.name()), "the refusal lists {}: {refused}", tab.name());
    }
    assert_eq!(app.options_dialog_tab(), Some("General"), "the dialog stays on the page it had");
}

#[test]
fn every_command_run_from_search_accepts_no_parameters() {
    let ctx = Context::default();
    // A row's key is drawn with a Mac's symbols where the fonts hold them, and a context has fonts from its first pass on.
    let mut pass = ctx.run_ui(egui::RawInput::default(), |_| {});
    pass.textures_delta.clear();
    let mut swept: Vec<&str> = Vec::new();
    let mut wrong: Vec<String> = Vec::new();
    let mut known_failing: Vec<&str> = Vec::new();
    for (index, candidate) in candidates::all().iter().enumerate() {
        let id = candidate.id;
        if SWEEP_LEFT_OUT.iter().any(|(left, _)| *left == id) {
            continue;
        }
        let mut app = app_with_rectangle();
        let Some(row) = app.candidate_row(Some(&ctx), index) else { continue };
        if row.kind != RowKind::Command || !row.enabled {
            continue;
        }
        LAST_FAILURE.take();
        app.activate(&ctx, row, How::Click);
        swept.push(id);
        // The notice has the reason only: the kind of a refusal is read in its whole text.
        let said = format!("{} {}", LAST_FAILURE.take(), app.notice().unwrap_or_default());
        if said.contains("missing") || said.contains("invalid parameters") {
            if SWEEP_KNOWN.iter().any(|(known, _)| *known == id) {
                known_failing.push(id);
            } else {
                wrong.push(format!("{id}: {said}"));
            }
        }
    }
    assert!(swept.contains(&"window.options"), "the sweep ran window.options: {swept:?}");
    assert!(swept.len() >= 100, "the sweep ran {} commands", swept.len());
    assert!(wrong.is_empty(), "commands that answer with a parameter error when run from search:\n{}", wrong.join("\n"));
    for (known, reason) in SWEEP_KNOWN {
        assert!(known_failing.contains(&known), "the known fault of `{known}` ({reason}) is gone");
    }
}

fn app_in(state: &str) -> DiacraftApp {
    match state {
        "no drawing" => DiacraftApp::new(Session::new(), None),
        "an empty drawing" => {
            let mut app = DiacraftApp::new(Session::new(), None);
            app.execute("file.new", &json!({})).expect("a new drawing");
            app
        }
        _ => {
            let mut app = app_with_rectangle();
            // As the ribbon does before its first frame: a toggle sends the state it is not in.
            app.refresh_page_view();
            app
        }
    }
}

/// A context that has had its first pass, so that it has fonts: a row's key is drawn with a Mac's symbols where the fonts hold them.
fn warm_context() -> Context {
    let ctx = Context::default();
    let mut pass = ctx.run_ui(egui::RawInput::default(), |_| {});
    pass.textures_delta.clear();
    ctx
}

fn sight(app: &DiacraftApp, ctx: &Context) -> Sight {
    let asked = ctx.output(|output| output.commands.len()) as u64;
    let shown = [
        app.ui.search.drop.is_some(),
        app.ui.proof.spelling.is_some(),
        app.ui.proof.dictionaries.is_some(),
        app.ui.print.header_footer.is_some(),
        app.ui.doc_properties.is_some(),
        app.developer_tab(),
        app.saving.asking.is_some(),
        app.ui.system_copy.is_some(),
    ];
    let counted = [asked + app.ui.search.side.len() as u64, app.session.copy_serial()];
    (app.window_state(), app.session.revision(), app.notice().map(str::to_owned), shown, counted)
}

/// What is wrong with choosing `row`: a row that can run must do something that can be seen, and a greyed one must say why and do nothing.
fn fault_of_choosing(app: &mut DiacraftApp, ctx: &Context, row: Row) -> Option<String> {
    let (enabled, reason) = (row.enabled, row.said());
    let before = sight(app, ctx);
    LAST_FAILURE.take();
    app.activate(ctx, row, How::Click);
    let after = sight(app, ctx);
    let failed = LAST_FAILURE.take();
    if enabled {
        return (before == after && failed.is_empty()).then(|| "nothing seen".to_owned());
    }
    let Some(reason) = reason else { return Some("greyed with no reason".to_owned()) };
    if after.2.as_deref() != Some(reason.as_str()) {
        return Some(format!("greyed, and the status bar does not say \"{reason}\""));
    }
    (before.1 != after.1).then(|| "greyed, and the drawing changed".to_owned())
}

#[test]
fn choosing_any_row_does_something_that_can_be_seen_or_says_why_not() {
    let ctx = warm_context();
    let mut wrong = Vec::new();
    for state in STATES {
        for (index, candidate) in candidates::all().iter().enumerate() {
            if SWEEP_LEFT_OUT.iter().any(|(left, _)| *left == candidate.id) {
                continue;
            }
            let mut app = app_in(state);
            let Some(row) = app.candidate_row(Some(&ctx), index) else { continue };
            if let Some(fault) = fault_of_choosing(&mut app, &ctx, row) {
                wrong.push(format!("{state}: {} ({fault})", candidate.id));
            }
        }
    }
    assert!(wrong.is_empty(), "{} rows do nothing a person sees:\n{}", wrong.len(), wrong.join("\n"));
}

/// The commands that run from the command line and the MCP server only, and those that need a value only a program gives, are not listed.
#[test]
fn a_command_the_window_can_never_run_is_not_listed() {
    for id in [
        "master.new",
        "stencil.new",
        "guide.delete",
        "language.add_dictionary",
        "stencil.copy",
        "window.colorsDialog",
        "window.sampleDetail",
        "window.screentipStyle",
    ] {
        assert!(candidates::find(id).is_none(), "{id} is listed");
    }
}

/// A row whose command finds nothing to change, or turns a setting the window need not show, says so in the status bar.
#[test]
fn a_row_that_changes_nothing_on_the_screen_says_what_it_did() {
    let ctx = warm_context();
    for (id, said) in [
        ("ObjectBringToFront", "Bring to Front found nothing to change."),
        ("SelectAll", "Select All found nothing to change."),
        ("ThemeApplyToNewShapes", "Apply Theme to New Shapes is off."),
        ("ShowTags", "Reveal Tags is off."),
    ] {
        let mut app = app_in("one shape selected");
        if id == "ObjectBringToFront" {
            // A shape alone on its page has none left to pass, and the row is grey for it: the one selected here is the front one of two.
            let made = app.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 7.0, "y": 5.0})).expect("a second rectangle");
            app.select(&[u32::try_from(made["id"].as_u64().expect("its id")).expect("a shape id")]);
        }
        let (index, _) = candidates::find(id).unwrap_or_else(|| panic!("{id} is listed"));
        let row = app.candidate_row(Some(&ctx), index).expect("its row");
        app.activate(&ctx, row, How::Click);
        assert_eq!(app.notice(), Some(said), "{id}");
    }
}

#[test]
fn the_recent_list_moves_an_id_to_the_front_and_keeps_five() {
    let mut list = Vec::new();
    for id in ["a", "b", "c", "d", "e", "f"] {
        push_recent(&mut list, id, MAX_RECENT_COMMANDS);
    }
    assert_eq!(list, ["f", "e", "d", "c", "b"]);
    push_recent(&mut list, "d", MAX_RECENT_COMMANDS);
    assert_eq!(list, ["d", "f", "e", "c", "b"], "no duplicate, the new one first");
}

#[test]
fn a_reason_starts_with_a_capital() {
    assert_eq!(capitalised("nothing is selected"), "Nothing is selected");
    assert_eq!(capitalised(""), "");
}

/// The first ten results of a search as the box found them before any language but English was searched: rank over the English label, place and keywords alone.
fn english_first_ten(words: &str, recent: &[String]) -> Vec<usize> {
    let all = candidates::all();
    let listed: Vec<diacraft_help::rank::Candidate<'_>> = all
        .iter()
        .enumerate()
        .map(|(n, c)| diacraft_help::rank::Candidate {
            label: c.label,
            place: &c.place,
            keywords: &c.keywords,
            english: None,
            order: u32::try_from(n).unwrap_or(u32::MAX),
            recent: recent.iter().position(|id| id == c.id).and_then(|p| u32::try_from(p).ok()),
        })
        .collect();
    diacraft_help::rank::rank(words, &listed, Casing::Standard, 10).into_iter().map(|hit| hit.index).collect()
}

#[test]
fn the_results_in_english_are_the_same_as_before() {
    const SEARCHES: [&str; 20] = [
        "bold",
        "paste",
        "copy",
        "save",
        "align",
        "group",
        "rotate",
        "text",
        "font",
        "page",
        "theme",
        "shape",
        "connector",
        "layer",
        "zoom",
        "print",
        "fill",
        "insert picture",
        "size position",
        "line",
    ];
    let recent = vec!["Bold".to_owned()];
    diacraft_i18n::set_language(diacraft_i18n::Lang::EN);
    for words in SEARCHES {
        let found = ranked(words, &recent, 10);
        let before = english_first_ten(words, &recent);
        assert!(!before.is_empty(), "{words} finds something");
        assert_eq!(found, before, "{words}");
    }
}

/// A window in Turkish finds a command by its Turkish name in small and in capital letters, and by its English one.
#[test]
fn a_turkish_name_is_found_by_the_letters_i_of_turkish_and_an_english_one_by_those_of_english() {
    let rows = "ribbon\tBold\tKalın\nribbon\tItalic\tİtalik\nribbon\tZoom\tYakınlaştır\n";
    let turkish = diacraft_i18n::install(diacraft_i18n::Catalogs::from_owned("tr", rows)).lang("tr").expect("the catalog's language");
    diacraft_i18n::set_language(turkish);
    let first = |words: &str| ranked(words, &[], 10).first().and_then(|at| candidates::all().get(*at)).map(|c| c.id);
    for words in ["kalın", "KALIN", "bold"] {
        assert_eq!(first(words), Some("Bold"), "{words}");
    }
    for words in ["italik", "İTALİK", "I\u{307}talik", "italic", "ITALIC"] {
        assert_eq!(first(words), Some("Italic"), "{words}");
    }
    // Two letters i, so that the reading of a small typo does not find the name in its place.
    for words in ["yakınlaştır", "YAKINLAŞTIR"] {
        let found = ranked(words, &[], 10);
        assert!(found.iter().any(|at| candidates::all().get(*at).is_some_and(|c| c.id == "ZoomDialog")), "{words}: {found:?}");
    }
}
