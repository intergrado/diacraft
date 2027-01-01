//! Node statements: the nodes of a chain, with their brackets, classes and metadata.

use super::Parser;
use crate::draft::{Attachment, DraftNode};
use crate::error::Refusal;
use crate::label::Written;
use crate::limits::{MAX_ATTACHMENTS, MAX_NODES};
use crate::metadata::{self, Pair};
use crate::notes::class;
use crate::outline::{self, Outline};

/// What is said of an `end` where a node should be.
pub(super) const END_IS_NO_ID: &str = "end closes a subgraph and cannot be a node: write End";

impl<'a> Parser<'a> {
    /// Nodes, and the links between them: `A & B --> C --> D`.
    pub(super) fn chain(&mut self) -> Result<(), Refusal> {
        if self.link_options()? {
            return Ok(());
        }
        let mut from = self.nodes("a node or another statement is expected")?;
        while let Some(link) = self.link()? {
            let to = self.nodes("a node is expected after the link")?;
            self.join(&from, &to, &link)?;
            from = to;
        }
        Ok(())
    }

    /// `id@{ ... }` for a link that has the id. `false` where anything else stands.
    fn link_options(&mut self) -> Result<bool, Refusal> {
        let mut after = self.cursor;
        let id = after.take(crate::ident::start(after.rest()).len());
        after.skip_blanks();
        if !self.draft.link_ids.contains_key(id) || !after.eat("@{") {
            return Ok(false);
        }
        for (key, _) in metadata::read(&mut after)? {
            let is_option = ["animate", "animation", "curve", "step"].contains(&key);
            self.draft.notes.add(if is_option { class::EDGE_OPTION_IGNORED } else { class::METADATA_IGNORED }, key);
        }
        self.cursor = after;
        Ok(true)
    }

    /// One node, or several with an `&` between two of them. → their places.
    fn nodes(&mut self, wanted: &str) -> Result<Vec<usize>, Refusal> {
        let mut all = vec![self.node(wanted)?];
        loop {
            let mut after = self.cursor;
            after.skip_blanks();
            let is_list = after.at > self.cursor.at && after.eat("&") && after.peek().is_some_and(char::is_whitespace);
            if !is_list {
                return Ok(all);
            }
            after.skip_blanks();
            self.cursor = after;
            all.push(self.node("a node is expected after &")?);
        }
    }

    /// A node: its id, then its brackets, its classes and its metadata.
    fn node(&mut self, wanted: &str) -> Result<usize, Refusal> {
        let at = self.cursor.at;
        let id = self.id(wanted)?;
        if id == "end" {
            return Err(Refusal::syntax(at, END_IS_NO_ID));
        }
        // An `&` with white space before and after it parts two nodes, and is the id of none.
        let before = self.cursor.between(0, at).chars().next_back();
        if id == "&" && before.is_none_or(char::is_whitespace) && self.cursor.peek().is_none_or(char::is_whitespace) {
            return Err(Refusal::syntax(at, wanted));
        }
        let place = self.mention(id, at)?;
        if let Some((asked, label)) = outline::bracketed(&mut self.cursor, &mut self.draft.notes)?
            && let Some(node) = self.draft.nodes.get_mut(place)
        {
            node.outline = asked.outline;
            node.stands_for = asked.stands_for.map(str::to_owned);
            node.kept = asked.kept;
            node.label = Some(label);
        }
        loop {
            if self.cursor.eat(":::") {
                let class = self.id("the name of a class is expected after :::")?;
                self.attach(id, class)?;
                continue;
            }
            let mut after = self.cursor;
            after.skip_blanks();
            if !after.eat("@{") {
                break;
            }
            let pairs = metadata::read(&mut after)?;
            self.cursor = after;
            self.describe(place, pairs);
        }
        match self.cursor.peek() {
            Some(':' | ',') => self.refuse("a colon or a comma after an id is not read"),
            _ => Ok(place),
        }
    }

    /// The place of the node called `id`, which is made the first time it is named.
    pub(super) fn mention(&mut self, id: &'a str, at: usize) -> Result<usize, Refusal> {
        if let Some(place) = self.draft.by_id.get(id) {
            return Ok(*place);
        }
        let place = self.draft.nodes.len();
        if place >= MAX_NODES {
            return Err(Refusal::too_large(at, format!("it has more than {MAX_NODES} nodes")));
        }
        self.draft.by_id.insert(id, place);
        self.draft.nodes.push(DraftNode { id, ..DraftNode::default() });
        Ok(place)
    }

    /// Gives the class `class` to what `to` names.
    pub(super) fn attach(&mut self, to: &'a str, class: &'a str) -> Result<(), Refusal> {
        if self.draft.attachments.len() >= MAX_ATTACHMENTS {
            return Err(Refusal::too_large(self.cursor.at, format!("it gives nodes and links a class more than {MAX_ATTACHMENTS} times")));
        }
        self.draft.attachments.push(Attachment { to, class });
        Ok(())
    }

    /// Takes the metadata `pairs` of the node at `place`.
    fn describe(&mut self, place: usize, pairs: Vec<Pair<'a>>) {
        let Some(node) = self.draft.nodes.get_mut(place) else { return };
        for (key, value) in pairs {
            match key {
                "shape" => {
                    let asked = outline::named(&value);
                    node.outline = asked.outline;
                    node.stands_for = asked.stands_for.map(str::to_owned);
                    node.kept = asked.kept;
                }
                "label" => node.label = Some(Written::unquoted(value)).filter(|label| !label.is_empty()),
                "icon" | "img" => node.has_external = true,
                _ => self.draft.notes.add(class::METADATA_IGNORED, key),
            }
        }
        if node.has_external {
            node.outline = Outline::Process;
            node.stands_for = None;
            node.kept = None;
        }
    }
}
