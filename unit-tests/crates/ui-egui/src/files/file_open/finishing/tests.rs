use diacraft_testkit::fixtures::blank_session;

use super::*;

/// A drawing that would open with fewer beside it says so, and only when there is one to close; one that is too big alone does not.
#[test]
fn a_drawing_with_no_room_beside_several_says_that_closing_one_makes_room() {
    let refused =
        |problem| Failure::Refused(EngineError::CannotOpen { cmd: OPEN.to_owned(), problem, refusal: None, msg: "not enough memory".to_owned() });
    let mut app = DiacraftApp::new(blank_session(), None);
    let alone = "There is not enough memory to open plan.vsdx. The drawing that was open is still open.";
    assert_eq!(app.words_of_failure("plan.vsdx", &refused(OpenProblem::OutOfMemory)), alone);
    app.add_drawing(blank_session()).unwrap();
    assert_eq!(app.words_of_failure("plan.vsdx", &refused(OpenProblem::OutOfMemory)), format!("{alone} Closing a drawing makes room."));
    assert!(!app.words_of_failure("plan.vsdx", &refused(OpenProblem::TooBig)).contains("Closing a drawing"));
}
