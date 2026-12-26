//! A title (or a name) of more than one line, typed on a position, goes with it through a change of family: no family's data holds a text of two lines, so the words
//! travel as typed, to the title's home in the new family.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::shown_parts_with;
use diacraft_engine::draw::worked::Worked;
use serde_json::json;

use crate::draw::shapeops::shapeops_cases::edit_shape;
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The ten families the Change Style gallery lists, by the id `orgchart.change_family` takes.
const TEN: [&str; 10] = ["outline", "tab", "side-bar", "split", "shaded", "round", "stack", "spacious", "underline", "raised"];

const TWO_LINES: &str = "Chief\nOfficer";

/// The `Style` of a word that is bold by its card's look and italic by a person: bit 1 is the look's bold, and italic is two bits, 2 for Latin and East Asian letters and 32 for the
/// letters of complex scripts (of `docs/commands/format.md`).
const BOLD_AND_ITALIC: i64 = 1 | 2 | 32;

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

fn drop_at(s: &mut Session, master: &str) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "page": 1, "x": 4.0, "y": 5.0}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A Compact card of kind `kind` (`executive`, `staff`) on a new US page → its `ID`.
fn compact_card(s: &mut Session, kind: &str) -> u32 {
    run(s, "file.new", json!({"units": "us"}));
    drop_at(s, &format!("orgchart-compact.{kind}"))
}

/// The `name` and the `title` member of the position `id`.
fn members(s: &Session, id: u32) -> (Option<u32>, Option<u32>) {
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    let parts = diacraft_engine::draw::relayout::org_group::parts(doc, &at);
    (parts.name().map(|m| m.id), parts.title().map(|m| m.id))
}

/// The shape that shows the title of the position `id`: its `title` member, else the position.
fn title_home(s: &Session, id: u32) -> u32 {
    members(s, id).1.unwrap_or(id)
}

/// The shape that shows the name of the position `id`: its `name` member, else the position.
fn name_home(s: &Session, id: u32) -> u32 {
    members(s, id).0.unwrap_or(id)
}

/// What shape `id` shows: its characters, with the results of its fields in their places.
fn displayed(s: &Session, id: u32) -> String {
    let view = diacraft_engine::draw::shown_text_view(s.document().unwrap(), 1, id).unwrap();
    let mut fields = view.fields.iter().peekable();
    let mut out = String::new();
    for (i, c) in view.chars.chars().enumerate() {
        while let Some(field) = fields.next_if(|f| f.at <= i) {
            out.push_str(&field.text);
        }
        out.push(c);
    }
    fields.for_each(|f| out.push_str(&f.text));
    out
}

fn data_of(s: &mut Session, id: u32, row: &str) -> String {
    let listed = run(s, "shapedata.list", json!({"id": id, "page": 1}));
    let fields = listed["fields"].as_array().cloned().unwrap_or_default();
    fields.iter().find(|f| f["row"].as_str() == Some(row)).and_then(|f| f["value"].as_str()).unwrap_or_default().to_owned()
}

/// Types `words` over the whole text of shape `home`.
fn type_over(s: &mut Session, home: u32, words: &str) {
    run(s, "shape.set_text", json!({"id": home, "text": words}));
}

fn change_family(s: &mut Session, family: &str) {
    run(s, "orgchart.change_family", json!({"family": family}));
}

/// What a card of `family` shows below its title line when its title is the default: nothing, but on Spacious its department's line.
fn below(family: &str) -> String {
    let mut s = Session::isolated();
    let id = compact_card(&mut s, "executive");
    change_family(&mut s, family);
    let shown = displayed(&s, title_home(&s, id));
    shown.strip_prefix("Title").expect("a fresh card shows its title first").to_owned()
}

/// What the title shape of a card of `family` shows when `words` are its title: on Compact the title line holds them alone, on the others the card's own text holds them first.
fn want(family: &str, words: &str) -> String {
    if family == "compact" { words.to_owned() } else { format!("{words}{}", below(family)) }
}

/// A Compact card of the kind `position`, made from an Outline one as a person changes the family.
fn compact_position(s: &mut Session) -> u32 {
    run(s, "file.new", json!({"units": "us"}));
    let id = drop_at(s, "orgchart.position");
    change_family(s, "compact");
    id
}

