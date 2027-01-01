use super::*;

const HEAD: &str = r#"{"sample":{"name":"N","description":"D","stencils":["basic"]}}"#;

fn script(steps: &[&str]) -> String {
    let mut text = format!("{HEAD}\n");
    for step in steps {
        text.push_str(step);
        text.push('\n');
    }
    text
}

fn why(text: &str) -> String {
    parse(text).unwrap_err()
}

#[test]
fn every_built_in_script_reads_and_names_its_stencils() {
    let mut seen = Vec::new();
    for sample in &SAMPLES {
        let script = parse(sample.script).unwrap_or_else(|e| panic!("{}: {e}", sample.id));
        assert!(!script.steps.is_empty(), "{}", sample.id);
        assert!(!seen.contains(&script.header.name), "{}: a second sample of the same name", sample.id);
        seen.push(script.header.name.clone());
        // The ids are those of the built-in or bundled stencils (a header of unknown ones would have been refused) and each is named once.
        let mut stencils = script.header.stencils.clone();
        stencils.dedup();
        assert_eq!(stencils.len(), script.header.stencils.len(), "{}", sample.id);
        // Every stencil a step names is one of the header's: the drawing opens with what it was drawn with.
        for step in &script.steps {
            if let Some(stencil) = step.params.get("stencil").and_then(Value::as_str) {
                assert!(script.header.stencils.contains(&stencil), "{}: {stencil} is not in the header", sample.id);
            }
        }
        assert!(find(sample.id).is_some_and(|found| found.script == sample.script));
    }
    assert!(find("nothing").is_none());
}

/// A built-in script is a file of the repository, so it is written by hand or by a person: the caps and the checks hold for it as for any other.
#[test]
fn every_built_in_script_is_within_the_caps() {
    for sample in &SAMPLES {
        assert!(sample.script.len() <= MAX_BYTES, "{}", sample.id);
        assert!(sample.script.lines().count() <= MAX_STEPS, "{}", sample.id);
        assert!(sample.script.lines().all(|l| l.len() <= MAX_LINE_BYTES), "{}", sample.id);
    }
}

