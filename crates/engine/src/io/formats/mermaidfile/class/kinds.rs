//! Which master of the class stencil a class is an instance of, and what its keyword line says.

use diacraft_mermaid::Class;

const CLASS: &str = "uml-class.class";
const INTERFACE: &str = "uml-class.interface";
const ENUMERATION: &str = "uml-class.enumeration";

/// The words the keyword lines of the Interface and Enumeration masters hold.
const INTERFACE_WORDS: &str = "\u{ab}Interface\u{bb}";
const ENUMERATION_WORDS: &str = "\u{ab}Enumeration\u{bb}";

/// What a class is made from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Kind {
    pub(super) master: &'static str,
    /// What the keyword line is written with, `None` where the master's own words stand or the line is hidden.
    pub(super) written: Option<String>,
    /// The words the keyword line shows, `None` where it is hidden.
    pub(super) shown: Option<String>,
}

impl Kind {
    /// The kind of `class`, by its annotations. A lollipop interface is an Interface.
    pub(super) fn of(class: &Class) -> Kind {
        let first = class.keywords.first().map(|word| word.to_ascii_lowercase());
        let master = if class.is_lollipop {
            INTERFACE
        } else {
            match first.as_deref() {
                Some("interface") => INTERFACE,
                Some("enumeration" | "enum") => ENUMERATION,
                _ => CLASS,
            }
        };
        let own = match master {
            INTERFACE => Some(INTERFACE_WORDS),
            ENUMERATION => Some(ENUMERATION_WORDS),
            _ => None,
        };
        // The master's own words stand for an annotation that names it alone.
        let is_own = own.is_some() && class.keywords.len() <= 1;
        let written = (!is_own && !class.keywords.is_empty()).then(|| format!("\u{ab}{}\u{bb}", class.keywords.join(", ")));
        let shown = written.clone().or_else(|| own.map(str::to_owned));
        Kind { master, written, shown }
    }

    /// Whether the class says it itself that the keyword line shows: the masters of the Interface and the Enumeration show theirs already.
    pub(super) fn shows_keyword_itself(&self) -> bool {
        self.master == CLASS && self.shown.is_some()
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/class/kinds/tests.rs"]
mod tests;
