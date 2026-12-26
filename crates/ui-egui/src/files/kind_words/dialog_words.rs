//! The titles and the filter names of the system's file dialogs. The desktop app builds the dialogs and takes every word they hold from here, so that the list of translated
//! words holds them and the window looks them up. The names of programs and the extensions stay as they are.

use diacraft_i18n::{n_, text};

// i18n: The title of a file dialog of the system.
pub const OPEN_DRAWING: &str = n_!("Open a drawing");

// i18n: The title of a file dialog of the system.
pub const COMPARE_DRAWING: &str = n_!("Choose the drawing to compare it with");

// i18n: The title of a file dialog of the system.
pub const RULES_DRAWING: &str = n_!("Choose a drawing to import rules from");

// i18n: The title of a file dialog of the system.
pub const COMPARE_RESULTS: &str = n_!("Save the changes as a CSV file");

// i18n: The title of a file dialog of the system.
pub const OPEN_STENCIL: &str = n_!("Open a stencil");

// i18n: The title of a file dialog of the system.
pub const INSERT_PICTURE: &str = n_!("Insert a picture");

// i18n: The title of a file dialog of the system.
pub const ADD_DICTIONARY: &str = n_!("Add a dictionary");

// i18n: The title of a file dialog of the system.
pub const LINK_TO_FILE: &str = n_!("Link to File");

// i18n: The title of a file dialog of the system.
pub const EMPLOYEE_DATA: &str = n_!("Import employee data");

// i18n: The title of a file dialog of the system.
pub const CHOOSE_WORKBOOK: &str = n_!("Choose a workbook");

// i18n: The title of a file dialog of the system.
pub const CHOOSE_TEXT_FILE: &str = n_!("Choose a text file");

// i18n: The title of a file dialog of the system.
pub const CHOOSE_IMPORT: &str = n_!("Choose the file to import");

// i18n: The title of a file dialog of the system.
pub const SAVE_DRAWING: &str = n_!("Save the drawing");

// i18n: The title of a file dialog of the system.
pub const EXPORT_RESULTS: &str = n_!("Export the simulation results");

// i18n: The title of a file dialog of the system.
pub const EXPORT: &str = n_!("Export");

// i18n: The title of a file dialog of the system.
pub const SAVE_REPORT: &str = n_!("Save report as");

// i18n: The title of a file dialog of the system.
pub const EXPORT_PEOPLE: &str = n_!("Export organization data");

// i18n: The title of a file dialog of the system.
pub const PICTURE_FOLDER: &str = n_!("Choose the folder of pictures");

// i18n: The title of a file dialog of the system.
pub const PRINT_PDF: &str = n_!("Save what would be printed as a PDF");

// i18n: The name of a kind of file in the list of a file dialog. The extensions in brackets stay as they are.
pub const ALL_FILES: &str = n_!("All files");

// i18n: The name of a kind of file in the list of a file dialog. The extensions in brackets stay as they are.
pub const STENCILS: &str = n_!("Stencils");

// i18n: The name of a kind of file in the list of a file dialog. The extensions in brackets stay as they are.
pub const PICTURES: &str = n_!("Pictures");

// i18n: The name of a kind of file in the list of a file dialog. The extensions in brackets stay as they are.
pub const DICTIONARIES: &str = n_!("Dictionaries");

// i18n: The name of a kind of file in the list of a file dialog. The extensions in brackets stay as they are.
pub const EMPLOYEE_TABLES: &str = n_!("Employee tables");

// i18n: The name of a kind of file in the list of a file dialog. The extensions in brackets stay as they are.
pub const WORKBOOKS: &str = n_!("Excel workbooks (.xlsx, .xlsm)");

// i18n: The name of a kind of file in the list of a file dialog. The extensions in brackets stay as they are.
pub const TEXT_FILES: &str = n_!("Text files (.csv, .tsv, .txt)");

// i18n: The name of a kind of file in the list of a file dialog. The extensions in brackets stay as they are.
pub const WORKBOOKS_AND_TEXT: &str = n_!("Workbooks and text files");

// i18n: The name of a kind of file in the list of a file dialog. The extensions in brackets stay as they are.
pub const CSV_FILE: &str = n_!("CSV file (.csv)");

// i18n: The name of a kind of file in the list of a file dialog. The extensions in brackets stay as they are.
pub const WORD_DOCUMENT: &str = n_!("Word document (.docx)");

// i18n: The name of a kind of file in the list of a file dialog. The extensions in brackets stay as they are.
pub const PDF_DOCUMENT: &str = n_!("PDF document (.pdf)");

/// `words`, one of the constants above, in the window's language.
pub fn dialog_words(words: &'static str) -> String {
    text(words).to_owned()
}
