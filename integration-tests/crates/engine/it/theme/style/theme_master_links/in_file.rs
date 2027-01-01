//! What the VSDX application reads for an instance in a file DiaCraft saved, from its own cells, its master's and its styles.

use std::collections::BTreeMap;

use diacraft_opc::{Limits, Package};

use crate::stencil::model::master_line_cells::{LINKS, LOOK, PAGE_PART, attr, master_shape, part, shape_in, styles};

/// Where the VSDX application finds `cell` for an instance, by what its check showed: the instance's own cell; else, when the instance links a style of its own for the cell's family
/// (`link`), that style's chain; else the master's shape's own cell; else the chain of the style the master's shape links. → where, and the cell's start tag (`None` past them all).
fn found_in_file(
    (tag, own): (&str, &BTreeMap<String, String>),
    (mtag, mine): (&str, &BTreeMap<String, String>),
    styles: &crate::stencil::model::master_line_cells::Styles,
    (cell, link): (&str, &str),
) -> (String, Option<String>) {
    let chain = |mut id: String| -> (String, Option<String>) {
        for _ in 0..16 {
            let Some((stag, cells)) = styles.get(&id) else { break };
            if let Some(c) = cells.get(cell) {
                return (format!("style {id}"), Some(c.clone()));
            }
            match attr(stag, link) {
                Some(next) if next != id => id = next.to_owned(),
                _ => break,
            }
        }
        ("nowhere".to_owned(), None)
    };
    if let Some(c) = own.get(cell) {
        return ("its own cell".to_owned(), Some(c.clone()));
    }
    if let Some(style) = attr(tag, link) {
        return chain(style.to_owned());
    }
    if let Some(c) = mine.get(cell) {
        return ("the master's cell".to_owned(), Some(c.clone()));
    }
    match attr(mtag, link) {
        Some(style) => chain(style.to_owned()),
        None => chain("0".to_owned()),
    }
}

/// Asserts that every instance of the file at `path` takes the theme through its master as the VSDX application reads it: no link of its own, its master's shape linked to the `Theme`
/// style for the three families, the master's line ends, pattern and fill read from the master, and the line colour read from the `Theme` style's `THEMEVAL()`.
#[track_caller]
pub(super) fn assert_themed_through_masters(path: &str, instances: &[(&'static str, u32, u32)]) {
    let pkg = Package::read(&std::fs::read(path).unwrap(), &Limits::default()).unwrap();
    let page = part(&pkg, PAGE_PART);
    let styles = styles(&pkg);
    let theme =
        styles.iter().find(|(_, (tag, _))| attr(tag, "NameU") == Some("Theme")).map(|(id, _)| id.clone()).expect("the file has a Theme style");
    let mut wrong = Vec::new();
    for &(name, id, master) in instances {
        let (tag, own) = shape_in(&page, id).unwrap_or_else(|| panic!("{name}: no shape {id} in the page"));
        assert_eq!(attr(&tag, "Master"), Some(master.to_string().as_str()), "{name}: {tag}");
        let (mtag, mine) = master_shape(&pkg, master);
        for link in LINKS {
            if let Some(n) = attr(&tag, link) {
                wrong.push(format!("{name}: the instance links style {n} for {link} of its own"));
            }
            if attr(&mtag, link) != Some(theme.as_str()) {
                wrong.push(format!("{name}: the master's shape links {:?} for {link}, not the Theme style {theme}", attr(&mtag, link)));
            }
        }
        for (cell, link) in LOOK {
            let Some(want) = mine.get(cell).and_then(|c| attr(c, "V")) else { continue };
            // The drop rule: No Fill of the instance's own over a master that holds another fill (`master_line_cells::OWN_NO_FILL`).
            if crate::stencil::model::master_line_cells::own_no_fill_over_the_masters(
                name,
                cell,
                own.get(cell).and_then(|c| attr(c, "V")),
                Some(want),
            ) {
                continue;
            }
            let (from, got) = found_in_file((&tag, &own), (&mtag, &mine), &styles, (cell, link));
            if got.as_deref().and_then(|c| attr(c, "V")) != Some(want) {
                wrong.push(format!("{name}: {cell} is {want} on the master, and the application reads {got:?} from {from}"));
            }
        }
        if !mine.contains_key("LineColor") {
            let (from, got) = found_in_file((&tag, &own), (&mtag, &mine), &styles, ("LineColor", "LineStyle"));
            let themed = got.as_deref().is_some_and(|c| attr(c, "F") == Some("THEMEVAL()") && attr(c, "V") == Some("Themed"));
            if from != format!("style {theme}") || !themed {
                wrong.push(format!("{name}: the line colour is read from {from}: {got:?}, not the Theme style's THEMEVAL()"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} problems in {path}:\n{}", wrong.len(), wrong.join("\n"));
}
