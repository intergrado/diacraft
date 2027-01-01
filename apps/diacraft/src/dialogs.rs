//! The native Open dialog: the desktop's own file chooser, through `rfd` (the portal on Linux, the system's dialog elsewhere), and the message box of a start that failed.
//!
//! The window runs the chooser on a thread of its own (`FilePicker` in the window crate), because it blocks until the person
//! chooses or cancels. This file is the app's alone: the window crate depends on no dialog library, so it builds for the web, where
//! the Open controls stay disabled.

use std::path::Path;
use std::sync::Arc;

use diacraft_ui_egui::DataPickers;
use diacraft_ui_egui::ExportPicker;
use diacraft_ui_egui::FilePicker;
use diacraft_ui_egui::FolderPicker;
use diacraft_ui_egui::dialog_words::{self as words, dialog_words};
use diacraft_ui_egui::kinds::{
    DATA_FILE_EXTENSIONS, DATA_TEXT_EXTENSIONS, DATA_WORKBOOK_EXTENSIONS, DICTIONARY_EXTENSIONS_DESKTOP, EMPLOYEE_TABLE_EXTENSIONS,
    MERMAID_EXTENSIONS, OPEN_GROUPS, PICTURE_EXTENSIONS, STENCIL_EXTENSIONS,
};
use diacraft_ui_egui::{SaveKind, SavePicker, SaveRequest};

use crate::edit_menu::with_edit_menu;

/// The title of the chooser of the file a hyperlink points at ((c)).
const LINK_FILE_TITLE: &str = words::LINK_TO_FILE;

/// The title of the Export dialog: it writes a picture of a page or a copy of the drawing.
const EXPORT_TITLE: &str = words::EXPORT;

/// The filters of the Export dialog, in the order it lists them: the pictures of a page or of the shapes selected (PNG and SVG first, then the other types), a PDF of a page, a web page of the whole drawing (`.htm` is its other name), a presentation
/// of its pages, then a diagram of the whole drawing, alone and inside a picture of a page, then a BPMN process model of its pages, then one page as a scene (the label is the owner's),
/// then one page as a Mermaid flowchart.
const EXPORT_FILTERS: [(&str, &[&str]); 22] = [
    ("PNG image (.png)", &["png"]),
    ("SVG drawing (.svg)", &["svg"]),
    ("Compressed SVG image (.svgz)", &["svgz"]),
    ("JPG image (.jpg)", &["jpg", "jpeg", "jpe", "jfif"]),
    ("GIF image (.gif)", &["gif"]),
    ("TIFF image (.tif)", &["tif", "tiff"]),
    ("BMP image (.bmp)", &["bmp", "dib"]),
    ("Enhanced Metafile (.emf)", &["emf"]),
    ("Compressed Enhanced Metafile (.emz)", &["emz"]),
    ("Windows Metafile (.wmf)", &["wmf"]),
    ("Compressed Windows Metafile (.wmz)", &["wmz"]),
    ("PDF document (.pdf)", &["pdf"]),
    ("Web page (.html)", &["html", "htm"]),
    ("Presentation (.pptx)", &["pptx"]),
    ("draw.io diagram (.drawio)", &["drawio"]),
    ("draw.io SVG (.drawio.svg)", &["drawio.svg"]),
    ("draw.io PNG (.drawio.png)", &["drawio.png"]),
    ("BPMN process model (.bpmn)", &["bpmn"]),
    (diacraft_engine::file::ExcalidrawExport::Scene.label(), &["excalidraw"]),
    (diacraft_engine::file::ExcalidrawExport::Png.label(), &["excalidraw.png"]),
    (diacraft_engine::file::ExcalidrawExport::Svg.label(), &["excalidraw.svg"]),
    ("Mermaid flowchart (.mmd)", &MERMAID_EXTENSIONS),
];

