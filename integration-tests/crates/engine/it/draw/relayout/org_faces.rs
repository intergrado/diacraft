//! One typeface on an org chart card: the title, which the card itself shows, and the name, which a member of the card shows, are set in one face, whichever family and kind the card is of, however it
//! came to the page, and whatever theme the page has. It is the theme's body face (of `docs/commands/themes.md`), and the drawing's own face where no theme reaches the card.

use diacraft_calc::{Budget, EvalResult, Value as Calc, evaluate_text};
use diacraft_doc::{Document, Owner, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::relayout::org_group;
use diacraft_render::with_face_reader;
use serde_json::{Value, json};

use crate::run;
use crate::support::native_common::{Dir, opened};

/// The eleven families, by the word `orgchart.change_family` takes.
const FAMILIES: [&str; 11] = ["outline", "shaded", "round", "tab", "stack", "raised", "spacious", "side-bar", "underline", "split", "compact"];

/// The seven kinds of position, by their masters' keys. Compact has no Position.
const KINDS: [&str; 7] = ["executive", "manager", "position", "assistant", "consultant", "vacancy", "staff"];

/// The theme of the Organization Chart template's page, and one with another body face.
const FIRST: &str = "fernwood";
const SECOND: &str = "tidepool";

/// A chart of three for the Organization Chart Wizard.
const STAFF: &str = "ID,Manager,Name,Title\n1,,Rita Moreau,Director\n2,1,Bruno Alves,Engineer\n3,1,Carla Nunes,Designer\n";

/// The faces of one text: its `Font`, `AsianFont` and `ComplexScriptFont` as its cells work out, and the face the renderer sets it in.
type Faces = [String; 4];

/// The faces of the first run of the words of `at`.
fn faces(d: &Document, at: &ShapeRef) -> Faces {
    let worked = |cell: &str| match evaluate_text(d, &SheetRef::Shape(at.clone()), None, &format!("Char.{cell}"), &Budget::default()).result {
        EvalResult::Value(Calc::Text(face)) => face.to_string(),
        other => format!("{other:?}"),
    };
    let drawn = with_face_reader(d, |reader| reader.named_font(at, 0)).unwrap_or_default();
    [worked("Font"), worked("AsianFont"), worked("ComplexScriptFont"), drawn]
}

/// The positions of page 1.
fn cards(d: &Document) -> Vec<ShapeRef> {
    let tops = d.page(1).unwrap().shapes.iter().map(|shape| d.find_shape(Owner::Page(1), shape.id).unwrap());
    tops.filter(|at| !org_group::parts(d, at).members.is_empty()).collect()
}

/// The faces of the title and of the name of the card `at`: a member's that says it holds the word, else the card's own.
fn words(d: &Document, at: &ShapeRef) -> (Faces, Faces) {
    let parts = org_group::parts(d, at);
    (faces(d, parts.title().map_or(at, |member| &member.at)), faces(d, parts.name().map_or(at, |member| &member.at)))
}

/// What is wrong with the cards of page 1: each is to show its title and its name in one face, `face` where one is given. A Staff card shows its name alone, on the card itself.
fn faults(s: &Session, face: Option<&str>, case: &str) -> Vec<String> {
    let d = s.document().unwrap();
    let found = cards(d);
    assert!(!found.is_empty(), "{case}: no card on the page");
    let mut out = Vec::new();
    for at in found {
        let (title, name) = words(d, &at);
        let id = d.shape(&at).unwrap().id;
        if title != name {
            out.push(format!("{case}: card {id} has its title in {title:?} and its name in {name:?}"));
        } else if let Some(face) = face.filter(|face| title[0] != *face || title[3] != *face) {
            out.push(format!("{case}: card {id} has its words in {title:?} and not in {face}"));
        }
    }
    out
}

/// Each built-in theme with its body face.
fn themes(s: &mut Session) -> Vec<(String, String)> {
    let listed = run(s, "theme.list", json!({}));
    let word = |value: &Value| value.as_str().unwrap_or_else(|| panic!("{listed}")).to_owned();
    let themes: Vec<(String, String)> = listed["themes"].as_array().unwrap().iter().map(|t| (word(&t["id"]), word(&t["fonts"]["body"]))).collect();
    let other = |id: &str| themes.iter().find(|t| t.0 == id).map(|t| t.1.clone());
    assert!(themes.len() >= 5 && other(FIRST) != other(SECOND), "two of the themes have different faces: {themes:?}");
    themes
}

fn body_face(s: &mut Session, theme: &str) -> String {
    themes(s).into_iter().find(|t| t.0 == theme).unwrap().1
}

/// [`faults`] for the theme `theme`, applied now.
fn faults_under(s: &mut Session, theme: &str, case: &str) -> Vec<String> {
    let face = body_face(s, theme);
    run(s, "theme.apply", json!({"theme": theme}));
    faults(s, Some(&face), &format!("{case}, {theme}"))
}

/// A new page of `family` with the first theme or none.
fn page_of(family: &str, themed: bool) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    // A position dropped takes the page's family.
    run(&mut s, "orgchart.change_family", json!({"family": family, "page": 1}));
    if themed {
        run(&mut s, "theme.apply", json!({"theme": FIRST}));
    }
    s
}