#[test]
fn a_title_of_two_lines_typed_on_a_compact_card_is_on_the_card_of_each_of_the_ten_families_and_one_undo_gives_the_old_one_back() {
    for family in TEN {
        let mut s = Session::isolated();
        let id = compact_card(&mut s, "executive");
        let line = title_home(&s, id);
        assert_ne!(line, id, "{family}: a Compact card's title is its own member's");
        type_over(&mut s, line, TWO_LINES);
        assert_eq!(displayed(&s, line), TWO_LINES, "{family}: typed");
        let (steps, hidden) = (undo_steps(&s), displayed(&s, id));
        change_family(&mut s, family);
        assert_eq!(undo_steps(&s), steps + 1, "{family}: one undo step");
        assert_eq!(displayed(&s, title_home(&s, id)), want(family, TWO_LINES), "{family}: the two lines are on the card");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(undo_steps(&s), steps, "{family}: undone");
        assert_eq!(
            (displayed(&s, title_home(&s, id)), displayed(&s, id)),
            (TWO_LINES.to_owned(), hidden),
            "{family}: one undo gives the Compact card back"
        );
    }
}

#[test]
fn a_title_of_two_lines_goes_back_to_a_compact_cards_title_line_and_leaves_the_group_as_a_fresh_compact_card_has_it() {
    for family in TEN {
        let mut s = Session::isolated();
        let id = compact_card(&mut s, "executive");
        let (line, hidden) = (title_home(&s, id), displayed(&s, id));
        type_over(&mut s, line, TWO_LINES);
        change_family(&mut s, family);
        change_family(&mut s, "compact");
        assert_eq!(displayed(&s, title_home(&s, id)), TWO_LINES, "{family}: the title line shows the two lines");
        assert_eq!(displayed(&s, id), hidden, "{family}: the group holds what a Compact card's group holds");
        assert_eq!(data_of(&mut s, id, "Title"), "Title", "{family}: no text of two lines is made a title's data");
    }
}

#[test]
fn a_title_of_two_lines_stays_through_a_chain_of_families_and_a_change_of_kind() {
    let mut s = Session::isolated();
    let id = compact_card(&mut s, "executive");
    let line = title_home(&s, id);
    type_over(&mut s, line, TWO_LINES);
    for family in ["round", "shaded", "spacious", "round", "compact", "tab", "compact"] {
        change_family(&mut s, family);
        assert_eq!(displayed(&s, title_home(&s, id)), want(family, TWO_LINES), "{family}");
    }
    change_family(&mut s, "outline");
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "Manager"}));
    assert_eq!(displayed(&s, title_home(&s, id)), want("outline", TWO_LINES), "after a change of kind in a family whose title is the group's");
}

#[test]
fn a_title_of_two_lines_replaces_only_the_titles_field_on_spacious_and_the_departments_field_stays() {
    let department = below("spacious");
    assert!(department.starts_with('\n') && department.len() > 1, "a Spacious card shows a line below its title: {department:?}");
    let mut s = Session::isolated();
    let id = compact_card(&mut s, "executive");
    let line = title_home(&s, id);
    type_over(&mut s, line, TWO_LINES);
    change_family(&mut s, "spacious");
    assert_eq!(displayed(&s, id), format!("{TWO_LINES}{department}"), "the two lines are the title and the department's line is kept below them");
    let doc = s.document().unwrap();
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    let text = doc.shape(&at).and_then(|shape| shape.text.as_ref()).expect("the card's text");
    assert_eq!(text.parts.iter().filter(|p| matches!(p, diacraft_doc::TextPart::Fld { .. })).count(), 1, "one field is left: the department's");
}

#[test]
fn a_name_of_two_lines_typed_on_a_compact_staff_card_is_the_one_line_of_the_staff_card_of_another_family() {
    let mut s = Session::isolated();
    let id = compact_card(&mut s, "staff");
    let line = name_home(&s, id);
    assert_ne!(line, id, "a Compact Staff card's name is its own member's");
    type_over(&mut s, line, "Ann\nLee");
    change_family(&mut s, "round");
    assert_eq!(members(&s, id), (None, None), "a Staff card of the ten families holds its one line itself");
    assert_eq!(displayed(&s, id), "Ann\nLee");
}