/// The filters the Export dialog lists for a name to start with: the one that takes the name's ending stands first, since Windows gives a name the ending of the filter that is chosen.
fn export_filters(suggestion: &str) -> Vec<(&'static str, &'static [&'static str])> {
    let name = suggestion.to_ascii_lowercase();
    // The longest ending that the name has: `flow.drawio.svg` ends as `svg` and as `drawio.svg`.
    let longest = |extensions: &[&str]| extensions.iter().filter(|ending| name.ends_with(&format!(".{ending}"))).map(|ending| ending.len()).max();
    let chosen = EXPORT_FILTERS.iter().enumerate().filter_map(|(at, (_, extensions))| Some((longest(extensions)?, at))).max();
    let mut filters = EXPORT_FILTERS.to_vec();
    if let Some(leading) = chosen.and_then(|(_, at)| filters.get_mut(..=at)) {
        leading.rotate_right(1);
    }
    filters
}

/// The filters of the Save dialog of a process document: the kinds asked for and no other, each with the other names of its type (`htm` of a web page).
fn document_filters(kinds: &[SaveKind]) -> Vec<(&'static str, Vec<&'static str>)> {
    let names = |extension: &'static str| {
        let listed = EXPORT_FILTERS.iter().find(|(_, extensions)| extensions.first() == Some(&extension));
        listed.map_or_else(|| vec![extension], |(_, extensions)| extensions.to_vec())
    };
    kinds.iter().map(|kind| (kind.label, names(kind.extension))).collect()
}

/// The filters of the Open dialog, in the order it lists them, the first the one it selects: the groups of [`OPEN_GROUPS`], then every file so a file with another name can be tried
/// (the window says plainly if it is not a drawing).
fn open_filters() -> [(&'static str, &'static [&'static str]); 14] {
    std::array::from_fn(|at| OPEN_GROUPS.get(at).copied().unwrap_or((words::ALL_FILES, &["*"])))
}

/// The chooser for File, Open: DiaCraft's own files first (`open_filters`).
pub fn open_picker() -> FilePicker {
    drawing_picker(words::OPEN_DRAWING)
}

/// The chooser for Compare Drawings' Browse: the drawing types File, Open lists, under a title of its own.
pub fn compare_picker() -> FilePicker {
    drawing_picker(words::COMPARE_DRAWING)
}

/// The chooser for Import Rules From, From a Drawing...: the drawing types File, Open lists, under a title of its own.
pub fn rules_picker() -> FilePicker {
    drawing_picker(words::RULES_DRAWING)
}

/// The drawing chooser under `title`: the types File, Open lists.
fn drawing_picker(title: &'static str) -> FilePicker {
    Arc::new(move || {
        let mut dialog = rfd::FileDialog::new().set_title(dialog_words(title));
        for (label, extensions) in open_filters() {
            dialog = dialog.add_filter(diacraft_ui_egui::group_words(label, extensions), extensions);
        }
        with_edit_menu(|| dialog.pick_file())
    })
}

/// The chooser for the Compare pane's Save Results: a name to start with and CSV as the only kind. A name that comes back without an extension gets `.csv` from the window.
pub fn compare_results_picker() -> ExportPicker {
    csv_save_picker(words::COMPARE_RESULTS)
}

/// The chooser for More Shapes, Open Stencil: the stencil kinds as the filter, DiaCraft's own first, and every file as a second so that a file with another name can be tried
/// (the engine says plainly if it is not a stencil).
pub fn stencil_picker() -> FilePicker {
    Arc::new(|| {
        let dialog = rfd::FileDialog::new()
            .set_title(dialog_words(words::OPEN_STENCIL))
            .add_filter(dialog_words(words::STENCILS), &STENCIL_EXTENSIONS)
            .add_filter(dialog_words(words::ALL_FILES), &["*"]);
        with_edit_menu(|| dialog.pick_file())
    })
}

/// The chooser for Insert, Pictures: the picture types as the filter, and every file as a second so that a file with another name can be tried (the engine says plainly if it is not a
/// picture).
pub fn picture_picker() -> FilePicker {
    Arc::new(|| {
        let dialog = rfd::FileDialog::new()
            .set_title(dialog_words(words::INSERT_PICTURE))
            .add_filter(dialog_words(words::PICTURES), &PICTURE_EXTENSIONS)
            .add_filter(dialog_words(words::ALL_FILES), &["*"]);
        with_edit_menu(|| dialog.pick_file())
    })
}

/// The chooser for Options, Language, Add a dictionary from a file: a Hunspell pair's `.aff` or `.dic`, or an archive that holds pairs, and every file as a second filter (the engine says
/// plainly if it holds no dictionary).
pub fn dictionary_picker() -> FilePicker {
    Arc::new(|| {
        let dialog = rfd::FileDialog::new()
            .set_title(dialog_words(words::ADD_DICTIONARY))
            .add_filter(dialog_words(words::DICTIONARIES), &DICTIONARY_EXTENSIONS_DESKTOP)
            .add_filter(dialog_words(words::ALL_FILES), &["*"]);
        with_edit_menu(|| dialog.pick_file())
    })
}

/// The chooser for the Hyperlinks dialog's Local File: every file, with no filter. The window puts the path chosen into the link's address and opens nothing.
pub fn link_file_picker() -> FilePicker {
    Arc::new(|| with_edit_menu(|| rfd::FileDialog::new().set_title(dialog_words(LINK_FILE_TITLE)).pick_file()))
}

/// Choose an employee table for the Organization Chart wizard.
pub fn employee_picker() -> FilePicker {
    Arc::new(|| {
        let dialog = rfd::FileDialog::new()
            .set_title(dialog_words(words::EMPLOYEE_DATA))
            .add_filter(dialog_words(words::EMPLOYEE_TABLES), &EMPLOYEE_TABLE_EXTENSIONS);
        with_edit_menu(|| dialog.pick_file())
    })
}

/// The choosers of the file a data set is read from (Data, External Data): the Data Selector asks for a workbook or a text file, Quick Import for either.
/// The older workbook types are not listed: DiaCraft does not read them, and the engine says so when one is chosen from All files.
pub fn data_pickers() -> DataPickers {
    DataPickers {
        workbook: data_picker(words::CHOOSE_WORKBOOK, words::WORKBOOKS, &DATA_WORKBOOK_EXTENSIONS),
        text: data_picker(words::CHOOSE_TEXT_FILE, words::TEXT_FILES, &DATA_TEXT_EXTENSIONS),
        any: data_picker(words::CHOOSE_IMPORT, words::WORKBOOKS_AND_TEXT, &DATA_FILE_EXTENSIONS),
    }
}

fn data_picker(title: &'static str, kinds: &'static str, extensions: &'static [&'static str]) -> FilePicker {
    Arc::new(move || {
        let dialog = rfd::FileDialog::new()
            .set_title(dialog_words(title))
            .add_filter(dialog_words(kinds), extensions)
            .add_filter(dialog_words(words::ALL_FILES), &["*"]);
        with_edit_menu(|| dialog.pick_file())
    })
}

/// The extensions a Save kind's filter lists: its own, and, for the diagram inside a picture that the name `suggested` ends as, the picture's too: the XDG portal's fallback that
/// sets the chosen type's extension replaces the last part of a name whose extension the filter does not list, which would give `flow.drawio.drawio.svg`.
fn filter_extensions<'a>(suggested: &str, extension: &'a str) -> Vec<&'a str> {
    match extension.rsplit_once('.') {
        Some((_, last)) if suggested.to_ascii_lowercase().ends_with(&format!(".{extension}")) => vec![extension, last],
        _ => vec![extension],
    }
}

