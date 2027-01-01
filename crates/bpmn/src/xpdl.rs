//! The reader of XPDL, the Workflow Management Coalition's files of process models, in versions 1.0 to 2.2.
//!
//! It is a second front of the BPMN reader. A package is read into the lists that a BPMN model is read into, with its references followed here, since an id may be held by elements of two
//! kinds, and in version 1.0 by those of two processes. What follows from the lists is one for both.

mod artifacts;
mod details;
mod events;
mod finish;
mod flows;
mod front;
mod gateways;
mod given;
mod graphics;
mod ids;
mod lanes;
mod package;
mod part;
mod places;
mod pools;
mod references;
mod sets;
mod steps;
mod version;

use diacraft_container::xml::{El, ParseOptions, PullLimits, XmlLimits, XmlText};

use crate::bpsim::{is_simulation, tell_unread};
use crate::error::{Error, ErrorKind};
use crate::limits::{MAX_ATTRIBUTE_BYTES, MAX_XML_DEPTH};
use crate::model::Drawing;
use crate::names::{Names, Survey};
use crate::notes::{class, space_case};
use crate::resolve::Model;

use front::Front;
use part::Part;
use version::{FIRST, Version};

/// What the namespaces of the publisher's own schemas start with.
const PUBLISHER: &str = "http://www.wfmc.org/";

/// Most items of XML before the end of the root's start tag that [`is_package`] looks at.
const MAX_ROOT_ITEMS: usize = 4_096;

/// Reads a file. `allowance` is how many bytes the file and what is kept of it may hold together.
///
/// # Errors
/// A refusal in words: the file is no XML, holds a document type, is no XPDL package of a version that is read, or passes a limit.
pub fn read(bytes: &[u8], allowance: usize) -> Result<Drawing, Error> {
    let root = crate::tree(bytes, allowance)?;
    let mut names = Names::default();
    names.enter(&root);
    let space = names.binding(root.prefix()).unwrap_or_default();
    let version = version(&root, space)?;
    let own = [space, FIRST];
    let mut survey = Survey::of(own);
    survey.walk(&root)?;
    let package = Part::new(&root, own, &mut Names::default());
    let mut raw = Front::read(&package, version)?.into_raw()?;
    details::tell(&package, &mut raw.notes);
    let is_told = tell_unread(&root, &mut names, &mut raw.notes);
    for uri in survey.foreign.into_iter().filter(|uri| !is_told || !is_simulation(uri)) {
        raw.notes.add(class::EXTENSION_IGNORED, space_case(uri));
    }
    crate::drawn::pages(Model::resolve(raw))
}

/// Whether the root of the XML in `bytes` is the `Package` of a version that [`read`] reads, by its namespace: what tells a file with the name of any XML file from others.
///
/// A root in no namespace is no such package, though [`read`] reads one whose header names its version.
pub fn is_package(bytes: &[u8]) -> bool {
    let xml = XmlLimits { max_depth: MAX_XML_DEPTH, max_nodes: MAX_ROOT_ITEMS, max_attr_bytes: MAX_ATTRIBUTE_BYTES };
    let limits = PullLimits { xml, max_document_nodes: MAX_ROOT_ITEMS };
    let Ok(text) = XmlText::new_with(bytes, crate::XML) else { return false };
    let Ok((_, root)) = text.pull(&limits, ParseOptions::default()) else { return false };
    let mut names = Names::default();
    names.enter(&root);
    root.is("Package") && names.binding(root.prefix()).and_then(Version::of_namespace).is_some()
}

/// The version `root` is written in, whose namespace is `space`. A root in none has it from its header. The words of a refusal follow the name of the file and an "is".
fn version(root: &El, space: &str) -> Result<Version, Error> {
    if root.is("Package") {
        let known = if space.is_empty() {
            let named = root.child("PackageHeader").and_then(|header| header.child("XPDLVersion")).map(El::text);
            named.and_then(|named| Version::of_number(named.trim()))
        } else {
            Version::of_namespace(space)
        };
        if let Some(version) = known {
            return Ok(version);
        }
        if space.starts_with(PUBLISHER) {
            let shown: String = space.chars().flat_map(char::escape_debug).take(120).collect();
            return Err(Error::new(ErrorKind::NotAModel, format!("written in a version of XPDL that DiaCraft does not read: {shown}")));
        }
    }
    Err(Error::new(ErrorKind::NotAModel, "not an XPDL file: its root is not an XPDL Package element"))
}
