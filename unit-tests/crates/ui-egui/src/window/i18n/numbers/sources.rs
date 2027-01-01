//! The sources of the window: a number that a person reads or types goes through `panes/measure.rs`, so that a new box or a new line cannot forget the decimal mark of the
//! person's region. What a line does by itself stands in a list here with its reason.

use std::fs;
use std::path::Path;

/// What a writer does about a line that is found.
const SHOW_IT: &str = "write a number that a person reads with `regional`, `number_text` or `length_text` of `panes::measure`, which put the person's decimal mark on it, or give the line with its reason in this file's list";
const READ_IT: &str = "read a number that a person typed with `read_number`, `parse_length` or `parse_angle` of `panes::measure`, which know the person's decimal mark, or give the line with its reason in this file's list";
const SAY_IT: &str = "if a box of this file takes a number with decimals, read it with `read_number` or `parse_length` of `panes::measure` and show it with `regional`; if none does, say what the boxes hold in `BOXES`";

/// The two files that know the mark.
const HOME: [&str; 2] = ["panes/measure.rs", "window/i18n/numbers.rs"];

/// The lines that read a number by themselves: the file, a part of the line, and whose number it is.
const READ_BY_ITSELF: [(&str, &str, &str); 5] = [
    ("dialogs/garden.rs", "s.trim().parse().ok()", "the value of a cell"),
    ("edit/scene/words.rs", "value.parse::<f64>()", "the value of a cell"),
    ("features/container.rs", "wide or inches\")?.parse::<f64>()", "a parameter of a command"),
    ("files/picture_options/params.rs", "text.trim().replace(',', \".\").parse::<f64>()", "typed: these boxes take a comma in every region"),
    ("sheet/cell.rs", "text.get(..end)?.parse().ok()?", "a formula of the ShapeSheet window"),
];

/// The lines that write a number with decimals and leave the mark to a later line of the same function.
const MARKED_LATER: [(&str, &str); 4] = [
    ("backstage/print/print_view/summary.rs", "format!(\"{n:.2}\")"),
    ("canvas/grid.rs", "format!(\"{rounded:.decimals$}\")"),
    ("features/simulation/results/cells.rs", "format!(\"{value:.6}\")"),
    ("features/simulation/status_words.rs", "format!(\"{:.1}\", at.in_unit(unit))"),
];

/// The files whose sentences are a program's too, or speak of the settings file, and have the point: they take the engine's own functions.
const WITH_THE_POINT: [&str; 2] = ["edit/connectors/conn_edges.rs", "host/prefs_host/interface_prefs.rs"];

