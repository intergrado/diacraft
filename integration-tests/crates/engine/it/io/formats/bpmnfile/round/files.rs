//! Two BPMN files that somebody names, compared as drawings: for files that do not belong in the repository. The answer has no word of either.

use diacraft_engine::Session;
use serde_json::json;

use super::told::Told;
use crate::io::formats::bpmnfile::write::elements::Drawing;

/// The variables that name the two files: one that was opened, and the one that was saved of it.
const FILES: [&str; 2] = ["BPMN_FIRST_FILE", "BPMN_SECOND_FILE"];

#[test]
#[ignore = "compares the two BPMN files that BPMN_FIRST_FILE and BPMN_SECOND_FILE name"]
fn two_named_files_are_the_same_drawing() {
    let [first, second] = FILES.map(|name| {
        let path = std::env::var(name).unwrap_or_else(|_| panic!("{name} names a BPMN file"));
        let mut s = Session::isolated();
        // The words of a refusal may name what is in the file.
        assert!(s.execute("file.open", &json!({"path": path})).is_ok(), "the file that {name} names does not open");
        Told::of_opened(&mut Drawing::of(s))
    });
    println!("The first file is a drawing of {} things and the second one of {}.", first.count(), second.count());
    let differences = first.counted_differences(&second);
    assert!(differences.is_empty(), "the second file is another drawing\n{}", differences.join("\n"));
}
