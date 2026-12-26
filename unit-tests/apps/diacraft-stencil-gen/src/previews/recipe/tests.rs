use super::*;

#[test]
fn a_recipe_is_read_step_by_step_with_its_comments_left_out() {
    let text = "# the file's words\n\ntemplate basic_flowchart\n  # a comment\ndrop start terminator 2 7.5\ndrop step process 2 6.25\nsize step 1.5 -\n\
                    link start step\nlink step start flowchart.connector\nline wall walls.wall 0 0 3 0\ncell step FillForegnd RGB(1, 2, 3)\n\
                    cell step LineColor #336699\nname seed 1\nrun swimlane.create {\"id\": \"@step\", \"lanes\": 2}\n";
    let recipes = parse(text).unwrap();
    assert_eq!(recipes.len(), 1);
    let r = &recipes[0];
    assert_eq!(r.template, "basic_flowchart");
    assert_eq!(
        r.steps,
        [
            Step::Drop { name: "start".into(), master: "terminator".into(), x: 2.0, y: 7.5 },
            Step::Drop { name: "step".into(), master: "process".into(), x: 2.0, y: 6.25 },
            Step::Size { name: "step".into(), width: Some(1.5), height: None },
            Step::Link { from: "start".into(), to: "step".into(), master: None },
            Step::Link { from: "step".into(), to: "start".into(), master: Some("flowchart.connector".into()) },
            Step::Line { name: "wall".into(), master: "walls.wall".into(), from: (0.0, 0.0), to: (3.0, 0.0) },
            Step::Cell { name: "step".into(), cell: "FillForegnd".into(), formula: "RGB(1, 2, 3)".into() },
            Step::Cell { name: "step".into(), cell: "LineColor".into(), formula: "#336699".into() },
            Step::Name { name: "seed".into(), id: 1 },
            Step::Run { command: "swimlane.create".into(), params: "{\"id\": \"@step\", \"lanes\": 2}".into() },
        ]
    );
    assert!(r.text.starts_with("drop start terminator 2 7.5\ndrop step process 2 6.25\n"), "{}", r.text);
    assert!(!r.text.contains("comment") && r.text.contains("#336699"), "the comments are not part of the recipe, and a colour is: {}", r.text);
    assert_eq!(r.steps[0].master(), Some("terminator"));
    assert_eq!(r.steps[4].master(), Some("flowchart.connector"));
    assert_eq!(r.steps[3].master(), None);
}

#[test]
fn a_comment_or_a_space_changes_no_recipe_and_a_word_does() {
    let a = parse("template t\ndrop a process 1 1\n").unwrap();
    let b = parse("# x\ntemplate t\n  drop  a   process 1 1   \n   # y\n").unwrap();
    let c = parse("template t\ndrop a process 1 2\n").unwrap();
    assert_eq!(a[0].text, b[0].text);
    assert_ne!(a[0].text, c[0].text);
}

#[test]
fn a_fault_in_the_file_is_refused_naming_its_line() {
    for (text, said) in [
        ("drop a process 1 1\n", "line 1: a step before the first `template`"),
        ("template t\ndrop a process one 1\n", "line 2: `one` is not a number"),
        ("template t\ndrop a process 1 NaN\n", "line 2: `NaN` is not a length"),
        ("template t\ndrop a process 1 1e9\n", "line 2: `1e9` is not a length"),
        ("template t\nlink a b\n", "line 2: no shape is called `a` yet"),
        ("template t\ndrop a process 1 1\ndrop a process 2 2\n", "line 3: a second shape called `a`"),
        ("template t\ndrop a process 1 1\nsize a 0 1\n", "line 3: a size of `0` inches"),
        ("template t\ndrop a process 1 1\ntemplate t\ndrop b process 1 1\n", "line 3: a second recipe for `t`"),
        ("template t\nfly a\n", "line 2: `fly a` is no step"),
        ("template t\nname a 0\n", "line 2: `0` is not the ID of a shape"),
        ("template t\nname a x\n", "line 2: `x` is not the ID of a shape"),
        ("template t\ndrop a/b process 1 1\n", "line 2: `a/b` is not a name"),
    ] {
        let why = parse(text).unwrap_err();
        assert!(why.contains(said), "{text:?}: {why}");
    }
    let long: String = std::iter::once("template t\n".to_owned()).chain((0..=MAX_STEPS).map(|n| format!("drop s{n} process 1 1\n"))).collect();
    assert!(parse(&long).unwrap_err().contains("more than 64 steps"));
    assert!(parse(&"#".repeat(MAX_BYTES + 1)).unwrap_err().contains("at most"));
}

/// A template whose new drawing is a finished one is its own picture: its recipe is its name alone.
#[test]
fn a_recipe_with_no_step_is_taken_wherever_it_stands() {
    let read = parse("template t\n\ntemplate u\ndrop a process 1 1\ntemplate v\n# a note\n").unwrap();
    let told: Vec<(&str, usize)> = read.iter().map(|r| (r.template.as_str(), r.steps.len())).collect();
    assert_eq!(told, [("t", 0), ("u", 1), ("v", 0)]);
}

#[test]
fn names_belong_to_their_own_recipe() {
    let text = "template t\ndrop a process 1 1\ntemplate u\ndrop a process 1 1\nlink a a\n";
    assert_eq!(parse(text).unwrap().len(), 2, "each recipe has its own names");
    assert!(parse("template t\ndrop a process 1 1\ntemplate u\nlink a a\n").unwrap_err().contains("line 4: no shape is called `a`"));
}
