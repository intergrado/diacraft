//! The phases of an edit between its closure and its commit, as methods of [`Session`].

mod protection_watch;

use std::sync::Arc;

use diacraft_doc::Document;

use super::{Finish, Followed, Session, carried, check_label, held, saveable};
use crate::error::{Result, failed, shown};

impl Session {
    /// What follows the edit on its copy `next`, in the step of the edit: the data graphics that show a field a shape got, the connectors round a shape that landed on a route, the cells
    /// that read a name, the design pages, the walls, the joins of drain parts, the parts of a garden or of a panel and what stands on a timeline or in a Gantt chart. → what the rules of the
    /// graphics, of the parts and of the timelines said and made. A problem names the step `label`.
    pub(super) fn follow_in_step(&self, next: &mut Document, before: &Document, label: &str) -> Result<Followed> {
        // What a command that runs inside a group put on the page is the group's before anything follows it.
        crate::draw::inside::gather(next, before).map_err(|problem| problem.into_engine(label))?;
        // What the edit made is in the unit of its page, whichever builder made it.
        crate::draw::give_page_units(next, before).map_err(|problem| problem.into_engine(label))?;
        // A table takes no edit that its file could not take back, and is refused before anything else follows the edit.
        if !crate::test_support::follow::tables_open(self.follow_hook) {
            let tables = crate::draw::tables::follow(next, before).map_err(|refused| failed(label, refused.words()))?;
            for table in &tables {
                crate::draw::tables::reflow(next, before, table).map_err(|problem| problem.into_engine(label))?;
            }
        }
        // The data graphic of a shape that got a field one of its items shows, or lost one, is drawn again: first, so that what it draws is part of the edit to the rest.
        let drawn = crate::draw::data_graphic::follow_fields(next, before, &|page| self.id_floor(page));
        // What stands on a timeline, and the parts of a Gantt chart, go along with it, in the step of the edit: before what looks at where the shapes of the page are.
        let led = crate::schedule::follow::follow(next, before).map_err(|problem| problem.into_engine(label))?;
        // A shape the edit landed on a connector's route sends the connector round it, in the step of the edit and after any split the edit made.
        crate::draw::route_landed(next, before).map_err(|problem| problem.into_engine(label))?;
        // The cells that read masters and styles by a name the edit gave another reading are worked out in the step of the edit, before the groups are fitted to what
        // that moved.
        crate::draw::settle_part_names(next, before).map_err(|problem| problem.into_engine(label))?;
        // A design page takes the size and the scale of the largest page that uses it, in the step of the edit.
        crate::draw::decor::follow_pages(next, before).map_err(|problem| problem.into_engine(label))?;
        // A page with another drawing scale has its tables at another size on paper: they are laid out again, once the design pages have taken their scale.
        if !crate::test_support::follow::tables_open(self.follow_hook) {
            for table in crate::draw::tables::rescaled(next, before) {
                crate::draw::tables::reflow(next, before, &table).map_err(|problem| problem.into_engine(label))?;
            }
        }
        // The walls of a floor plan whose page the edit changed are drawn again, joined and opened where doors are, in the step of the edit.
        crate::draw::floorplan::follow(next, before).map_err(|problem| problem.into_engine(label))?;
        // A drain part moved by itself lets go of the one that holds it, and a join whose ends look another way is written again, in the step of the edit.
        crate::stencil::hooks::follow_fittings(next, before).map_err(|problem| problem.into_engine(label))?;
        // The marks of a flowchart with lanes whose lanes, phases, style or margin the edit changed follow it, in the step of the edit.
        crate::draw::container::swimlane::marks::swimlane_marks::follow(next, before);
        // The parts of a raised bed garden and of an electrical panel that the edit changed follow it, in the step of the edit.
        let parts = self.follow_parts(next, before).map_err(|problem| problem.into_engine(label))?;
        // So is what the rules above made for it.
        crate::draw::inside::gather(next, before).map_err(|problem| problem.into_engine(label))?;
        // A connection point that glue made goes in the step in which its last end leaves: last, after everything that lets an end go.
        crate::draw::conn_points::auto_point::leave(next, before);
        Ok(drawn.and(led).and(parts))
    }

