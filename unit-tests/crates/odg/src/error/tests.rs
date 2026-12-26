//! What a person reads of a file that does not open: the words before the bracket. The exact cause behind them is for whoever runs a command.

use diacraft_container::{ContainerError, XmlError};

use super::{LimitKind, Missing, OdgError};

/// The words no person can use: the terms of the file and of the program's own parts.
const JARGON: [&str; 9] = ["element", "attribute", "namespace", "prefix", "markup", "writer", "reader", "model", "specification"];

/// The words of `error` before its bracketed cause: all of them when it has none.
fn lead(error: &OdgError) -> String {
    let shown = error.to_string();
    shown.split_once(" (").map_or(shown.clone(), |(lead, _)| lead.to_owned())
}

#[test]
fn a_file_that_does_not_open_is_told_in_plain_words_and_the_cause_stands_behind_them() {
    let cases = [
        (OdgError::NoDrawingContent { missing: Missing::DrawingBody }, "this file holds no drawing", "office:drawing"),
        (OdgError::NoDrawingContent { missing: Missing::FlatBody }, "this file holds no drawing", "office:body"),
        (OdgError::NoDrawingContent { missing: Missing::ContentPart }, "the file is damaged: a part of it is missing", "content.xml"),
        (OdgError::MissingManifest, "this file is not an OpenDocument drawing", "META-INF/manifest.xml"),
        (OdgError::NotADrawing { media_type: "text/plain".to_owned() }, "this file is not an OpenDocument drawing", "text/plain"),
        (OdgError::UnexpectedFlatRoot { root: "html".to_owned() }, "this file is not an OpenDocument drawing", "office:document"),
        (OdgError::Container(ContainerError::NotZip), "this file is not an OpenDocument drawing", "ZIP"),
        (OdgError::Container(ContainerError::ZipCorrupt { detail: "no end record".to_owned() }), "the file is damaged", "no end record"),
        (OdgError::ManifestMalformed { detail: "x".to_owned() }, "the file is damaged", "manifest"),
        (OdgError::UnexpectedRoot { part: "content.xml" }, "the file is damaged", "content.xml"),
        (
            OdgError::Xml { part: "content.xml".to_owned(), error: XmlError::Malformed { offset: 0, message: "bad".to_owned() } },
            "the file is damaged",
            "content.xml",
        ),
    ];
    for (error, plain, cause) in cases {
        let shown = error.to_string();
        assert_eq!(lead(&error), plain, "{shown}");
        assert!(shown.starts_with(&format!("{plain} (")) && shown.ends_with(')') && shown.contains(cause), "{shown}");
        for word in plain.to_lowercase().split(|c: char| !c.is_alphanumeric()) {
            assert!(!JARGON.iter().any(|term| word == *term || word == format!("{term}s")), "{word}: {plain}");
        }
    }
}

#[test]
fn a_password_and_a_size_keep_their_own_words() {
    for error in [OdgError::EncryptedPackage, OdgError::Limit { kind: LimitKind::Cells, max: 3 }] {
        let shown = error.to_string();
        assert!(!shown.starts_with("this file") && !shown.starts_with("the file"), "{shown}");
    }
}