#[test]
fn a_header_that_is_not_the_first_line_or_not_whole_is_refused() {
    for (text, part) in [
        ("", "empty"),
        ("\n\n", "empty"),
        ("not json", "not JSON"),
        (r#"{"command":"shape.drop"}"#, "first line must be the header"),
        (r#"{"sample":{"name":"N","description":"D","stencils":[]},"command":"x"}"#, "first line must be the header"),
        (r#"{"sample":{"description":"D","stencils":[]}}"#, "`name`"),
        (r#"{"sample":{"name":"","description":"D","stencils":[]}}"#, "`name`"),
        (r#"{"sample":{"name":"a\nb","description":"D","stencils":[]}}"#, "`name`"),
        (r#"{"sample":{"name":"N","description":4,"stencils":[]}}"#, "`description`"),
        (r#"{"sample":{"name":"N","description":"D"}}"#, "`stencils`"),
        (r#"{"sample":{"name":"N","description":"D","stencils":[3]}}"#, "`stencils`"),
        (r#"{"sample":{"name":"N","description":"D","stencils":["no_such"]}}"#, "no stencil `no_such`"),
        (r#"{"sample":{"name":"N","description":"D","stencils":[],"x":1}}"#, "unknown key `x`"),
    ] {
        assert!(why(text).contains(part), "{text}: {}", why(text));
    }
    let long = format!(r#"{{"sample":{{"name":"{}","description":"D","stencils":[]}}}}"#, "n".repeat(MAX_NAME_CHARS + 1));
    assert!(why(&long).contains("`name`"));
    let many = format!(r#"{{"sample":{{"name":"N","description":"D","stencils":[{}]}}}}"#, vec![r#""basic""#; MAX_STENCILS + 1].join(","));
    assert!(why(&many).contains("more than 16 stencils"));
}

#[test]
fn an_unknown_command_or_one_a_sample_cannot_run_is_refused_before_any_step_runs() {
    let drop = r#"{"command":"shape.drop","params":{"master":"rectangle","stencil":"basic","page":1,"x":1,"y":1}}"#;
    for (step, part) in [
        (r#"{"command":"shape.fly"}"#, "unknown command `shape.fly`"),
        (r#"{"command":"file.save_as","params":{"path":"x.diacraft"}}"#, "a sample cannot run `file.save_as`"),
        (r#"{"command":"file.new"}"#, "a sample cannot run `file.new`"),
        (r#"{"command":"file.export","params":{"path":"x.png"}}"#, "a sample cannot run `file.export`"),
        (r#"{"command":"command.batch","params":{"commands":[]}}"#, "a sample cannot run `command.batch`"),
        (r#"{"command":"edit.undo"}"#, "a sample cannot run `edit.undo`"),
        (r#"{"command":"edit.redo"}"#, "a sample cannot run `edit.redo`"),
        (r#"{"command":"insert.picture","params":{"path":"/etc/passwd"}}"#, "a sample cannot run `insert.picture`"),
        (r#"{"command":"stencil.open","params":{"path":"/tmp/x.vssx"}}"#, "a sample cannot run `stencil.open`"),
        (r#"{"params":{}}"#, "no `command`"),
        (r#"{"command":"shape.drop","params":[1]}"#, "must be a JSON object"),
        (r#"{"command":"shape.drop","extra":1}"#, "unknown key `extra`"),
        ("[1]", "a step must be an object"),
        ("{", "line 3"),
    ] {
        let text = script(&[drop, step]);
        let said = why(&text);
        assert!(said.contains(part), "{step}: {said}");
        assert!(said.starts_with("line 3:"), "{step}: the line is named: {said}");
    }
}

/// A step over the command line's caps is refused, and so is a script over them.
#[test]
fn a_script_over_the_command_lines_caps_is_refused() {
    let step = r#"{"command":"edit.copy"}"#;
    let mut many = format!("{HEAD}\n");
    for _ in 0..=MAX_STEPS {
        many.push_str(step);
        many.push('\n');
    }
    assert!(why(&many).contains("more than 100000 steps"));
    let long = script(&[&format!(r#"{{"command":"edit.copy","params":{{"x":"{}"}}}}"#, "x".repeat(MAX_LINE_BYTES))]);
    assert!(why(&long).contains("line 2: the line is longer than 16 MiB"));
    assert!(why(&format!("{HEAD}\n{}", " ".repeat(MAX_BYTES))).contains("more than 64 MiB"));
    // A header line over the line cap is refused too.
    let header = format!(r#"{{"sample":{{"name":"{}","description":"D","stencils":[]}}}}"#, "n".repeat(MAX_LINE_BYTES));
    assert!(why(&header).contains("longer than 16 MiB"));
}

#[test]
fn a_script_builds_its_drawing_and_a_failing_step_names_itself_and_makes_none() {
    let good = parse(&script(&[r#"{"command":"shape.drop","params":{"master":"rectangle","stencil":"basic","page":1,"x":1,"y":1}}"#])).unwrap();
    let doc = build(&Budget::private(), &good, Units::Us).unwrap();
    assert_eq!(doc.first_foreground_page().unwrap().shapes.iter().count(), 1);
    let bad = parse(&script(&[
        r#"{"command":"shape.drop","params":{"master":"rectangle","stencil":"basic","page":1,"x":1,"y":1}}"#,
        r#"{"command":"shape.set_text","params":{"id":99,"text":"nobody"}}"#,
    ]))
    .unwrap();
    let said = build(&Budget::private(), &bad, Units::Metric).unwrap_err();
    assert!(said.starts_with("step 2 (`shape.set_text`) failed:"), "{said}");
    assert_eq!(said.matches("shape.set_text").count(), 1, "the command is named once: {said}");
}

/// A byte order mark that an editor puts before the header is not part of it, and a blank line between steps is nothing.
#[test]
fn a_byte_order_mark_and_blank_lines_are_passed_over() {
    let text = format!("\u{feff}{HEAD}\n\n{{\"command\":\"edit.copy\"}}\n\n");
    assert_eq!(parse(&text).unwrap().steps.len(), 1);
}

/// The window shows a sample's name and description in its language, and a row exists for each only while the list of words holds them as the header writes them.
#[test]
fn the_list_of_words_holds_each_samples_name_and_description() {
    for sample in &SAMPLES {
        let header = parse(sample.script).unwrap_or_else(|e| panic!("{}: {e}", sample.id)).header;
        for words in [&header.name, &header.description] {
            assert!(SAMPLE_WORDS.contains(&words.as_str()), "{}: {words}", sample.id);
        }
    }
    assert_eq!(SAMPLE_WORDS.len(), 2 * SAMPLES.len());
}