/// Drops the kinds of `family` that it has, in rows of three, and types a name in the Shape Data of each that holds one when `named`.
fn drop_kinds(s: &mut Session, family: &str, named: bool) {
    let stencil = if family == "outline" { "orgchart".to_owned() } else { format!("orgchart-{family}") };
    let places = [(1.5, 9.5), (4.25, 9.5), (7.0, 9.5), (1.5, 6.5), (4.25, 6.5), (7.0, 6.5), (1.5, 3.5)];
    for (kind, (x, y)) in KINDS.iter().filter(|kind| family != "compact" || **kind != "position").zip(places) {
        let made = run(s, "shape.drop", json!({"master": format!("{stencil}.{kind}"), "page": 1, "x": x, "y": y}));
        let listed = run(s, "shapedata.list", json!({"id": made["id"], "page": 1}));
        if named && listed["fields"].as_array().is_some_and(|fields| fields.iter().any(|field| field["row"] == "Name")) {
            run(s, "shapedata.set", json!({"id": made["id"], "page": 1, "row": "Name", "value": "Ana Costa"}));
        }
    }
}

fn none_of(all: &[String]) {
    assert!(all.is_empty(), "{} faults:\n{}", all.len(), all.join("\n"));
}

#[test]
fn a_dropped_card_shows_its_title_and_its_name_in_the_themes_face_in_every_family_and_under_every_theme() {
    let mut all = Vec::new();
    for family in FAMILIES {
        for named in [false, true] {
            let mut s = page_of(family, true);
            let face = body_face(&mut s, FIRST);
            drop_kinds(&mut s, family, named);
            all.extend(faults(&s, Some(&face), &format!("{family}, named {named}")));
            if named {
                for (theme, _) in themes(&mut s) {
                    all.extend(faults_under(&mut s, &theme, family));
                }
                run(&mut s, "theme.apply", json!({"theme": "none"}));
                all.extend(faults(&s, None, &format!("{family}, the theme taken off")));
            }
        }
    }
    none_of(&all);
}

#[test]
fn a_card_dropped_with_no_theme_shows_one_face_and_takes_the_face_of_a_theme_applied_later() {
    let mut all = Vec::new();
    for family in FAMILIES {
        let mut s = page_of(family, false);
        drop_kinds(&mut s, family, true);
        all.extend(faults(&s, None, &format!("{family}, no theme")));
        all.extend(faults_under(&mut s, FIRST, family));
        all.extend(faults_under(&mut s, SECOND, family));
    }
    none_of(&all);
}

#[test]
fn the_first_card_of_a_new_chart_a_dropped_one_and_the_wizards_show_one_face() {
    let dir = Dir::new();
    let path = dir.write("staff.csv", STAFF.as_bytes());
    let mapping = json!({"identifier": 0, "reports_to": 1, "name": 2, "title": 3});
    let wizard = json!({"template": "organization_chart_wizard", "units": "us", "wizard": {"input": {"path": path, "mapping": mapping}}});
    let mut all = Vec::new();
    for (case, new) in [("a new chart", json!({"template": "organization_chart", "units": "us"})), ("the wizard's chart", wizard)] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", new);
        let face = body_face(&mut s, FIRST);
        all.extend(faults(&s, Some(&face), case));
        run(&mut s, "shape.drop", json!({"master": "orgchart.manager", "page": 1, "x": 2.0, "y": 2.0}));
        all.extend(faults(&s, Some(&face), &format!("{case} and a drop")));
        // The masters of another family are new to the drawing.
        for family in ["tab", "stack", "spacious"] {
            run(&mut s, "orgchart.change_family", json!({"family": family, "page": 1}));
            all.extend(faults(&s, Some(&face), &format!("{case}, changed to {family}")));
        }
        all.extend(faults_under(&mut s, SECOND, case));
    }
    none_of(&all);
}

