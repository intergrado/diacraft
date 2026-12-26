//! A flowchart as it was read: plain values, in the order the text makes them.

use std::sync::Arc;

use crate::arrow::{Mark, Stroke};
use crate::header::Direction;
use crate::notes::Notes;
use crate::outline::Outline;
use crate::style::Style;

/// A flowchart.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Flowchart {
    pub direction: Direction,
    /// In the order the text mentions them.
    pub nodes: Vec<Node>,
    /// In the order the text makes them.
    pub links: Vec<Link>,
    /// The styles that nodes and links name by their place here: each class, and each style a statement gives one of them alone.
    pub styles: Vec<Style>,
    /// The accessible title and description, `None` where the text gives none.
    pub title: Option<String>,
    pub description: Option<String>,
    pub notes: Notes,
}

/// A node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    pub id: String,
    pub outline: Outline,
    /// The lines of its label, with an LF between two. Empty for a node with none.
    pub label: String,
    /// The places of its styles in [`Flowchart::styles`]. A value of a later one wins.
    pub styles: Vec<usize>,
    /// The short name of its shape, where the drawing only stands in for the shape or draws it with geometry of its own.
    pub kept: Option<String>,
}

/// A link from one node to another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// The places of its nodes in [`Flowchart::nodes`].
    pub from: usize,
    pub to: usize,
    pub stroke: Stroke,
    pub begin: Option<Mark>,
    pub end: Option<Mark>,
    /// As [`Node::label`]. The links that one statement makes share theirs.
    pub label: Arc<str>,
    /// As [`Node::styles`].
    pub styles: Vec<usize>,
}