#[test]
fn a_title_of_one_line_still_goes_to_the_data_and_every_family_shows_it() {
    let mut s = Session::isolated();
    let id = compact_position(&mut s);
    let line = title_home(&s, id);
    type_over(&mut s, line, "Chief Officer");
    for family in ["round", "compact", "spacious", "compact"] {
        change_family(&mut s, family);
        assert_eq!(data_of(&mut s, id, "Title"), "Chief Officer", "{family}: the data");
        assert_eq!(displayed(&s, title_home(&s, id)), want(family, "Chief Officer"), "{family}: the title shown");
    }
}

#[test]
fn a_title_of_two_lines_typed_before_the_field_of_a_group_is_the_title_in_every_family_and_the_field_goes() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let id = drop_at(&mut s, "orgchart.executive");
    run(&mut s, "shape.set_text", json!({"id": id, "text": TWO_LINES, "start": 0, "end": 0}));
    assert_eq!(data_of(&mut s, id, "Title"), "Title", "a text of two lines is not the data");
    change_family(&mut s, "round");
    assert_eq!(displayed(&s, id), TWO_LINES, "the title's field is not shown beside the two lines");
    change_family(&mut s, "compact");
    assert_eq!(displayed(&s, title_home(&s, id)), TWO_LINES, "the title line shows the two lines");
}

#[test]
fn a_title_of_two_lines_too_long_for_a_compact_line_is_refused_in_words_and_the_card_stays() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let id = drop_at(&mut s, "orgchart.executive");
    let long = format!("{}\n{}", "x".repeat(300), "y".repeat(300));
    type_over(&mut s, id, &long);
    let steps = undo_steps(&s);
    let refused = s.execute("orgchart.change_family", &json!({"family": "compact"})).unwrap_err().to_string();
    assert!(refused.contains("512"), "{refused}");
    assert_eq!((undo_steps(&s), displayed(&s, id)), (steps, long), "nothing changed");
}

/// The parts of the own text of shape `id`.
fn group_text(s: &Session, id: u32) -> Vec<TextPart> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at).and_then(|shape| shape.text.as_deref()).map(|text| text.parts.clone()).unwrap_or_default()
}

/// The characters shape `id` shows, with the results of its fields, in runs of one weight: each run's words and whether it is bold. A run is what a `Cp` mark names: the `Character` row,
/// the shape's own or its master's.
#[expect(clippy::cast_possible_truncation, reason = "a Character Style cell is a small non-negative whole number")]
fn runs(s: &Session, id: u32) -> Vec<(String, bool)> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let res = Resolver::new(doc);
    let worked = Worked::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let bold = |row: u32| {
        let found = res.resolve(&sheet, &CellAddr::in_row("Character", None, RowKey::Ix(row), "Style"));
        found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).is_some_and(|n| n as i64 & 1 != 0)
    };
    let mut out: Vec<(String, bool)> = Vec::new();
    let mut row = 0;
    for part in shown_parts_with(&worked, &at).iter() {
        let text = match part {
            TextPart::Cp(ix) => {
                row = *ix;
                continue;
            }
            TextPart::Chars(chars) => chars.to_string(),
            TextPart::Fld { text, .. } => text.to_string(),
            _ => continue,
        };
        match out.last_mut() {
            Some((held, weight)) if *weight == bold(row) => held.push_str(&text),
            _ => out.push((text, bold(row))),
        }
    }
    out
}

/// Whether the run that holds `word` is bold.
fn weight_of(runs: &[(String, bool)], word: &str) -> Option<bool> {
    runs.iter().find(|(text, _)| text.contains(word)).map(|(_, bold)| *bold)
}

/// The runs of a fresh card of `family`.
fn fresh_runs(family: &str) -> Vec<(String, bool)> {
    let mut s = Session::isolated();
    let id = compact_card(&mut s, "executive");
    change_family(&mut s, family);
    runs(&s, id)
}

