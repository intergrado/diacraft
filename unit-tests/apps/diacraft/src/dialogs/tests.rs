use diacraft_ui_egui::kinds::OTHER_EXTENSIONS;

use super::*;

/// Whether the params doc of a command names the type `.extension` as a whole word (`.diacraft` is not found in `.diacraft-stencil`, and `.vss` in `.vssx`).
fn names(doc: &str, extension: &str) -> bool {
    let needle = format!(".{extension}");
    doc.match_indices(&needle).any(|(at, _)| !doc[at + needle.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-'))
}

#[test]
fn the_filter_names_exactly_the_extensions_file_open_takes() {
    // The engine's command lists them in its parameter doc; a change in one must be a change in both.
    let command = diacraft_engine::find_command("file.open").map(|c| c.params).unwrap_or_default();
    let filters = open_filters();
    let listed: Vec<&str> = filters.iter().flat_map(|(_, extensions)| extensions.iter().copied()).filter(|e| *e != "*").collect();
    for extension in &listed {
        assert!(names(command, extension), ".{extension} is not in the engine's doc of file.open: {command}");
    }
    // The two types of a draw.io diagram are listed and the engine's doc names them; `.xml`, which `file.open` reads by its bytes, is not listed.
    for extension in ["drawio", "dio"] {
        assert!(listed.contains(&extension), ".{extension} is in the Open dialog");
    }
    assert!(!listed.contains(&"xml"), "the dialog lists only .drawio and .dio of the draw.io types");
    assert!(command.contains("a .xml among them"), "the engine's doc says a .xml opens by its bytes: {command}");
    assert!(OTHER_EXTENSIONS.contains(&"odg"), "the Open filter accepts an .odg");
    assert!(OTHER_EXTENSIONS.contains(&"otg"), "and an .otg, the drawing template: the engine opens it, and the dialog must list it");
    assert!(OTHER_EXTENSIONS.contains(&"fodg"), "and a flat .fodg, which the engine opens by what the file is");
}

/// The Open dialog lists "DiaCraft drawings" first (the filter it selects), with the three types of DiaCraft's own format, then the formats as they were,
/// then draw.io diagrams, then every file; and between them the filters hold every type `file.open` takes, none twice.
#[test]
fn the_open_filter_lists_diacraft_drawings_first() {
    let filters = open_filters();
    assert_eq!(
        filters.len(),
        14,
        "DiaCraft's own, the other formats, draw.io diagrams, SVG, scene JSON drawings, DOT graphs, GraphML graphs, BPMN process models, XPDL process models, Mermaid diagrams, the three legacy XML types, and every file"
    );
    assert_eq!(filters[0], ("DiaCraft drawings", &["diacraft", "diacraft-template", "diacraft-stencil"][..]));
    assert_eq!(
        filters[1].1,
        ["vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm", "odg", "otg", "fodg"],
        "the formats as today, and the OpenDocument template"
    );
    // The filter names the VSDX types by their product, as the Save dialog's labels do.
    assert_eq!(filters[1].0, "Visio and OpenDocument drawings, stencils and templates");
    // The label and its two types, between the other formats and "All files".
    assert_eq!(filters.get(2), Some(&("draw.io diagrams (*.drawio, *.dio)", &["drawio", "dio"][..])), "draw.io diagrams: those two types only");
    assert_eq!(filters.get(3), Some(&("SVG drawings (*.svg, *.svgz)", &["svg", "svgz"][..])), "SVG in a filter of its own");
    assert_eq!(filters.get(4), Some(&("Excalidraw scenes (*.excalidraw, *.json, *.png)", &["excalidraw", "json", "png"][..])));
    assert_eq!(filters.get(5), Some(&("DOT graphs (*.dot, *.gv)", &["dot", "gv"][..])), "DOT in a filter of its own");
    assert_eq!(filters.get(6), Some(&("GraphML graphs (*.graphml)", &["graphml"][..])), "GraphML in a filter of its own");
    assert_eq!(filters.get(7), Some(&("BPMN process models (*.bpmn)", &["bpmn"][..])), "BPMN in a filter of its own");
    assert_eq!(filters.get(8), Some(&("XPDL process models (*.xpdl)", &["xpdl"][..])), "XPDL in a filter of its own");
    assert_eq!(filters.get(9), Some(&("Mermaid diagrams (*.mmd, *.mermaid)", &["mmd", "mermaid"][..])), "Mermaid in a filter of its own");
    let legacy: Vec<(&str, &[&str])> = filters.iter().skip(10).take(3).copied().collect();
    for ((label, extensions), (kind, extension)) in legacy.into_iter().zip([("Drawing", "vdx"), ("Stencil", "vsx"), ("Template", "vtx")]) {
        assert!(label.ends_with(&format!(" 2003-2010 XML {kind} (.{extension})")), "{label}");
        assert_eq!(extensions, [extension]);
    }
    assert_eq!(filters.get(13), Some(&("All files", &["*"][..])), "and every file last");
    let mut listed: Vec<&str> = filters.iter().take(13).flat_map(|(_, extensions)| extensions.iter().copied()).collect();
    let count = listed.len();
    listed.sort_unstable();
    listed.dedup();
    assert_eq!(listed.len(), count, "no type is in two filters");
    assert_eq!(count, 29, "every extension the chooser names is unique");
}

/// The Open Stencil dialog takes DiaCraft's stencil beside the VSDX ones, and these are exactly the types `stencil.open` takes.
#[test]
fn the_stencil_filter_names_exactly_the_extensions_stencil_open_takes() {
    let command = diacraft_engine::find_command("stencil.open").map(|c| c.params).unwrap_or_default();
    for extension in STENCIL_EXTENSIONS {
        assert!(names(command, extension), ".{extension} is not in the engine's doc of stencil.open: {command}");
    }
    assert_eq!(STENCIL_EXTENSIONS[0], "diacraft-stencil", "DiaCraft's own first");
}

/// The Insert Pictures dialog lists the formats the engine takes, by their usual extensions, and the engine's own doc names each of them.
#[test]
fn the_picture_filter_names_the_formats_insert_picture_takes() {
    let command = diacraft_engine::find_command("insert.picture").map(|c| c.params).unwrap_or_default();
    for (format, extensions) in [
        ("PNG", &["png"][..]),
        ("JPEG", &["jpg", "jpeg"]),
        ("GIF", &["gif"]),
        ("BMP", &["bmp"]),
        ("TIFF", &["tif", "tiff"]),
        ("EMF", &["emf"]),
        ("WMF", &["wmf"]),
        ("EMZ", &["emz"]),
        ("WMZ", &["wmz"]),
        ("SVG", &["svg"]),
        ("SVGZ", &["svgz"]),
    ] {
        assert!(command.contains(format), "{format} is not in the engine's doc of insert.picture: {command}");
        assert!(extensions.iter().all(|e| PICTURE_EXTENSIONS.contains(e)), "{format}");
    }
    assert_eq!(PICTURE_EXTENSIONS.len(), 13);
}

/// The Export dialog is called "Export" and lists the diagram type after PNG, SVG and PDF; each of its extensions is one the engine's `file.export` takes.
#[test]
fn the_export_filters_list_the_diagram_after_the_pictures() {
    assert_eq!(EXPORT_TITLE, "Export");
    let extensions: Vec<&str> = EXPORT_FILTERS.iter().flat_map(|(_, e)| e.iter().copied()).collect();
    assert_eq!(
        extensions,
        [
            "png",
            "svg",
            "svgz",
            "jpg",
            "jpeg",
            "jpe",
            "jfif",
            "gif",
            "tif",
            "tiff",
            "bmp",
            "dib",
            "emf",
            "emz",
            "wmf",
            "wmz",
            "pdf",
            "html",
            "htm",
            "pptx",
            "drawio",
            "drawio.svg",
            "drawio.png",
            "bpmn",
            "excalidraw",
            "excalidraw.png",
            "excalidraw.svg",
            "mmd",
            "mermaid"
        ]
    );
    let labels = [
        "PNG image (.png)",
        "SVG drawing (.svg)",
        "Compressed SVG image (.svgz)",
        "JPG image (.jpg)",
        "GIF image (.gif)",
        "TIFF image (.tif)",
        "BMP image (.bmp)",
        "Enhanced Metafile (.emf)",
        "Compressed Enhanced Metafile (.emz)",
        "Windows Metafile (.wmf)",
        "Compressed Windows Metafile (.wmz)",
    ];
    assert_eq!(EXPORT_FILTERS.iter().take(11).map(|f| f.0).collect::<Vec<_>>(), labels, "the pictures first, in this order");
    assert_eq!(EXPORT_FILTERS.get(11).map(|f| f.0), Some("PDF document (.pdf)"));
    assert_eq!(EXPORT_FILTERS.get(12).map(|f| f.0), Some("Web page (.html)"));
    assert_eq!(EXPORT_FILTERS.get(13).map(|f| f.0), Some("Presentation (.pptx)"));
    assert_eq!(EXPORT_FILTERS.get(14).map(|f| f.0), Some("draw.io diagram (.drawio)")); // brand-ok: a test names the label to hold it
    assert_eq!(EXPORT_FILTERS.get(15).map(|f| f.0), Some("draw.io SVG (.drawio.svg)")); // brand-ok: a test names the label to hold it
    assert_eq!(EXPORT_FILTERS.get(16).map(|f| f.0), Some("draw.io PNG (.drawio.png)")); // brand-ok: a test names the label to hold it
    assert_eq!(EXPORT_FILTERS.get(17).map(|f| f.0), Some("BPMN process model (.bpmn)"));
    assert_eq!(EXPORT_FILTERS.last(), Some(&("Mermaid flowchart (.mmd)", &["mmd", "mermaid"][..])), "the flowchart after the scenes");
    let command = diacraft_engine::find_command("file.export").map(|c| c.params).unwrap_or_default();
    for extension in extensions {
        assert!(names(command, extension), ".{extension} is not in the engine's doc of file.export: {command}");
    }
}

/// The XDG portal's fallback replaces the last part of a name whose extension the chosen filter does not list: the filter of the kind the name starts as lists the picture's own too.
#[test]
fn the_filter_of_the_kind_an_images_name_starts_as_lists_the_pictures_extension() {
    assert_eq!(filter_extensions("flow.drawio.svg", "drawio.svg"), ["drawio.svg", "svg"]);
    assert_eq!(filter_extensions("FLOW.DRAWIO.PNG", "drawio.png"), ["drawio.png", "png"]);
    assert_eq!(filter_extensions("flow.drawio.svg", "drawio.png"), ["drawio.png"]);
    assert_eq!(filter_extensions("flow.diacraft", "drawio.svg"), ["drawio.svg"]);
    assert_eq!(filter_extensions("flow.diacraft", "diacraft"), ["diacraft"]);
    assert_eq!(filter_extensions("a.drawio", "drawio"), ["drawio"]);
}

/// The words check themselves: a type is found as a whole word only.
#[test]
fn a_type_is_found_as_a_whole_word_only() {
    assert!(names("opens .diacraft-stencil or .vssx", "vssx"));
    assert!(!names("opens .diacraft-stencil", "diacraft"), "`.diacraft` is not `.diacraft-stencil`");
    assert!(names("opens .diacraft, .vsdx", "diacraft"));
    assert!(!names("opens .vssx", "vss"));
    assert!(names("a drawing (.vsdx)", "vsdx"));
}

/// Windows gives a name the ending of the first filter, whatever ending the name has: the filter of the suggested ending stands first, and every filter is there still.
#[test]
fn the_filter_of_the_suggested_ending_is_first() {
    let endings: Vec<&str> = EXPORT_FILTERS.iter().flat_map(|(_, extensions)| extensions.iter().copied()).collect();
    for ending in endings {
        for name in [format!("Plan.{ending}"), format!("Plan.{}", ending.to_ascii_uppercase())] {
            let filters = export_filters(&name);
            assert!(filters[0].1.contains(&ending), "{name}: {filters:?}");
            assert_eq!(filters.len(), EXPORT_FILTERS.len(), "{name}");
        }
    }
    // A name of two endings takes the longer one, and a name of no ending keeps the list as it is.
    assert_eq!(export_filters("flow.drawio.svg")[0].1, ["drawio.svg"]);
    assert_eq!(export_filters("flow.excalidraw.png")[0].1, ["excalidraw.png"]);
    for name in ["Plan", "Plan.docx", ""] {
        assert_eq!(export_filters(name), EXPORT_FILTERS.to_vec(), "{name}");
    }
}

/// A process document asks with the kinds that the window names, and no other, a web page with both of its endings.
#[test]
fn the_filters_of_a_process_document_are_the_kinds_asked_for() {
    let kind = |label, extension| SaveKind { label, extension };
    assert_eq!(document_filters(&[kind("Web page (.html)", "html")]), [("Web page (.html)", vec!["html", "htm"])]);
    assert_eq!(document_filters(&[kind("PDF document (.pdf)", "pdf")]), [("PDF document (.pdf)", vec!["pdf"])]);
    assert_eq!(document_filters(&[kind("Word document (.docx)", "docx")]), [("Word document (.docx)", vec!["docx"])]);
}