/// The files with a box of one line and no number with decimals of their own: what the boxes hold.
const BOXES: [(&str, &str); 68] = [
    ("backstage/doc_properties.rs", "words"),
    ("backstage/options_dialog/personal.rs", "a name and initials"),
    ("backstage/options_dialog/quick_access/page.rs", "words to find a command"),
    ("backstage/options_dialog/save.rs", "whole minutes"),
    ("dialogs/behavior/double_click_tab.rs", "the address of a help topic"),
    ("dialogs/data_set.rs", "a name"),
    ("dialogs/drop/off_page.rs", "a name"),
    ("dialogs/find/text_row.rs", "the text to find"),
    ("dialogs/garden.rs", "whole counts"),
    ("dialogs/layers.rs", "a name"),
    ("dialogs/page_setup/alt_text.rs", "words"),
    ("dialogs/page_setup/print_cells.rs", "numbers of the page's cells, written by `page_setup::number_text`"),
    ("dialogs/page_setup/properties.rs", "a name"),
    ("dialogs/reports_run.rs", "a path"),
    ("dialogs/select_by_type/layer_list.rs", "words to find a layer"),
    ("dialogs/shape_data/dialog_phases.rs", "a value of Shape Data"),
    ("dialogs/shape_data/field_boxes.rs", "a format of Shape Data"),
    ("dialogs/snap.rs", "whole strengths, and angles that commas part"),
    ("dialogs/theme_colours.rs", "a name"),
    ("dialogs/zoom.rs", "a whole percentage"),
    ("features/comments/author_line.rs", "a name and initials"),
    ("features/compare/dialog_phases.rs", "a path"),
    ("features/data/callout_fields.rs", "a separator"),
    ("features/data/configure_refresh.rs", "whole minutes"),
    ("features/data/file/path_box.rs", "a path"),
    ("features/data/graphic_item.rs", "values of Shape Data"),
    ("features/data/graphic_item/rows.rs", "values and expressions of Shape Data"),
    ("features/data/graphic_rename.rs", "a name"),
    ("features/data/selector.rs", "a separator and a range of cells"),
    ("features/format/styles/rename.rs", "a name"),
    ("features/format/styles/view.rs", "a name"),
    ("features/org/import.rs", "a path"),
    ("features/process_document/card.rs", "words"),
    ("features/process_properties/card.rs", "words"),
    ("features/relayout.rs", "lengths that `relayout/spacing.rs` reads and shows"),
    ("features/resources/list_card.rs", "names"),
    ("features/resources/role_card.rs", "a name"),
    ("features/simulation/values/points_card.rs", "numbers in the format of `simulation/values/numbers.rs`"),
    ("files/pages_choice.rs", "whole page numbers"),
    ("files/picture_options/groups.rs", "numbers that `picture_options/params.rs` reads"),
    ("files/web_export.rs", "a title"),
    ("help/pane.rs", "words to find a topic"),
    ("help/search/view.rs", "words to find a command"),
    ("host/file_host.rs", "a file name"),
    ("insert/field/dialog_phases.rs", "a formula"),
    ("insert/link_target.rs", "the name of a shape"),
    ("insert/links.rs", "an address and words"),
    ("insert/symbol/below.rs", "the code of a character"),
    ("insert/symbol/lists.rs", "words to find a font"),
    ("panes/explorer/pattern_dialog.rs", "a name"),
    ("panes/explorer/rename.rs", "a name"),
    ("panes/external_data/column_settings.rs", "a name and a whole width"),
    ("panes/external_data/data_source.rs", "a name"),
    ("panes/external_data/source_properties.rs", "a name"),
    ("panes/fields.rs", "what the pane gives it: the pane writes and reads the number"),
    ("panes/shape_data_sets.rs", "a name"),
    ("sheet/edit.rs", "a formula"),
    ("stencils/shapes_window/filter.rs", "words to find a shape"),
    ("stencils/shapes_window/master_properties.rs", "a name, a prompt and search words"),
    ("stencils/shapes_window/menus/my_shapes/card.rs", "a name"),
    ("stencils/shapes_window/rename_box.rs", "a name"),
    ("window/language_list.rs", "words to find a language"),
    ("window/page_tabs.rs", "a name"),
    ("window/proof/auto_correct/exceptions.rs", "a word"),
    ("window/proof/auto_correct/options_tab.rs", "words"),
    ("window/proof/dictionaries_dialog/card.rs", "a name and a word"),
    ("window/proof/language_dialog.rs", "words to find a language"),
    ("window/proof/spelling_dialog/card.rs", "a word"),
];

/// The logic files of the window: each path below `src/`, with its text.
fn sources() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let (mut folders, mut found) = (vec![root.clone()], Vec::new());
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|end| end == "rs") {
                let name = path.strip_prefix(&root).unwrap().to_str().unwrap().replace('\\', "/");
                found.push((name, fs::read_to_string(&path).unwrap()));
            }
        }
    }
    found.retain(|(name, _)| !HOME.contains(&name.as_str()));
    found.sort_unstable();
    assert!(found.len() > 500, "the sources are read: {}", found.len());
    found
}

/// The lines of code of `text` with their numbers, without those that hold a comment alone.
fn code(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines().enumerate().map(|(n, line)| (n + 1, line.trim())).filter(|(_, line)| !line.starts_with("//"))
}

/// Whether `line` makes a number with decimals of a text: `parse::<f64>()`, or a `parse()` whose result is named a number with decimals.
fn reads_a_number(line: &str) -> bool {
    let typed = line.contains("parse::<f64>") || line.contains("parse::<f32>");
    typed || (line.contains(".parse()") && (line.contains("f64") || line.contains("f32")))
}