#[test]
fn a_title_of_two_lines_with_one_bold_line_stays_bold_from_round_to_shaded_to_spacious_and_one_undo_gives_the_old_card_back() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let id = drop_at(&mut s, "orgchart.executive");
    change_family(&mut s, "round");
    type_over(&mut s, id, TWO_LINES);
    run(&mut s, "text.format", json!({"ids": [id], "start": 6, "end": 13, "bold": true}));
    let mut typed = runs(&s, id);
    if typed.len() == 1 {
        // The card's title is bold already: the second line is made plain instead, so that the two runs differ.
        run(&mut s, "text.format", json!({"ids": [id], "start": 6, "end": 13, "bold": false}));
        typed = runs(&s, id);
    }
    let lines: Vec<&str> = typed.iter().map(|(words, _)| words.as_str()).collect();
    assert_eq!(lines, ["Chief\n", "Officer"], "two runs: {typed:?}");
    let own = weight_of(&typed, "Officer").unwrap();
    assert_ne!(Some(own), weight_of(&typed, "Chief"), "the lines differ in weight: {typed:?}");
    let mut before_last: (Vec<(String, bool)>, Vec<TextPart>) = (Vec::new(), Vec::new());
    for family in ["shaded", "spacious"] {
        let steps = undo_steps(&s);
        before_last = (runs(&s, id), group_text(&s, id));
        change_family(&mut s, family);
        assert_eq!(undo_steps(&s), steps + 1, "{family}: one undo step");
        let now = runs(&s, id);
        assert_eq!(displayed(&s, id), want(family, TWO_LINES), "{family}: the words");
        assert_eq!(weight_of(&now, "Officer"), Some(own), "{family}: the second line keeps the weight it had: {now:?}");
        if family == "spacious" {
            assert_eq!(
                weight_of(&now, "Department"),
                weight_of(&fresh_runs(family), "Department"),
                "the department's line has the card's own weight: {now:?}"
            );
        }
    }
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((runs(&s, id), group_text(&s, id)), before_last, "one undo gives the Shaded card back, runs and marks");
}

/// A Spacious card whose own text is "Chief", "Officer", the department's field and ` (East)` typed behind it.
fn spacious_with_words_behind_the_department(s: &mut Session) -> u32 {
    let id = compact_card(s, "executive");
    change_family(s, "spacious");
    edit_shape(s, id, |shape| {
        let mut text = shape.text.as_deref().cloned().expect("the card's text");
        let title = text.parts.iter().position(|part| matches!(part, TextPart::Fld { .. })).expect("the title's field");
        text.parts[title] = TextPart::Chars(Arc::from(TWO_LINES));
        text.parts.push(TextPart::Chars(Arc::from(" (East)")));
        shape.text = Some(Arc::new(text));
    });
    id
}

#[test]
fn words_typed_behind_the_departments_field_are_left_as_typed_from_spacious_to_round_and_one_undo_gives_the_card_back() {
    let mut s = Session::isolated();
    let id = spacious_with_words_behind_the_department(&mut s);
    let (steps, was, shown) = (undo_steps(&s), group_text(&s, id), displayed(&s, id));
    assert_eq!(shown, format!("{TWO_LINES}{} (East)", below("spacious")), "the card as typed");
    change_family(&mut s, "round");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    let now = displayed(&s, id);
    assert!(now.starts_with(TWO_LINES) && now.ends_with(" (East)"), "the words before and behind the field are both on the card: {now:?}");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((undo_steps(&s), group_text(&s, id)), (steps, was), "one undo gives the Spacious card back as typed");
}

#[test]
fn words_typed_behind_the_departments_field_go_with_the_old_text_when_the_title_goes_to_a_compact_cards_line() {
    let mut s = Session::isolated();
    let id = spacious_with_words_behind_the_department(&mut s);
    let (steps, was) = (undo_steps(&s), group_text(&s, id));
    change_family(&mut s, "compact");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_eq!(displayed(&s, title_home(&s, id)), TWO_LINES, "the title line holds the words before the department's field");
    assert!(!displayed(&s, id).contains("East"), "the card's own text is a Compact card's: {:?}", displayed(&s, id));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((undo_steps(&s), group_text(&s, id)), (steps, was), "one undo gives the Spacious card back as typed");
}

/// What the engine holds about the title of the position `id`, for the words of a failure.
fn picture(s: &mut Session, id: u32) -> String {
    let listed = run(s, "shapedata.list", json!({"id": id, "page": 1}));
    let row = listed["fields"].as_array().and_then(|fields| fields.iter().find(|f| f["row"].as_str() == Some("Title")).cloned());
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let homes = diacraft_engine::draw::relayout::org_group::text_homes(doc, &at);
    let line = doc.shape(&homes.title.at).and_then(|shape| shape.text.as_deref()).map(|text| text.parts.clone());
    format!(
        "the Title row {row:?}; the title's home is the card itself: {}, holds a field: {}; the name's home holds a field: {}; the title line's text {line:?}",
        homes.title.at == at,
        homes.title.field,
        homes.name.field
    )
}