    /// Shows in the copy `next` what the edit changed by its fields, its classifier lists and its groups, and keeps for the command's answer what the routing and the refit left.
    pub(super) fn fit_step(&mut self, step: &Finish<'_>, next: &mut Document) -> Result<()> {
        let (before, label) = (step.before, step.label);
        // A connector the edit made, glued, let go or moved with a shape, and one glued to a shape that went into or out of a container, is in the containers that hold both its shapes, in the step of
        // the edit.
        crate::draw::container::follow_flows(before, next).map_err(|problem| problem.into_engine(label))?;
        // The shapes a command made show the values of their fields at once, in its own step: before the lists are laid out and the groups fitted, which a longer text can
        // change. An edit that no command makes (a program that builds a drawing with `Session::edit`) is left as it wrote it.
        if self.depth > 0 {
            crate::draw::fields::follow_made(before, next, || self.field_env());
        }
        // The fields that read a cell the edit changed, of another shape too (the length of a line glued to a shape that moved), show what it is now, in the step of the edit:
        // before the lists are laid out and the groups fitted, which a longer text can change.
        crate::draw::fields::follow_edit(before, next);
        self.lay_tables_of_changed_fields(before, next, label)?;
        let shown = next.clone();
        // The other reference of each pair whose text the edit changed gets the same characters, in the step of the edit: after the fields of the edited one show what they read, and
        // before the groups are fitted to the text.
        let of_pairs = crate::draw::off_page::follow::follow(next, before).map_err(|problem| problem.into_engine(label))?;
        // The classifier lists whose own size or header, or whose items' heights, the edit changed are laid out in the step of the edit.
        crate::draw::container::follow_edit(before, next).map_err(|problem| problem.into_engine(label))?;
        // The groups a changed member is in are the box of their members again, in the step of the edit.
        // A group that cannot be fitted is left and said, whether or not the file holds it (the `.odg` writer writes a group whose frame is not the box of its
        // members as its members and says so in a note, so the edit is not refused for it).
        let refit = crate::draw::refit_groups(before, next).map_err(|problem| problem.into_engine(label))?;
        // No route is made past here: a page with Auto Size on takes in the connectors the command routed and then loses the sheets at its edges that the edit left empty, which
        // an undo group does once at its end. The design pages that use it follow.
        let grew = crate::draw::fit_routed(next);
        let shrank = self.group.is_none() && crate::draw::shrink_pages(next, before, &crate::draw::grown_so_far());
        if grew || shrank {
            crate::draw::decor::follow_pages(next, before).map_err(|problem| problem.into_engine(label))?;
        }
        // The fields of an org chart position's tree that read its data show what the edit gave it, in the step of the edit (provisional).
        crate::draw::relayout::org_group::refresh_fields_after_edit(before, next);
        // And the fields that read what the lists and the groups have just changed (a line glued to a group that is wider now).
        crate::draw::fields::follow_edit(&shown, next);
        self.lay_tables_of_changed_fields(&shown, next, label)?;
        // Where the links of a changed text stand is settled last, when no rule changes a text any more.
        crate::draw::links_follow::follow(before, next);
        // The settling of names, the design pages and walls that follow, and the fields can route connectors too: any they left are said in the command's answer, before the refit's.
        self.keep_left(step.routes.take_left());
        self.keep_left((refit.left, refit.unlisted));
        self.keep_follow_notes(step.routes.take_notes());
        self.keep_follow_notes(of_pairs);
        // The refit works cells out too, so the calls dropped are taken after it.
        self.setf_dropped = self.setf_dropped.saturating_add(step.setf.take());
        // A row of a file's list that glues nothing names shapes still: it goes with one of them, and when its end is glued.
        diacraft_doc::formula_glue::drop_stale(next, before);
        Ok(())
    }

    /// Lays out again the tables whose cells show other field texts in `next` than in `before`.
    fn lay_tables_of_changed_fields(&self, before: &Document, next: &mut Document, label: &str) -> Result<()> {
        if crate::test_support::follow::tables_open(self.follow_hook) {
            return Ok(());
        }
        let tables = crate::draw::tables::fields_changed(before, next);
        if tables.is_empty() {
            return Ok(());
        }
        crate::draw::tables::lay_by_words(next, &tables).map_err(|problem| problem.into_engine(label))
    }

    /// The clock and the file of the session, for the fields.
    pub(crate) fn field_env(&self) -> crate::draw::fields::Env {
        let file = self.source().and_then(|f| {
            let path = f.path();
            Some((path.file_name()?.to_str()?.to_owned(), path.parent()?.to_str()?.to_owned()))
        });
        crate::draw::fields::Env::new(self.local_now(), file)
    }