#[test]
fn a_card_dropped_with_apply_theme_to_new_shapes_off_shows_one_face_which_is_not_the_themes_until_a_theme_is_chosen() {
    let mut all = Vec::new();
    for family in FAMILIES {
        let own = {
            let mut s = page_of(family, false);
            drop_kinds(&mut s, family, false);
            let d = s.document().unwrap();
            words(d, &cards(d)[0]).1[3].clone()
        };
        let mut s = page_of(family, true);
        assert_ne!(own, body_face(&mut s, FIRST), "the drawing's own face is another than the theme's");
        run(&mut s, "theme.apply_to_new_shapes", json!({"on": false}));
        drop_kinds(&mut s, family, true);
        let d = s.document().unwrap();
        for at in cards(d) {
            let (title, name) = words(d, &at);
            if title != name || title[3] != own {
                all.push(format!("{family}, the setting off: title in {title:?}, name in {name:?}, not {own}"));
            }
        }
        all.extend(faults_under(&mut s, SECOND, &format!("{family}, a theme chosen later")));
        all.extend(faults_under(&mut s, FIRST, &format!("{family}, and another")));
    }
    none_of(&all);
}

#[test]
fn a_card_that_keeps_its_own_look_shows_one_face_after_a_change_of_family_and_takes_the_next_theme() {
    let mut all = Vec::new();
    for (from, to) in [("outline", "tab"), ("stack", "round"), ("compact", "spacious"), ("raised", "outline")] {
        let mut s = page_of(from, true);
        run(&mut s, "theme.apply_to_new_shapes", json!({"on": false}));
        drop_kinds(&mut s, from, true);
        run(&mut s, "orgchart.change_family", json!({"family": to, "page": 1}));
        let theme = body_face(&mut s, FIRST);
        let case = format!("{from} to {to}, the setting off");
        all.extend(faults(&s, None, &case));
        let d = s.document().unwrap();
        let took = cards(d).into_iter().filter(|at| words(d, at).1[3] == theme);
        all.extend(took.map(|at| format!("{case}: card {} took the theme's face", d.shape(&at).unwrap().id)));
        all.extend(faults_under(&mut s, SECOND, &case));
    }
    none_of(&all);
}

#[test]
fn a_saved_card_opens_with_one_face_in_each_format_and_takes_the_next_theme() {
    let dir = Dir::new();
    let mut all = Vec::new();
    for family in ["outline", "stack", "spacious", "compact"] {
        let mut s = page_of(family, true);
        let face = body_face(&mut s, FIRST);
        drop_kinds(&mut s, family, true);
        for ext in ["diacraft", "vsdx", "odg"] {
            let path = dir.path(&format!("{family}.{ext}"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut again = opened(&path);
            all.extend(faults(&again, Some(&face), &format!("{family}, {ext}")));
            all.extend(faults_under(&mut again, SECOND, &format!("{family}, {ext}")));
        }
    }
    none_of(&all);
}

#[test]
fn a_card_keeps_one_face_when_its_theme_is_removed_or_held_and_another_is_chosen() {
    let mut all = Vec::new();
    for family in FAMILIES {
        for (command, mut params, face) in [("shape.remove_theme", json!({}), None), ("shape.allow_themes", json!({"allow": false}), Some(FIRST))] {
            let mut s = page_of(family, true);
            drop_kinds(&mut s, family, true);
            let d = s.document().unwrap();
            let ids: Vec<u32> = cards(d).iter().map(|at| d.shape(at).unwrap().id).collect();
            params["ids"] = json!(ids);
            run(&mut s, command, params);
            let face = face.map(|theme| body_face(&mut s, theme));
            all.extend(faults(&s, face.as_deref(), &format!("{family}, {command}")));
            run(&mut s, "theme.apply", json!({"theme": SECOND}));
            // A card whose Allow Themes is cleared keeps the face it had, and one whose theme was removed takes the next. The words of a Compact card are its members', which are held to one face
            // here and to no theme: its group holds no scheme number for them to keep.
            let next = match face {
                Some(_) if family == "compact" => None,
                held => Some(held.unwrap_or_else(|| body_face(&mut s, SECOND))),
            };
            all.extend(faults(&s, next.as_deref(), &format!("{family}, {command} and another theme")));
        }
    }
    none_of(&all);
}
