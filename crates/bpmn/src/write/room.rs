//! The room for what a file holds beside what DiaCraft writes of itself: the settings and details of other programs.

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::{El, Node};

use super::model::Text;
use super::part::Place;

/// What a file holds beside what DiaCraft writes of itself. Names of elements and attributes are XML names, and every prefix they have is declared.
#[derive(Debug, Default)]
pub(super) struct Room {
    /// Further namespaces of the root, each as its prefix and its name.
    pub(super) declarations: Vec<(String, String)>,
    /// What an element says besides.
    pub(super) further: HashMap<Place, Further>,
    /// The kept roles that say a name of a row, by the element that the writer would make for it. They stand there in its place.
    pub(super) roles: HashMap<Place, Vec<El>>,
    /// The definitions of events that the writer does not write: a kept reference to a definition at the root says each.
    pub(super) triggers: HashSet<Place>,
    pub(super) ports: Ports,
}

/// What becomes of the inputs and the outputs that the writer makes for the data associations that end on them.
#[derive(Clone, Debug, Default)]
pub(super) struct Ports {
    /// Those that it does not write: something kept has them, or the association names something kept.
    pub(super) unwritten: HashSet<Place>,
    /// The ids of those that something kept has from an earlier file.
    pub(super) earlier: HashMap<Place, Text>,
}

/// What an element says besides.
#[derive(Debug, Default)]
pub(super) struct Further {
    /// Attributes, after the writer's own.
    pub(super) attributes: Vec<(String, String)>,
    /// What its extension holds after DiaCraft's own: elements, and the comments beside them.
    pub(super) extension: Vec<Node>,
    /// Children, each of which stands among the writer's own by the order of the schema.
    pub(super) children: Vec<El>,
}