    /// The name of the step that makes `next`: what `name` chooses by what the edit and the steps after it made of the drawing, else `label`. Inside an undo group the group's name
    /// stands. A chosen name follows the rule for names, as `label` does.
    pub(super) fn step_name<'a, T>(
        &self,
        label: &'a str,
        next: &Document,
        value: &T,
        name: impl FnOnce(&Document, &T) -> Option<&'static str>,
    ) -> Result<&'a str> {
        if self.group.is_some() {
            return Ok(label);
        }
        let Some(chosen) = name(next, value) else { return Ok(label) };
        check_label(chosen)?;
        Ok(chosen)
    }

    /// What admits the edit that made `next`: the count of what the session holds with it and the undo steps to let go of, or the refusal, with nothing changed ([`held::plan`]), and
    /// what to keep of the judgement of a drawing that saves as `.diacraft` ([`saveable`]). **It may let go of the document a pending stamp keeps** (`step.read`).
    pub(super) fn admit(&mut self, step: &mut Finish<'_>, next: &Document) -> Result<(held::Plan, Option<saveable::Verdict>)> {
        let (label, figure, before) = (step.label, step.figure, step.before);
        // No file holds a section of more rows than the model's most, whatever the drawing was read from, so this comes before what judges the size of one type of file. The rows are counted
        // in the copy, before it becomes the drawing.
        if let Some(words) = saveable::section_rows_refusal(before, next) {
            return Err(failed(&shown(label), words));
        }
        // What the session holds, with the edit: the count is kept, and the edit adds what it copied. Past the figure the oldest undo steps make room, and an edit that cannot be
        // made to fit is refused with nothing changed ([`held::plan`]).
        self.refuse_protected(label, before, next)?;
        let plan = match self.plan_edit(label, figure, before, next, step.read.as_ref()) {
            Ok(plan) => plan,
            Err(refused) if step.read.is_some() => {
                // **A refusal that the document a pending stamp keeps may be the cause of** (the drawing and its history fit, and the document that the drawing was read as, which nothing but
                // the stamp holds, is what passes the figure): the stamp is made now, which lets go of the document, and the edit is judged again without it. A drawing is not refused an edit
                // because it was read from a foreign file and saved. A stamp that does not fit beside what the process holds is none for good, which a model writer reads as edited.
                step.read = None;
                let _ = self.content_stamp();
                if let Some(state) = self.state.as_mut() {
                    state.note_read(false);
                }
                self.plan_edit(label, figure, before, next, None).map_err(|_| refused)?
            }
            Err(refused) => return Err(refused),
        };
        // The figure admits the edit; a drawing that saves as `.diacraft` is judged by that save besides, so that what is allowed can be saved ([`saveable`]).
        let verdict = self.judge_saveable(label, before, next, step.read.as_ref(), &plan)?;
        Ok((plan, verdict))
    }

    /// Puts the admitted copy `next` in the place of the document and records the step, with the ids and the words of the rules that followed the edit.
    pub(super) fn commit_edit(
        &mut self,
        step: Finish<'_>,
        next: Document,
        (plan, verdict): (held::Plan, Option<saveable::Verdict>),
        followed: Followed,
    ) -> Result<()> {
        let Finish { label, selected, always, before, read, .. } = step;
        self.watch_protected(before);
        let state = self.state.as_mut().ok_or_else(|| failed(label, "no document open"))?;
        state.read_counted = state.read_counted && read.is_some();
        state.doc = Arc::new(next);
        if let Some(verdict) = verdict {
            self.judged.keep(&state.doc, verdict);
        }
        state.held = plan.held;
        // What the history's own limit of bytes lets go of beyond what the plan did (the oldest undo steps): taken from the count after the record. The command's snapshot keeps them until the command ends.
        let mut cut: Vec<Arc<Document>> = Vec::new();
        let grown = crate::draw::grown_so_far();
        let was = Arc::clone(&state.carried);
        carried::add(&mut state.carried, &grown);
        state.history.hold_carried(&was, &state.carried);
        match self.group.as_mut() {
            Some(group) => {
                group.edited = true;
                group.grown.take_in(&grown);
                group.keep |= always;
                state.history.drop_oldest_undo(plan.drop_undo);
            }
            None => {
                state.history.drop_oldest_undo(plan.drop_undo);
                let bytes = crate::odgfile::hold::unshared_bytes(before, &state.doc);
                state.history.record_selected(Arc::from(label), Arc::clone(before), bytes, selected);
                cut = state.history.take_cut();
            }
        }
        if plan.drop_undo > plan.forced {
            // Steps were let go of to make room for the model: an undo that finds none says so.
            if let Some(state) = self.state.as_mut() {
                state.history.mark_drawing_cut();
            }
        }
        // What made room for the model goes from the command's snapshot too, or it would not be freed. What the limits of the history forced out, of steps or of bytes, stays there, so that a command
        // that fails leaves the history it found; it is freed when the command ends.
        Session::let_go_in_shadow(&mut self.shadow, plan.drop_undo.saturating_sub(plan.forced));
        if let Some(state) = self.state.as_mut() {
            Session::credit_history_cut(state, None, &self.shadow, cut, true);
        }
        self.settle_stencil_marks();
        self.publish_held();
        self.revision = self.revision.saturating_add(1);
        for (page, id) in followed.ids {
            self.note_id(page, id);
        }
        self.keep_follow_notes(followed.notes);
        Ok(())
    }

    /// Takes the sheets that hold nothing off the edges of the pages the undo group took shapes from, in an edit of the group after its last. A place that a command of the group
    /// names is so where the page had it when the group began, whatever the commands before it took away. A page that cannot be made smaller is left as it is, and the group goes on.
    pub(super) fn shrink_group(&mut self, label: &str) {
        let Some(group) = self.group.as_ref().filter(|group| group.edited) else { return };
        let (start, grown) = (Arc::clone(&group.start), group.grown.clone());
        let _ = self.edit_step(label, None, false, |doc| Ok(((), crate::draw::shrink_pages(doc, &start, &grown))), |_, _| None);
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/session/edit_phases/tests.rs"]
mod tests;