/// A title of one line typed on the title line of a Compact card made by a drop is its Title data, and every family shows it. It does not hold yet: a dropped Compact card has no Shape Data
/// rows (its master holds none, by the spec of the Compact family), so the data has no Title row to take the words and the card is left as typed. Run it with `--run-ignored only`; it
/// goes green when a card dropped as Compact gets a Title row to type into.
#[test]
#[ignore = "a Compact card made by a drop holds no Shape Data rows, so a title typed on its line has no Title row to go to"]
fn a_title_of_one_line_typed_on_the_title_line_of_a_dropped_compact_card_is_its_title_data_and_stays_through_round() {
    for kind in ["executive", "manager"] {
        let mut s = Session::isolated();
        let id = compact_card(&mut s, kind);
        let line = title_home(&s, id);
        type_over(&mut s, line, "Chief Officer");
        let typed = data_of(&mut s, id, "Title");
        assert_eq!(typed, "Chief Officer", "{kind}: typed on the line: {}", picture(&mut s, id));
        change_family(&mut s, "round");
        let round = data_of(&mut s, id, "Title");
        assert_eq!(round, "Chief Officer", "{kind}: after Round: {}", picture(&mut s, id));
        assert_eq!(displayed(&s, id), "Chief Officer", "{kind}: the Round card shows it");
    }
}

// ---- a title typed over a Spacious card's title is the Title data while the department's field stands -----------------------------------------------------------

/// A Spacious card on a new US page, made as a person makes one → its `ID`.
fn spacious_card(s: &mut Session) -> u32 {
    run(s, "file.new", json!({"units": "us"}));
    let id = drop_at(s, "orgchart.executive");
    change_family(s, "spacious");
    id
}

/// The parts with `words` in place of the first field: the title typed over, the department's field as it stood.
fn over_the_title(parts: &mut [TextPart], words: &str) {
    let title = parts.iter().position(|part| matches!(part, TextPart::Fld { .. })).expect("the title's field");
    parts[title] = TextPart::Chars(Arc::from(words));
}

/// Types `words` over the title of the Spacious card `id`, the department's field kept.
fn type_over_the_title(s: &mut Session, id: u32, words: &str) {
    edit_shape(s, id, |shape| {
        let mut text = shape.text.as_deref().cloned().expect("the card's text");
        over_the_title(&mut text.parts, words);
        shape.text = Some(Arc::new(text));
    });
}

fn fields_in(s: &Session, id: u32) -> usize {
    group_text(s, id).iter().filter(|part| matches!(part, TextPart::Fld { .. })).count()
}

#[test]
fn a_title_typed_over_on_a_spacious_card_is_its_title_data_while_the_departments_field_stands() {
    for at_front in [false, true] {
        let mut s = Session::isolated();
        let id = spacious_card(&mut s);
        let (was_data, was) = (data_of(&mut s, id, "Title"), displayed(&s, id));
        assert_eq!(was, "Title\nDepartment", "a fresh card");
        let steps = undo_steps(&s);
        if at_front {
            // What the window sends: the words as a range of their own, at the front.
            run(&mut s, "shape.set_text", json!({"id": id, "text": "Chief Officer", "start": 0, "end": 0}));
        } else {
            type_over_the_title(&mut s, id, "Chief Officer");
        }
        assert_eq!(undo_steps(&s), steps + 1, "at the front {at_front}: one step");
        assert_eq!(data_of(&mut s, id, "Title"), "Chief Officer", "at the front {at_front}: the data takes the words");
        assert_eq!(displayed(&s, id), "Chief Officer\nDepartment", "at the front {at_front}: the card shows both fields");
        assert_eq!(fields_in(&s, id), 2, "at the front {at_front}: the title's field is back");
        assert_eq!(data_of(&mut s, id, "Department"), "Department", "at the front {at_front}: the department is as it was");
        run(&mut s, "shapedata.set", json!({"id": id, "row": "Title", "value": "Head"}));
        assert_eq!(displayed(&s, id), "Head\nDepartment", "at the front {at_front}: the data edit shows");
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "edit.undo", json!({}));
        assert_eq!((data_of(&mut s, id, "Title"), displayed(&s, id)), (was_data, was), "at the front {at_front}: undone");
    }
}

