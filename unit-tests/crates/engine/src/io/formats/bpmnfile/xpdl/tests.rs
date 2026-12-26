use super::*;

/// The most that the refusals of a package say of the memory beside what is held is the sentence both readers say.
#[test]
fn a_package_the_memory_left_cannot_hold_is_refused_in_words() {
    let steps = r#"<Activity Id="t"/>"#.repeat(500);
    let text = format!(
        r#"<Package xmlns="http://www.wfmc.org/2009/XPDL2.2"><WorkflowProcesses><WorkflowProcess Id="p"><Activities>{steps}</Activities></WorkflowProcess></WorkflowProcesses></Package>"#
    );
    let refusal = read(text.as_bytes(), "a.xpdl", 4 << 20).unwrap_err();
    assert!(matches!(refusal.why, Why::File(ErrorKind::OutOfMemory, _)), "{refusal:?}");
    assert!(said(&refusal, &HeldMemory::default(), 0).starts_with("a.xpdl is an XPDL file DiaCraft cannot open: "));
    let beside = HeldMemory { drawing: 700, stencils: 30, process: 900 };
    assert!(said(&refusal, &beside, 0).contains("not enough memory beside what is open (bpmn_out_of_memory)"));
}

#[test]
fn a_package_is_told_by_the_end_of_its_name_or_by_its_root() {
    let package = br#"<Package xmlns="http://www.wfmc.org/2008/XPDL2.1"/>"#;
    for yes in ["a.xpdl", "/x/y.XPDL", "C:\\a.b.XpdL"] {
        assert!(is_named(yes) && is_ours(yes, b"<a/>") && !is_ours(yes, b"PK\x03\x04"), "{yes}");
        assert_eq!(crate::import::file_limit(yes, b""), Some(diacraft_bpmn::MAX_FILE_BYTES as u64));
    }
    for no in ["xpdl", ".xpdl", "a.xpdlx", "a.xpdl.txt", ""] {
        assert!(!is_named(no), "{no}");
    }
    assert!(is_ours("a.xml", package) && is_ours("a.XML", package));
    assert!(!is_ours("a.xml", b"<definitions/>") && !is_ours("a.bpmn", package) && !is_ours("a.drawio", package));
}

#[test]
fn a_file_with_another_name_is_left_to_the_next_reader() {
    let package = br#"<Package xmlns="http://www.wfmc.org/2009/XPDL2.2"/>"#;
    assert!(read_unattended(package, "a.bpmn").unwrap().is_none());
    assert!(read_unattended(b"<definitions/>", "a.xml").unwrap().is_none());
    assert!(read_unattended(package, "a.xml").unwrap().is_some());
}
