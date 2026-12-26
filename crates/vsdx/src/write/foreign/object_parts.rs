//! The embedded objects, controls and other held parts of a save into a file follow the drawing: the ones it let go are taken out of the package, and the ones an undo gave back are put in again.
//!
//! **Let go** ([`Plan::objects_gone`]). A part of the package that the file's drawing held and the drawing given to the save holds no more goes with its relationships, its type and every row that
//! led to it, and so does a picture that only it reached. The drawing given to a save lacks what a person deleted ([`crate::let_go()`]).
//!
//! **Given back** (`back.rs`). An object that a shape names, that the drawing holds and that the file lacks is written with its relationships and all that it leads to, and the page or master is
//! given its row. The row keeps the `Id` the shape names, and a row that a save gave that `Id` since gives way (`taken_ids.rs`). A part of a macro project is neither taken out nor given back here.

pub(in crate::write) mod back;
mod follow;
mod taken_ids;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Format, Part};
use diacraft_opc::name::{fold, rels_source, resolve};

use crate::let_go::macro_names;
use crate::ns::REMOVABLE_TARGETS;
use crate::write::from_model::picture_shown::shown as picture_shown;
use crate::write::trees::parts::RelsTree;
use crate::write::{Plan, R};

impl Plan<'_> {
    /// Takes out the held parts that the drawing let go, and the parts that the rows this save took out led to and that nothing reaches.
    pub(in crate::write) fn objects_gone(&mut self) -> R<()> {
        self.follow_taken_out()?;
        let (doc, base) = (self.doc, self.base);
        let now: HashSet<String> = doc.parts.iter().map(|p| fold(&p.name)).collect();
        let mut let_go: Vec<&Arc<Part>> = base.parts.iter().filter(|p| p.format == Format::Vsdx && !now.contains(&fold(&p.name))).collect();
        if !let_go.is_empty() {
            // The object of a frame the drawing holds is not let go, though the drawing holds its file under an `.odg`'s name.
            let held = self.held_frames().embeddings;
            let macros = macro_names(base);
            let_go.retain(|p| !held.contains(&fold(&p.name)) && !macros.contains(&fold(&p.name)));
        }
        let mut candidates = std::mem::take(&mut self.new_rows.loose);
        // What the parts led to is read from the drawing: a part that went with its page has no relationships in the file any more.
        let led_to = let_go
            .iter()
            .flat_map(|part| part.rels.iter())
            .filter(|row| !row.external && REMOVABLE_TARGETS.iter().any(|kind| row.kind.ends_with(kind)));
        candidates.extend(led_to.filter_map(|row| resolve(&row.source, &row.target)));
        let gone: Vec<String> = let_go.iter().filter(|p| self.alive(&p.name)).map(|p| p.name.to_string()).collect();
        if !gone.is_empty() {
            self.drop_rows_to(&gone.iter().map(|name| fold(name)).collect())?;
            self.remove_parts(&gone);
            self.edited = true;
        }
        if candidates.is_empty() {
            return Ok(());
        }
        let reached = self.all_targets()?;
        let shown = self.pictures_shown();
        let mut seen = HashSet::new();
        // A part the drawing holds or shows stays: the next save would look for it. One that only has the name of a picture shown, and holds another, is not that picture.
        let is_shown = |key: &str| {
            let held = self.bytes_of(key);
            shown.get(key).is_some_and(|media| held == Some(&media.bytes[..]) || held == Some(&picture_shown(doc, media).bytes[..]))
        };
        let unreached: Vec<String> = candidates
            .into_iter()
            .filter(|name| {
                let key = fold(name);
                !reached.contains(&key) && !self.keep.contains(&key) && !now.contains(&key) && !is_shown(&key) && seen.insert(key)
            })
            .collect();
        self.remove_parts(&unreached);
        Ok(())
    }

    /// Takes out every row of the package, from any part, that leads to one of the parts `keys` names (folded).
    fn drop_rows_to(&mut self, keys: &HashSet<String>) -> R<()> {
        let names = self.rels_parts();
        for rels in names {
            let Some(source) = rels_source(&rels).filter(|source| !keys.contains(&fold(source))) else { continue };
            let rows = match self.rels.get(&fold(&source)) {
                Some(tree) => tree.rows(),
                None => match self.bytes_of(&rels) {
                    Some(bytes) => RelsTree::parse(&rels, bytes)?.rows(),
                    None => continue,
                },
            };
            let ids: HashSet<&str> = rows
                .iter()
                .filter(|r| !r.external && resolve(&source, &r.target).is_some_and(|t| keys.contains(&fold(&t))))
                .map(|r| r.id.as_str())
                .collect();
            if !ids.is_empty() {
                self.rels_mut(&source)?.remove_ids(&ids);
            }
        }
        Ok(())
    }
}
