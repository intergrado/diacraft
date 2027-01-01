use std::sync::Arc;

use diacraft_doc::Document;

use super::*;
use crate::history::History;

const FORMATS: [Option<FileFormat>; 4] = [Some(FileFormat::Odg), Some(FileFormat::Vsdx), Some(FileFormat::Diacraft), None];

/// What a person does to a drawing, as far as its form goes.
#[derive(Clone, Copy, Debug)]
enum Press {
    Edit,
    Undo,
    Redo,
    /// A save that leaves the drawing the form it has.
    Save,
    /// A save across that makes the drawing what its file reads as.
    SaveAcross,
}

/// A drawing told as a person would tell it: each version with the form it was made in, which the history and [`Forms`] must find again.
struct Told {
    /// The versions that Undo and Redo go through, oldest first, each by the number of its form.
    versions: Vec<usize>,
    now: usize,
    /// The form of the file, and its format.
    file: usize,
    format: Option<FileFormat>,
    /// The format of the last file of each form.
    last_file: Vec<Option<FileFormat>>,
}

/// Every way of six presses: the drawing has crossed exactly when its version has another form than the file, and says the format of the last file that had it.
#[test]
fn a_drawing_has_crossed_when_undo_or_redo_brings_back_a_version_of_another_form_than_its_file() {
    const PRESSES: [Press; 5] = [Press::Edit, Press::Undo, Press::Redo, Press::Save, Press::SaveAcross];
    let doc = Arc::new(Document::new_blank());
    let mut crossings = 0;
    for way in 0..PRESSES.len().pow(6) {
        let (mut history, mut forms) = (History::default(), Forms::default());
        let mut told = Told { versions: vec![0], now: 0, file: 0, format: FORMATS[0], last_file: vec![FORMATS[0]] };
        let mut presses = Vec::new();
        for at in 0..6u32 {
            let press = PRESSES[way / PRESSES.len().pow(at) % PRESSES.len()];
            presses.push(press);
            let written = FORMATS[(at as usize + 1) % FORMATS.len()];
            match press {
                Press::Edit => {
                    history.record(Arc::from("edit"), Arc::clone(&doc), 0);
                    told.versions.truncate(told.now + 1);
                    told.versions.push(told.versions[told.now]);
                    told.now += 1;
                }
                Press::Undo => {
                    history.undo(Arc::clone(&doc), 0);
                    told.now = told.now.saturating_sub(1);
                }
                Press::Redo => {
                    history.redo(Arc::clone(&doc), 0);
                    told.now = (told.now + 1).min(told.versions.len() - 1);
                }
                Press::Save | Press::SaveAcross => {
                    let from = forms.crossed(history.form()).map_or(told.format, |crossed| crossed.from);
                    let crossed = matches!(press, Press::SaveAcross).then_some(Crossed { from });
                    let form = forms.note_saved(history.form(), told.format, crossed);
                    history.take_form(form);
                    if crossed.is_some() {
                        told.versions[told.now] = told.last_file.len();
                        told.last_file.push(written);
                    }
                    (told.file, told.format) = (told.versions[told.now], written);
                    told.last_file[told.file] = written;
                }
            }
            let form = told.versions[told.now];
            let want = (form != told.file).then(|| Crossed { from: told.last_file[form] });
            assert_eq!(forms.crossed(history.form()), want, "{presses:?}");
            crossings += usize::from(want.is_some());
        }
    }
    assert!(crossings > 1_000, "the ways go over saves across: {crossings}");
}

/// A save made beside the session wrote an earlier version, and the drawing has gone back over a save across in the meantime.
#[test]
fn a_file_has_the_form_of_the_version_that_was_saved_and_not_of_the_drawing_now() {
    let (first, odg, vsdx) = (Form::default(), Some(FileFormat::Odg), Some(FileFormat::Vsdx));
    let mut forms = Forms::default();
    let second = forms.note_saved(first, odg, Some(Crossed { from: odg }));
    assert_eq!((forms.crossed(second), forms.crossed(first)), (None, Some(Crossed { from: odg })));
    // The save of the second form ends when the drawing has the first again.
    assert_eq!(forms.note_saved(second, vsdx, None), second);
    assert_eq!((forms.crossed(second), forms.crossed(first)), (None, Some(Crossed { from: odg })));
    // One that crossed gives the file a form that neither version has.
    let third = forms.note_saved(second, odg, Some(Crossed { from: odg }));
    assert!(third != first && third != second);
    assert_eq!((forms.crossed(second), forms.crossed(first)), (Some(Crossed { from: odg }), Some(Crossed { from: odg })));
}
