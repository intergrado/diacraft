use super::*;

fn session_with_drawing() -> Session {
    let mut session = Session::isolated();
    session.execute("file.new", &serde_json::json!({})).unwrap();
    session
}

fn master(owner: DocId, number: u32) -> SideSpec {
    SideSpec {
        kind: SideKind::Master { owner, master: number, mark: Default::default() },
        title: format!("Master {number}"),
        state: State::fresh(Arc::new(Document::new_blank())),
    }
}

#[test]
fn an_id_reads_back_as_it_was_written() {
    let ids = [
        DocId::Drawing,
        DocId::Stencil("file-1".to_owned()),
        DocId::Stencil("a.b_c-D9".to_owned()),
        DocId::Master(1),
        DocId::Master(7),
        DocId::Master(u32::MAX),
    ];
    for id in ids {
        assert_eq!(DocId::parse(&id.to_string()), Ok(id.clone()), "{id}");
        assert!(id.to_string().len() <= id::MAX_ID_BYTES);
    }
}

#[test]
fn the_longest_stencil_id_fits_and_one_more_byte_does_not() {
    let room = id::MAX_ID_BYTES - "stencil:".len();
    assert!(DocId::parse(&format!("stencil:{}", "a".repeat(room))).is_ok());
    assert!(DocId::parse(&format!("stencil:{}", "a".repeat(room + 1))).is_err());
    assert!(DocId::is_stencil_id(&"a".repeat(room)));
    assert!(!DocId::is_stencil_id(&"a".repeat(room + 1)));
    assert!(!DocId::is_stencil_id(""));
}

#[test]
fn text_that_names_no_document_is_refused_and_never_panics() {
    let hostile = [
        "",
        " ",
        "drawing ",
        "Drawing",
        "master",
        "master:",
        "master:0",
        "master:00",
        "master:01",
        "master:-1",
        "master:+1",
        "master:1.5",
        "master:4294967296",
        "master:99999999999999999999",
        "master:\u{0661}",
        "stencil",
        "stencil:",
        "stencil:/",
        "stencil:a:b",
        "stencil:\u{e9}",
        "stencil:a\0b",
        "\u{202e}drawing",
    ];
    for text in hostile {
        assert!(DocId::parse(text).is_err(), "{text:?}");
    }
    let long = "m".repeat(10_000);
    assert!(DocId::parse(&long).is_err());
    assert!(DocId::parse(&format!("master:{}", "9".repeat(10_000))).is_err());
}

#[test]
fn the_most_master_windows_is_a_check_of_the_count() {
    let mut s = session_with_drawing();
    for n in 1..=MAX_MASTER_WINDOWS {
        let number = u32::try_from(n).unwrap();
        assert!(s.add_side("test", master(DocId::Drawing, number)).is_ok());
    }
    assert!(s.add_side("test", master(DocId::Drawing, 99)).is_err());
    // A stencil is no master window.
    let spec =
        SideSpec { kind: SideKind::Stencil { id: "file-1".to_owned() }, title: "S".to_owned(), state: State::fresh(Arc::new(Document::new_blank())) };
    assert!(s.add_side("test", spec).is_ok());
}

#[test]
fn a_master_number_is_never_given_twice() {
    let mut s = session_with_drawing();
    let first = s.add_side("test", master(DocId::Drawing, 1)).unwrap();
    assert_eq!(first, DocId::Master(1));
    s.side_take("test", &first).unwrap();
    assert_eq!(s.add_side("test", master(DocId::Drawing, 1)).unwrap(), DocId::Master(2));
}

#[test]
fn the_number_that_is_the_last_is_refused_and_not_wrapped() {
    let mut s = session_with_drawing();
    s.side.master_count = u32::MAX;
    assert!(s.add_side("test", master(DocId::Drawing, 1)).is_err());
    assert!(s.side.is_idle());
}

#[test]
fn a_side_document_keeps_the_caches_of_its_own() {
    let mut s = session_with_drawing();
    let id = s.add_side("test", master(DocId::Drawing, 1)).unwrap();
    s.activate("test", &id).unwrap();
    assert_eq!(s.active_document(), &id);
    s.activate("test", &DocId::Drawing).unwrap();
    assert_eq!(s.active_document(), &DocId::Drawing);
    assert_eq!(s.document_entries().len(), 2);
}

#[test]
fn an_owner_that_is_no_open_document_is_refused() {
    let mut s = session_with_drawing();
    assert!(s.add_side("test", master(DocId::Stencil("file-1".to_owned()), 1)).is_err());
    assert!(s.add_side("test", master(DocId::Master(1), 1)).is_err());
    assert!(s.side.is_idle());
}

#[test]
fn a_document_with_windows_open_is_not_taken() {
    let mut s = session_with_drawing();
    let spec =
        SideSpec { kind: SideKind::Stencil { id: "file-1".to_owned() }, title: "S".to_owned(), state: State::fresh(Arc::new(Document::new_blank())) };
    let stencil = s.add_side("test", spec).unwrap();
    let window = s.add_side("test", master(stencil.clone(), 1)).unwrap();
    assert!(s.side_take("test", &stencil).is_err());
    s.side_take("test", &window).unwrap();
    s.side_take("test", &stencil).unwrap();
    assert!(s.side.is_idle());
}

#[test]
fn a_session_with_no_side_document_keeps_nothing_for_them() {
    let mut s = session_with_drawing();
    assert!(s.side.is_idle());
    assert!(s.side.snapshot().is_none(), "a command's snapshot holds no side documents");
    assert_eq!((s.side.parked_models(), s.side.parked_hold(), s.side.parked_own()), (0, 0, 0));
    assert_eq!(s.published_held(), s.model_held().unwrap_or(0));
    // A document that is added and taken out leaves it so again.
    let id = s.add_side("test", master(DocId::Drawing, 1)).unwrap();
    assert!(!s.side.is_idle() && s.side.snapshot().is_some());
    s.side_take("test", &id).unwrap();
    assert!(s.side.is_idle() && s.side.snapshot().is_none());
    assert_eq!(s.published_held(), s.model_held().unwrap_or(0));
}