/// The chooser for File, Save As: a name to start with (the drawing's) and the kinds of file the window asks it to offer, **the drawing's own first** (the dialog selects its
/// first kind). Which kinds, and in what order, is the window's request ([`SaveRequest`]): it asks the engine which saves are written, and this keeps no list of its own.
/// **The dialog keeps the name's extension in step with the kind chosen** (`rfd` is pinned to the fork that does this on each system, in `[patch.crates-io]`): the name starts with
/// the first kind's extension, so that is the one the dialog selects, and choosing another kind changes it to that kind's, unless the person typed an extension of their own. A name that
/// still comes back without an extension (a dialog that does not set one, such as the zenity fallback on Linux) gets the drawing's own type from the window.
pub fn save_picker() -> SavePicker {
    Arc::new(|request: SaveRequest| {
        let mut dialog = rfd::FileDialog::new().set_title(dialog_words(words::SAVE_DRAWING)).set_file_name(request.name.as_str());
        // The drawing made of a diagram has no file: the dialog starts in the folder the diagram came from.
        if let Some(directory) = &request.directory {
            dialog = dialog.set_directory(directory);
        }
        for kind in &request.kinds {
            let words = diacraft_ui_egui::kind_words(kind.label, kind.extension);
            dialog = dialog.add_filter(words, &filter_extensions(&request.name, kind.extension));
        }
        with_edit_menu(|| dialog.save_file())
    })
}

/// The chooser for the results of a simulation: a name to start with and the window's kinds as the filters. As in [`save_picker`], the dialog gives the name the extension of the
/// kind chosen.
pub fn results_picker() -> SavePicker {
    Arc::new(|request: SaveRequest| {
        let mut dialog = rfd::FileDialog::new().set_title(dialog_words(words::EXPORT_RESULTS)).set_file_name(request.name.as_str());
        for kind in &request.kinds {
            let words = diacraft_ui_egui::kind_words(kind.label, kind.extension);
            dialog = dialog.add_filter(words, &filter_extensions(&request.name, kind.extension));
        }
        with_edit_menu(|| dialog.save_file())
    })
}