/// Whether `line` writes a number with decimals: `{:.2}`, `{n:.2}` or `{n:.places$}`, and not `{n:.0}`.
fn writes_decimals(line: &str) -> bool {
    line.match_indices(":.").any(|(at, _)| {
        let in_braces = line.get(..at).and_then(|before| before.rfind('{').and_then(|open| before.get(open + 1..)));
        let is_name = in_braces.is_some_and(|name| name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'));
        let after = line.get(at + 2..).unwrap_or_default();
        let places = after.split('}').next().unwrap_or_default();
        is_name && after.contains('}') && (places == "*" || places.ends_with('$') || places.parse::<usize>().is_ok_and(|places| places > 0))
    })
}

#[test]
fn a_number_typed_in_a_box_is_read_with_the_persons_mark() {
    let mut wrong = Vec::new();
    let mut met = [false; READ_BY_ITSELF.len()];
    for (name, text) in sources() {
        for (n, line) in code(&text).filter(|(_, line)| reads_a_number(line)) {
            match READ_BY_ITSELF.iter().position(|(file, part, _)| *file == name && line.contains(part)) {
                Some(at) => met[at] = true,
                None => wrong.push(format!("{name}:{n}: {line}")),
            }
        }
    }
    assert!(wrong.is_empty(), "{READ_IT}:\n{}", wrong.join("\n"));
    let gone: Vec<_> = READ_BY_ITSELF.iter().zip(met).filter(|(_, met)| !met).map(|(row, _)| row).collect();
    assert!(gone.is_empty(), "take these rows out of the list, no line is theirs any more: {gone:?}");
}

#[test]
fn a_number_with_decimals_is_shown_with_the_persons_mark() {
    let functions = ["number_text", "length_text", "angle_text", "parse_length", "parse_angle"];
    let mut wrong = Vec::new();
    let mut met = [false; MARKED_LATER.len()];
    for (name, text) in sources() {
        for (n, line) in code(&text) {
            let of_the_engine =
                (line.contains("diacraft_engine::lengths::") || line.starts_with("lengths::")) && functions.iter().any(|f| line.contains(f));
            let is_marked = ["regional(", "with_decimals("].iter().any(|call| line.contains(call));
            if !(writes_decimals(line) && !is_marked) && !of_the_engine {
                continue;
            }
            let listed = MARKED_LATER.iter().position(|(file, part)| *file == name && line.contains(part));
            if let Some(at) = listed {
                met[at] = true;
            } else if !(of_the_engine && WITH_THE_POINT.contains(&name.as_str())) {
                wrong.push(format!("{name}:{n}: {line}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{SHOW_IT}:\n{}", wrong.join("\n"));
    let gone: Vec<_> = MARKED_LATER.iter().zip(met).filter(|(_, met)| !met).map(|(row, _)| row).collect();
    assert!(gone.is_empty(), "take these rows out of the list, no line is theirs any more: {gone:?}");
}

/// A box for a number that is parsed in a way the first test does not know (`parse_length` of a helper, a command that takes the text) is found by the box itself.
#[test]
fn each_file_with_a_box_reads_numbers_through_the_module_or_says_what_the_box_holds() {
    let (mut wrong, mut boxes) = (Vec::new(), Vec::new());
    for (name, text) in sources() {
        let has_a_box = code(&text).any(|(_, line)| line.contains("TextEdit::singleline(") || line.contains("DragValue::new("));
        if !has_a_box || text.contains("panes::measure::") {
            continue;
        }
        if BOXES.iter().any(|(file, _)| *file == name) { boxes.push(name) } else { wrong.push(name) }
    }
    assert!(wrong.is_empty(), "{SAY_IT}:\n{}", wrong.join("\n"));
    let gone: Vec<_> = BOXES.iter().filter(|(file, _)| !boxes.iter().any(|name| name == file)).collect();
    assert!(gone.is_empty(), "take these rows out of the list, the files read numbers through the module or have no box: {gone:?}");
}

#[test]
fn the_look_at_a_line_knows_a_number_with_decimals_from_a_whole_one() {
    for line in ["format!(\"{n:.2}\")", "format!(\"{:.1} %\", share)", "format!(\"{x:.*}\", 3, y)", "format!(\"{rounded:.decimals$}\")"] {
        assert!(writes_decimals(line), "{line}");
    }
    for line in ["format!(\"{n:.0}%\")", "(a..=b)", "\"Say: ...\"", "format!(\"{name}\")", "match x { a:. }"] {
        assert!(!writes_decimals(line), "{line}");
    }
    assert!(reads_a_number("let n: f64 = text.parse().ok()?;") && reads_a_number("text.parse::<f64>()"));
    assert!(!reads_a_number("let n: u32 = text.parse().ok()?;"));
}