#[test]
fn a_title_of_two_lines_typed_over_on_a_spacious_card_stays_as_typed() {
    let mut s = Session::isolated();
    let id = spacious_card(&mut s);
    type_over_the_title(&mut s, id, TWO_LINES);
    assert_eq!(data_of(&mut s, id, "Title"), "Title", "a text of two lines is not the data");
    assert_eq!(displayed(&s, id), format!("{TWO_LINES}\nDepartment"));
}

#[test]
fn typed_over_title_and_department_both_stay_as_typed_and_words_on_the_departments_line_are_no_title() {
    for (words, both) in [("Chief Officer\nSales", true), ("Sales", false)] {
        let mut s = Session::isolated();
        let id = spacious_card(&mut s);
        edit_shape(&mut s, id, |shape| {
            let mut text = shape.text.as_deref().cloned().expect("the card's text");
            if both {
                text.parts = vec![TextPart::Cp(0), TextPart::Chars(Arc::from(words))];
            } else {
                let dept = text.parts.iter().rposition(|part| matches!(part, TextPart::Fld { .. })).expect("the department's field");
                text.parts[dept] = TextPart::Chars(Arc::from(words));
            }
            shape.text = Some(Arc::new(text));
        });
        assert_eq!(data_of(&mut s, id, "Title"), "Title", "{words:?}: no title");
        assert_eq!(data_of(&mut s, id, "Department"), "Department", "{words:?}: no department");
    }
}

/// The drawing of a session with the title of the Spacious card `id` typed over, as a file made elsewhere holds it (no edit followed the words).
fn file_with_the_title_typed_over(s: &Session, id: u32, dir: &Dir) -> String {
    let mut doc = s.document().unwrap().clone();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let page = Arc::make_mut(doc.pages.get_mut(0).expect("a page"));
    let n = usize::try_from(at.path[0]).unwrap();
    let mut shape = diacraft_doc::Shape::clone(page.shapes.get(n).unwrap());
    let mut text = shape.text.as_deref().cloned().expect("the card's text");
    over_the_title(&mut text.parts, "Chief Officer");
    shape.text = Some(Arc::new(text));
    page.shapes.set(n, Arc::new(shape)).unwrap();
    let bytes = diacraft_native::write(&doc, &diacraft_native::State::default(), None, &diacraft_native::WriteOptions::default()).unwrap().bytes;
    dir.write("typed.diacraft", &bytes)
}

#[test]
fn a_change_of_family_of_a_card_typed_over_elsewhere_makes_the_words_its_title_data() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    let id = spacious_card(&mut s);
    let file = file_with_the_title_typed_over(&s, id, &dir);
    let mut s = opened(&file);
    assert_eq!(data_of(&mut s, id, "Title"), "Title", "the file's data is the old one");
    change_family(&mut s, "round");
    assert_eq!(data_of(&mut s, id, "Title"), "Chief Officer", "the change takes the words to the data");
    assert_eq!(displayed(&s, id), "Chief Officer");
}

// ---- the format of the words on a name part stays through a change of kind and of family --------------------------------------------------------------------

/// The runs of shape `id`: the words and the `Style` of the `Character` row each is in, the shape's own or its master's.
#[expect(clippy::cast_possible_truncation, reason = "a Character Style cell is a small non-negative whole number")]
fn styled(s: &Session, id: u32) -> Vec<(String, i64)> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let style = |row: u32| {
        let found = res.resolve(&sheet, &CellAddr::in_row("Character", None, RowKey::Ix(row), "Style"));
        found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).map_or(0, |n| n as i64)
    };
    let mut out: Vec<(String, i64)> = Vec::new();
    let mut row = 0;
    for part in shown_parts_with(&Worked::new(doc), &at).iter() {
        match part {
            TextPart::Cp(ix) => row = *ix,
            TextPart::Chars(chars) => match out.last_mut() {
                Some((held, was)) if *was == style(row) => held.push_str(chars),
                _ => out.push((chars.to_string(), style(row))),
            },
            _ => {}
        }
    }
    out
}

