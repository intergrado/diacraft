//! How much of the settings of a drawing goes into a file.

use super::*;

/// As many letters as the longest setting of the vectors has beside the eight bytes of its name.
const LONGEST: usize = (1 << 20) - 8;

fn el(name: &str, children: Vec<Child>) -> El {
    El { name: name.to_owned(), attrs: Vec::new(), children }
}

/// `el` with the declaration that it needs to stand alone.
fn alone(mut el: El) -> Child {
    el.attrs.insert(0, (ACME.0.to_owned(), ACME.1.to_owned()));
    Child::El(el)
}

fn big(letters: usize) -> Child {
    alone(el("acme:big", vec![Child::Text("x".repeat(letters))]))
}

fn of_element(content: Vec<Child>) -> Arc<Settings> {
    held(vec![Part { attributes: Vec::new(), content, ..Part::new(Of::Element) }])
}

/// A file of a task for each of `settings`.
fn tasks(settings: impl IntoIterator<Item = Arc<Settings>>) -> File {
    let steps = (1..).zip(settings).map(|(shape, settings)| {
        let mut step = task(shape, "");
        step.common.settings = settings;
        step
    });
    nodes(steps.collect())
}

/// `depth` elements, one in the next.
fn chain(depth: usize) -> Child {
    let mut inner = el("acme:n", Vec::new());
    for _ in 1..depth {
        inner = el("acme:n", vec![Child::El(inner)]);
    }
    alone(inner)
}

fn wide(children: usize) -> Child {
    alone(el("acme:n", vec![Child::El(el("acme:n", Vec::new())); children]))
}

#[test]
fn a_setting_at_a_limit_is_written_and_one_past_it_is_left_out_alone() {
    for (at, past) in [(big(LONGEST), big(LONGEST + 1)), (chain(64), chain(65)), (wide(49_999), wide(50_000))] {
        let (text, told) = kept(&tasks([of_element(vec![at.clone()])]));
        assert!(is_all_there(&told) && text.contains("<acme:"));
        // What stands beside it is written, and what comes after it too.
        let retry = Child::El(parse(PAY[2].as_bytes()).unwrap());
        let file = tasks([of_element(vec![past, retry.clone()]), of_element(vec![retry])]);
        let (text, told) = kept(&file);
        assert_eq!((text.matches("<acme:").count(), text.matches(r#"<acme:retry times="3"/>"#).count()), (2, 2));
        assert_eq!(told.left_out, [key(1)]);
    }
}

#[test]
fn a_file_whose_one_setting_is_too_large_is_the_one_without_it() {
    let file = tasks([of_element(vec![big(LONGEST + 1)])]);
    let (text, told) = kept(&file);
    assert_eq!((told.left_out, told.namespaces), (vec![key(1)], Vec::new()));
    assert!(text == kept(&plain(&file)).0);
}

#[test]
fn the_first_setting_past_eight_mebibytes_and_every_later_one_is_left_out() {
    let retry = Child::El(parse(PAY[2].as_bytes()).unwrap());
    let mut settings: Vec<Arc<Settings>> = (0..9).map(|_| of_element(vec![big(1_000_000)])).collect();
    settings.push(of_element(vec![retry]));
    let (text, told) = kept(&tasks(settings));
    assert_eq!(text.matches("<acme:big>").count(), 8);
    assert!(!text.contains("<acme:retry"));
    assert_eq!(told.left_out, [key(9), key(10)]);
}

#[test]
fn a_large_setting_that_21_shapes_share_stands_on_the_first_eight() {
    let shared = of_element(vec![big(1_000_000)]);
    let file = tasks(vec![shared; 21]);
    let (text, told) = kept(&file);
    assert_eq!((text.matches("<acme:big>").count(), told.left_out.len()), (8, 13));
    assert_eq!(told.left_out, (9..=21).map(key).collect::<Vec<Key>>());
    assert!(text.len() < 16 << 20);
}

#[test]
fn bytes_are_counted_as_they_stand_in_the_file() {
    // Each letter takes five bytes in the file, so one of these takes more than half of the room.
    let marks = |count| of_element(vec![alone(el("acme:big", vec![Child::Text("&".repeat(count))]))]);
    let (text, told) = kept(&tasks([marks(900_000), marks(900_000)]));
    assert_eq!((text.matches("<acme:big>").count(), told.left_out), (1, vec![key(2)]));
}

#[test]
fn a_file_that_is_nearly_full_takes_the_settings_it_has_room_for() {
    let mut settings = vec![of_element(vec![big(1_000_000)]); 8];
    settings.extend(vec![Arc::default(); 312]);
    let mut file = tasks(settings);
    // 320 notes of 32,000 characters: ten million of the file's sixteen.
    for step in &mut file.pages[0].processes[0].content.nodes {
        step.common.documentation = text(&"n".repeat(32_000));
    }
    let (text, told) = kept(&file);
    let written = text.matches("<acme:big>").count();
    assert_eq!((written, told.left_out), (6, vec![key(7), key(8)]));
    assert!(text.len() <= 16 << 20);
}
