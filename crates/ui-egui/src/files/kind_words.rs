//! The words a person reads for the types of file the choosers and the name card offer. The names of programs and the extensions stay as they are, and the other words
//! are looked up in the language of the window. The labels of the tables (`save_kinds.rs`, `kinds.rs`) are the English ones.

pub mod dialog_words;

use diacraft_i18n::{filled, text, tl};

/// The words of the type of file `label` names, whose extension is `extension`.
pub fn kind_words(label: &'static str, extension: &str) -> String {
    let form = match extension {
        // i18n: {app}: the name of a program, which stays as it is.
        "vsdx" => tl!("{app} Drawing (.vsdx)"),
        "vsdm" => tl!("{app} Macro-Enabled Drawing (.vsdm)"),
        "vssx" => tl!("{app} Stencil (.vssx)"),
        "vssm" => tl!("{app} Macro-Enabled Stencil (.vssm)"),
        "vstx" => tl!("{app} Template (.vstx)"),
        "vstm" => tl!("{app} Macro-Enabled Template (.vstm)"),
        "drawio" => tl!("{app} diagram (.drawio)"),
        "drawio.svg" => tl!("{app} SVG (.drawio.svg)"),
        "drawio.png" => tl!("{app} PNG (.drawio.png)"),
        "excalidraw" => return tl!("Excalidraw scene (.excalidraw)").to_owned(),
        "excalidraw.png" => return tl!("Excalidraw picture with scene (PNG)").to_owned(),
        "excalidraw.svg" => return tl!("Excalidraw picture with scene (SVG)").to_owned(),
        _ => return text(label).to_owned(),
    };
    filled(form, &[("app", first_word(label))])
}

/// The words of a group of types that the Open dialog lists, `label` being the group's English name and `extensions` the types in it.
pub fn group_words(label: &'static str, extensions: &[&str]) -> String {
    let form = match extensions.first().copied().unwrap_or_default() {
        // i18n: {app}: the name of a program, which stays as it is.
        "vsdx" => tl!("{app} and OpenDocument drawings, stencils and templates"),
        "drawio" => tl!("{app} diagrams (*.drawio, *.dio)"),
        "vdx" => tl!("{app} 2003-2010 XML Drawing (.vdx)"),
        "vsx" => tl!("{app} 2003-2010 XML Stencil (.vsx)"),
        "vtx" => tl!("{app} 2003-2010 XML Template (.vtx)"),
        _ => return text(label).to_owned(),
    };
    filled(form, &[("app", first_word(label))])
}

fn first_word(label: &str) -> &str {
    label.split(' ').next().unwrap_or_default()
}
