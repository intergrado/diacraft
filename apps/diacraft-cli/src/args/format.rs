//! The file formats `export` writes, by the extension of `--out`.

use diacraft_engine::file::ExcalidrawExport;
use diacraft_engine::mermaidfile;

use super::BpmnOptions;

/// The file formats `export` writes, by the extension of `--out`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpg,
    Gif,
    Tiff,
    Bmp,
    Emf,
    Wmf,
    Svg,
    Pdf,
    /// A presentation: a slide for each page of the drawing, or for the one `--page` names.
    Pptx,
    /// A web page: every page of the drawing (or the one `--page` names) as inline SVG in one file. `convert` does not write it.
    Html,
    /// One page as an Excalidraw scene, alone or inside its picture.
    Excalidraw(ExcalidrawExport),
    /// A BPMN process model: every page that holds a BPMN shape, or the one `--page` names, with the choices of the export. `convert` writes it as a drawing type.
    Bpmn(BpmnOptions),
    /// One page as a Mermaid flowchart, a text.
    Mermaid,
}

impl Format {
    /// The format an output path's extension names, in any case; `None` for any other.
    pub fn of(path: &str) -> Option<Format> {
        if let Some(scene) = ExcalidrawExport::of_path(std::path::Path::new(path)) {
            return Some(Format::Excalidraw(scene));
        }
        if mermaidfile::is_named(path) {
            return Some(Format::Mermaid);
        }
        let path = std::path::Path::new(path);
        let extension = path.extension()?.to_str()?;
        let stem = path.file_stem()?.to_string_lossy().to_ascii_lowercase();
        match extension.to_ascii_lowercase().as_str() {
            "png" => Some(Format::Png),
            "jpg" | "jpeg" | "jpe" | "jfif" => Some(Format::Jpg),
            "gif" => Some(Format::Gif),
            "tif" | "tiff" => Some(Format::Tiff),
            "bmp" => Some(Format::Bmp),
            // A compressed name is the plain picture in one gzip stream, which the engine writes. A diagram inside a picture has no compressed form.
            "emf" | "emz" => Some(Format::Emf),
            "wmf" | "wmz" => Some(Format::Wmf),
            "svg" => Some(Format::Svg),
            "svgz" if ![".drawio", ".excalidraw"].iter().any(|end| stem.ends_with(end)) => Some(Format::Svg),
            "pdf" => Some(Format::Pdf),
            "html" | "htm" => Some(Format::Html),
            "pptx" => Some(Format::Pptx),
            "bpmn" => Some(Format::Bpmn(BpmnOptions::default())),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Format::Png => "png",
            Format::Jpg => "jpg",
            Format::Gif => "gif",
            Format::Tiff => "tiff",
            Format::Bmp => "bmp",
            Format::Emf => "emf",
            Format::Wmf => "wmf",
            Format::Svg => "svg",
            Format::Pdf => "pdf",
            Format::Html => "html",
            Format::Pptx => "pptx",
            Format::Excalidraw(scene) => scene.extension(),
            Format::Bpmn(_) => "bpmn",
            Format::Mermaid => "mermaid",
        }
    }
}
