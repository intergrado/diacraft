//! Copies on their way out of the database.

use std::sync::mpsc::{Receiver, Sender};

use diacraft_ui_egui::StoreRefusal;

use super::stored_copy::delete;
use super::{Claims, Desk, IS_OPEN_ELSEWHERE, Look, Progress, poll, send, words_of};

/// Copies on their way out of the database: one of this page's, one of the list, or those that a list left out. The page holds each while it takes it away.
pub(super) struct Removal {
    stage: Stage,
    /// Who waits for the end: the window, but for a sweep.
    answer: Option<Sender<Result<(), String>>>,
}

/// How far a removal is.
enum Stage {
    /// A copy of the list may have gone, or have been opened in another tab, since the list was made.
    Looking(String, Look),
    Claiming(Claims),
    Changing(Receiver<Result<(), StoreRefusal>>, Vec<String>),
}

impl Removal {
    /// The copy `id` of this page, which holds it.
    pub(super) fn own(desk: &Desk<'_>, id: String, answer: Sender<Result<(), String>>) -> Removal {
        Removal { stage: change(desk, vec![id]), answer: Some(answer) }
    }

    /// The copy `id` of the list.
    pub(super) fn listed(desk: &Desk<'_>, id: String, answer: Sender<Result<(), String>>) -> Removal {
        Removal { stage: Stage::Looking(id, Look::begin(desk)), answer: Some(answer) }
    }

    /// The copies `ids`, which nobody asks about. One that another page has taken meanwhile stays.
    pub(super) fn sweep(desk: &Desk<'_>, ids: &[String]) -> Removal {
        Removal { stage: Stage::Claiming(Claims::ask(desk, ids)), answer: None }
    }

    pub(super) fn step(&mut self, desk: &mut Desk<'_>) -> Progress {
        match &mut self.stage {
            Stage::Looking(id, look) => match look.answer(desk) {
                None => Progress::Waits,
                Some(Err(refusal)) => self.ended(Err(words_of(refusal))),
                Some(Ok(copies)) => match copies.iter().find(|copy| copy.id == *id) {
                    // It is gone already: that is what was asked.
                    None => self.ended(Ok(())),
                    Some(copy) if copy.held => self.ended(Err(IS_OPEN_ELSEWHERE.to_owned())),
                    Some(_) => {
                        self.stage = Stage::Claiming(Claims::ask(desk, &[std::mem::take(id)]));
                        Progress::Moved
                    }
                },
            },
            Stage::Claiming(claims) => {
                if !claims.are_answered() {
                    return Progress::Waits;
                }
                if claims.granted.is_empty() {
                    return self.ended(Err(IS_OPEN_ELSEWHERE.to_owned()));
                }
                self.stage = change(desk, std::mem::take(&mut claims.granted));
                Progress::Moved
            }
            Stage::Changing(answer, ids) => {
                let Some(ended) = poll(answer, || Err(StoreRefusal::Failed(super::NO_ANSWER.to_owned()))) else { return Progress::Waits };
                desk.release_all(ids);
                if ended.is_ok() {
                    desk.gone.forget(ids);
                }
                self.ended(ended.map_err(words_of))
            }
        }
    }

    fn ended(&self, ended: Result<(), String>) -> Progress {
        match &self.answer {
            Some(answer) => send(answer, ended),
            None => {
                if let Err(why) = ended {
                    log::warn!("diacraft-web: old recovery copies could not be taken away: {why}");
                }
            }
        }
        Progress::Over
    }
}

/// Begins to take the copies `ids` away, which this page holds.
fn change(desk: &Desk<'_>, ids: Vec<String>) -> Stage {
    let steps = ids.iter().flat_map(|id| delete(id)).collect();
    Stage::Changing(desk.database.change(steps), ids)
}