/// The chooser for File, Export: a name to start with (the drawing's, as a PNG) and the kinds the engine writes as the filters (`EXPORT_FILTERS`), the one of the name's ending first
/// (`export_filters`). As in [`save_picker`], the dialog gives the name the extension of the kind chosen; a name that comes back without an extension gets `.png` from the window, and
/// one with another extension is told so in words.
pub fn export_picker() -> ExportPicker {
    Arc::new(|suggestion: String| {
        let filters = export_filters(&suggestion);
        let mut dialog = rfd::FileDialog::new().set_title(dialog_words(EXPORT_TITLE)).set_file_name(suggestion);
        for (label, extensions) in filters {
            let extension = extensions.first().copied().unwrap_or_default();
            dialog = dialog.add_filter(diacraft_ui_egui::kind_words(label, extension), extensions);
        }
        with_edit_menu(|| dialog.save_file())
    })
}

/// The chooser for the Process Document card: a name to start with and the one kind that the card chose, with the Export dialog's title. A drawing is exported as PDF and HTML too, so
/// the name alone cannot tell what is asked.
pub fn process_document_picker() -> SavePicker {
    Arc::new(|request: SaveRequest| {
        let mut dialog = rfd::FileDialog::new().set_title(dialog_words(EXPORT_TITLE)).set_file_name(request.name.as_str());
        for (label, extensions) in document_filters(&request.kinds) {
            let extension = extensions.first().copied().unwrap_or_default();
            dialog = dialog.add_filter(diacraft_ui_egui::kind_words(label, extension), &extensions);
        }
        with_edit_menu(|| dialog.save_file())
    })
}

/// The chooser for the Run Report step's Browse: a name to start with (the report's, with `.csv`) and CSV as the only kind. A name that comes back with no type
/// gets `.csv` from the window, and one with another type is told so in words.
pub fn csv_picker() -> ExportPicker {
    csv_save_picker(words::SAVE_REPORT)
}

/// The chooser of the file the Org Chart tab's Export writes the people to.
pub fn org_people_picker() -> ExportPicker {
    csv_save_picker(words::EXPORT_PEOPLE)
}

/// The chooser of the folder that holds the pictures of the people of a chart.
pub fn picture_folder_picker() -> FolderPicker {
    Arc::new(|| with_edit_menu(|| rfd::FileDialog::new().set_title(dialog_words(words::PICTURE_FOLDER)).pick_folder()))
}

/// The CSV save chooser under `title`: a name to start with, or a path whose folder the dialog starts in, and CSV as the only kind.
fn csv_save_picker(title: &'static str) -> ExportPicker {
    Arc::new(move |suggestion: String| {
        let suggestion = Path::new(&suggestion);
        let mut dialog = rfd::FileDialog::new().set_title(dialog_words(title)).add_filter(dialog_words(words::CSV_FILE), &["csv"]);
        if let Some(folder) = suggestion.parent().filter(|folder| !folder.as_os_str().is_empty()) {
            dialog = dialog.set_directory(folder);
        }
        if let Some(name) = suggestion.file_name() {
            dialog = dialog.set_file_name(name.to_string_lossy());
        }
        with_edit_menu(|| dialog.save_file())
    })
}

/// The chooser for the Print view's Save as PDF: a name to start with (the drawing's, as a PDF) and PDF as the only kind. A name that comes back without an
/// extension gets `.pdf` from the window; one with another extension is told so in words.
pub fn print_pdf_picker() -> ExportPicker {
    Arc::new(|suggestion: String| {
        let dialog = rfd::FileDialog::new()
            .set_title(dialog_words(words::PRINT_PDF))
            .set_file_name(suggestion)
            .add_filter(dialog_words(words::PDF_DOCUMENT), &["pdf"]);
        with_edit_menu(|| dialog.save_file())
    })
}

/// The message box of a start that failed (`failure`): the system's own (`rfd`: `MessageBoxW` on Windows, an alert on macOS, zenity on Linux), with an error icon and one OK button.
/// It waits until the person closes it. Where the system has no way to show it (Linux with no zenity) it shows nothing: the log and standard error have the text.
pub fn failure_box(title: &str, body: &str) {
    // The answer of a box with one button says nothing; there is nobody to tell if it could not be shown.
    let message =
        rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title(title).set_description(body).set_buttons(rfd::MessageButtons::Ok);
    let _ = with_edit_menu(|| message.show());
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft/src/dialogs/tests.rs"]
mod tests;
