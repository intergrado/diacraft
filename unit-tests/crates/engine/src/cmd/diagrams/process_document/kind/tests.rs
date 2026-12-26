use super::*;

#[test]
fn the_ending_of_the_name_says_the_type_in_any_letter_case() {
    for name in ["a.html", "a.HTM", "b/c.Html"] {
        assert_eq!(Kind::of(Path::new(name)), Some(Kind::Html), "{name}");
    }
    assert_eq!(Kind::of(Path::new("report.PdF")), Some(Kind::Pdf));
    assert_eq!(Kind::of(Path::new("report.DOCX")), Some(Kind::Docx));
}

#[test]
fn a_name_of_another_type_or_of_none_names_no_type() {
    for name in ["a.doc", "a.txt", "a", "a.pdf.txt", ".pdf", "html", "a.pdfx"] {
        assert_eq!(Kind::of(Path::new(name)), None, "{name}");
    }
}

#[test]
fn every_ending_the_report_is_offered_under_names_its_type() {
    for (ending, word) in crate::process_doc::FILE_ENDINGS {
        let kind = Kind::of(Path::new(&format!("a.{ending}"))).map(Kind::name);
        assert_eq!(kind, Some(word), "{ending}");
    }
}

/// Where the build writes no Word document, `.docx` is no type and is refused in the words for it, and another ending names the two types there are.
#[test]
fn a_build_that_writes_no_word_document_refuses_docx_in_its_own_words() {
    assert_eq!(Kind::among(Path::new("a.docx"), false), None);
    assert_eq!(Kind::among(Path::new("a.html"), false), Some(Kind::Html));
    assert_eq!(
        Kind::refusal(Path::new("a.DocX"), false),
        "The browser version writes a process document as a web page or a PDF. The desktop version writes Word too."
    );
    assert_eq!(Kind::refusal(Path::new("a.txt"), false), OTHER_TYPE_WITHOUT_WORD);
    assert_eq!(Kind::refusal(Path::new("a.txt"), true), OTHER_TYPE);
}