/// The `HorzAlign` of the paragraph row the last mark before `word` names (row 0 with none).
#[expect(clippy::cast_possible_truncation, reason = "HorzAlign is a small whole number")]
fn align_of(s: &Session, id: u32, word: &str) -> i64 {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let res = Resolver::new(doc);
    let mut row = 0;
    for part in shown_parts_with(&Worked::new(doc), &at).iter() {
        match part {
            TextPart::Pp(ix) => row = *ix,
            TextPart::Chars(chars) if chars.contains(word) => break,
            _ => {}
        }
    }
    let found = res.resolve(&SheetRef::Shape(at.clone()), &CellAddr::in_row("Paragraph", None, RowKey::Ix(row), "HorzAlign"));
    found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).map_or(0, |n| n as i64)
}

/// The rows the marks of the text of shape `id` name that the shape does not have.
fn missing_rows(s: &Session, id: u32) -> Vec<(&'static str, u32)> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let has = |section: &str, ix: u32| {
        let rows = res.effective_rows(&sheet, &diacraft_doc::SectionKey::new(section, None)).unwrap_or_default();
        rows.iter().any(|row| row.key == RowKey::Ix(ix))
    };
    let parts = shown_parts_with(&Worked::new(doc), &at).into_owned();
    parts
        .iter()
        .filter_map(|part| match part {
            TextPart::Cp(ix) => Some(("Character", *ix)),
            TextPart::Pp(ix) => Some(("Paragraph", *ix)),
            TextPart::Tp(ix) => Some(("Tabs", *ix)),
            _ => None,
        })
        .filter(|(section, ix)| !has(section, *ix))
        .collect()
}

fn run_change_of_kind(s: &mut Session, id: u32, kind: &str) {
    run(s, "shape.run_action", json!({"id": id, "page": 1, "row": kind}));
}

/// An Outline executive whose name part holds "Ann" over "Lee" → the position's `ID`.
fn card_with_a_name_of_two_lines(s: &mut Session) -> u32 {
    run(s, "file.new", json!({"units": "us"}));
    let id = drop_at(s, "orgchart.executive");
    let name = name_home(s, id);
    assert_ne!(name, id, "an Outline card's name is its own member's");
    type_over(s, name, "Ann\nLee");
    id
}

#[test]
fn a_bold_line_and_a_right_line_of_a_name_keep_their_format_through_a_change_of_kind_and_of_family_and_back() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    let id = card_with_a_name_of_two_lines(&mut s);
    let name = name_home(&s, id);
    run(&mut s, "text.format", json!({"ids": [name], "start": 0, "end": 4, "bold": false}));
    run(&mut s, "text.format", json!({"ids": [name], "start": 4, "end": 7, "italic": true, "align": "right"}));
    let typed = styled(&s, name);
    assert_eq!(typed, [("Ann\n".to_owned(), 0), ("Lee".to_owned(), BOLD_AND_ITALIC)], "one line plain, one bold and italic");
    // An Outline name is left-aligned: right is the person's own choice.
    let right = align_of(&s, name, "Lee");
    assert_eq!(right, 2, "the second line is right-aligned");
    for step in ["Manager", "round", "outline", "compact", "tab"] {
        if step == "Manager" {
            run_change_of_kind(&mut s, id, step);
        } else {
            change_family(&mut s, step);
        }
        let name = name_home(&s, id);
        assert_eq!(styled(&s, name), typed, "{step}: the weights stay");
        assert_eq!(align_of(&s, name, "Lee"), right, "{step}: the second line stays right");
        assert!(missing_rows(&s, name).is_empty(), "{step}: no mark names a row that is not there: {:?}", missing_rows(&s, name));
    }
    let path = dir.path("out.vsdx");
    run(&mut s, "file.save_as", json!({"path": path.clone()}));
    let again = opened(&path);
    let name = name_home(&again, id);
    assert_eq!(styled(&again, name), typed, "saved and opened");
    assert!(missing_rows(&again, name).is_empty(), "saved and opened: no mark names a row that is not there: {:?}", missing_rows(&again, name));
}

#[test]
fn an_italic_name_of_two_lines_stays_italic_through_a_change_of_family() {
    let mut s = Session::isolated();
    let id = card_with_a_name_of_two_lines(&mut s);
    let name = name_home(&s, id);
    run(&mut s, "text.format", json!({"ids": [name], "italic": true}));
    let typed = styled(&s, name);
    assert_eq!(typed, [("Ann\nLee".to_owned(), BOLD_AND_ITALIC)], "the whole name bold and italic");
    change_family(&mut s, "round");
    assert_eq!(styled(&s, name_home(&s, id)), typed);
}
