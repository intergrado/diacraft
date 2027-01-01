//! The extensions the file choosers offer, for the desktop's dialogs and the browser's: what Open lists, in its groups and its order, and what the stencil, picture, employee table, data and dictionary choosers list.

use diacraft_i18n::n_;

/// The extensions of DiaCraft's own files: a drawing, a template and a stencil. The Open dialog lists them first, as "DiaCraft drawings".
pub const DIACRAFT_EXTENSIONS: [&str; 3] = ["diacraft", "diacraft-template", "diacraft-stencil"];

/// The extensions of the other formats `file.open` takes: VSDX drawings, stencils and templates, with and without macros, and OpenDocument drawings (`.odg`:
/// opened and saved as they are, and not yet the type a new drawing is saved as; `.fodg`: a flat drawing, one XML document, which Save writes
/// back as a flat file, and which Save As does not offer).
pub const OTHER_EXTENSIONS: [&str; 9] = ["vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm", "odg", "otg", "fodg"];

/// The extensions of a draw.io diagram: `.drawio` and `.dio` only. `file.open` reads a diagram by its bytes whatever it is called, a `.xml`
/// that draw.io's export writes among them, so no chooser lists that name (it would list every XML file there is), and "All files" shows it.
pub const DRAWIO_EXTENSIONS: [&str; 2] = ["drawio", "dio"];

/// The extensions of an SVG: File, Open of one starts a new drawing holding one picture.
pub const SVG_EXTENSIONS: [&str; 2] = ["svg", "svgz"];

/// The extensions of DOT graphs.
pub const DOT_EXTENSIONS: [&str; 2] = ["dot", "gv"];

/// The extension of GraphML graphs.
pub const GRAPHML_EXTENSIONS: [&str; 1] = ["graphml"];

/// The extension of BPMN process models.
pub const BPMN_EXTENSIONS: [&str; 1] = ["bpmn"];

/// The extension of XPDL process models. The other name some programs give one, `.xml`, is not listed: it would list every XML file there is.
pub const XPDL_EXTENSIONS: [&str; 1] = ["xpdl"];

/// The extensions of Mermaid diagrams.
pub const MERMAID_EXTENSIONS: [&str; 2] = ["mmd", "mermaid"];

/// Scenes, saved clipboard data and pictures with scenes. SVG has its own group.
pub const SCENE_EXTENSIONS: [&str; 3] = ["excalidraw", "json", "png"];

/// The legacy XML drawing format's drawing, which opens as a new drawing.
pub const LEGACY_DRAWING_EXTENSIONS: [&str; 1] = ["vdx"];

/// Its stencil, which opens as a new stencil.
pub const LEGACY_STENCIL_EXTENSIONS: [&str; 1] = ["vsx"];

/// Its template, which opens as a new drawing.
pub const LEGACY_TEMPLATE_EXTENSIONS: [&str; 1] = ["vtx"];

/// The extensions of the stencil files `stencil.open` takes.
pub const STENCIL_EXTENSIONS: [&str; 3] = ["diacraft-stencil", "vssx", "vssm"];

/// The extensions of the pictures `insert.picture` takes: PNG, JPEG, GIF, BMP, TIFF, EMF, WMF, EMZ, WMZ, SVG and SVGZ. The engine tells a picture by its bytes and not by its name, so the list is the usual names.
pub const PICTURE_EXTENSIONS: [&str; 13] = ["png", "jpg", "jpeg", "gif", "bmp", "tif", "tiff", "emf", "wmf", "emz", "wmz", "svg", "svgz"];

/// The extensions of an employee table the Organization Chart wizard reads, in the order its chooser lists them.
pub const EMPLOYEE_TABLE_EXTENSIONS: [&str; 4] = ["csv", "tsv", "txt", "xlsx"];

/// The extensions of a workbook a data set is read from, in the order its chooser lists them.
pub const DATA_WORKBOOK_EXTENSIONS: [&str; 2] = ["xlsx", "xlsm"];

/// The extensions of a text file a data set is read from, in the order its chooser lists them.
pub const DATA_TEXT_EXTENSIONS: [&str; 3] = ["csv", "tsv", "txt"];

/// The extensions of a workbook or text file a data set is read from, in the order Quick Import lists them.
pub const DATA_FILE_EXTENSIONS: [&str; 5] = ["xlsx", "xlsm", "csv", "tsv", "txt"];

/// The extensions of a Hunspell dictionary pair or archive that the desktop dialog lists, in its order.
pub const DICTIONARY_EXTENSIONS_DESKTOP: [&str; 4] = ["aff", "dic", "zip", "oxt"];

/// The extensions of a Hunspell dictionary pair or archive that the browser chooser lists, in its order.
pub const DICTIONARY_EXTENSIONS_WEB: [&str; 4] = ["dic", "aff", "zip", "oxt"];

/// The labelled groups of the types Open lists, in the order it lists them, the first the one it selects: DiaCraft's own files, then the VSDX and OpenDocument formats
/// (named by the product of the VSDX types, as the Save dialog's labels are), then draw.io diagrams, then SVG, which opens as a new drawing holding one picture,
/// then scene JSON, then DOT graphs, then GraphML graphs, then BPMN process models, then XPDL process models, then Mermaid diagrams, then the three types of the legacy XML
/// drawing format under their own labels. The desktop's dialog adds "All files" after them; the browser's chooser lists their extensions in this order.
pub const OPEN_GROUPS: [(&str, &[&str]); 13] = [
    (n_!("DiaCraft drawings"), &DIACRAFT_EXTENSIONS),
    ("Visio and OpenDocument drawings, stencils and templates", &OTHER_EXTENSIONS),
    ("draw.io diagrams (*.drawio, *.dio)", &DRAWIO_EXTENSIONS),
    (n_!("SVG drawings (*.svg, *.svgz)"), &SVG_EXTENSIONS),
    (n_!("Excalidraw scenes (*.excalidraw, *.json, *.png)"), &SCENE_EXTENSIONS),
    (n_!("DOT graphs (*.dot, *.gv)"), &DOT_EXTENSIONS),
    (n_!("GraphML graphs (*.graphml)"), &GRAPHML_EXTENSIONS),
    (n_!("BPMN process models (*.bpmn)"), &BPMN_EXTENSIONS),
    (n_!("XPDL process models (*.xpdl)"), &XPDL_EXTENSIONS),
    (n_!("Mermaid diagrams (*.mmd, *.mermaid)"), &MERMAID_EXTENSIONS),
    ("Visio 2003-2010 XML Drawing (.vdx)", &LEGACY_DRAWING_EXTENSIONS),
    ("Visio 2003-2010 XML Stencil (.vsx)", &LEGACY_STENCIL_EXTENSIONS),
    ("Visio 2003-2010 XML Template (.vtx)", &LEGACY_TEMPLATE_EXTENSIONS),
];

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/kinds/tests.rs"]
mod tests;
