//! A small run for the tests: tokens that come to an activity, wait, work and go. It does what falls on one time in the order it was made for it, and
//! deadlines last.

use std::collections::BTreeMap;

use crate::pools::{Pools, Ticket};
use crate::{NodeId, Ticks, TimeUnit};

/// The resources that the driver asks: those of the crate, or the plain model.
pub(super) trait Served {
    fn ask(&mut self, ticket: Ticket, node: NodeId, now: Ticks) -> bool;
    fn give_back(&mut self, ticket: Ticket, now: Ticks, starts: &mut Vec<Ticket>);
    fn leave(&mut self, ticket: Ticket, now: Ticks, starts: &mut Vec<Ticket>);
    fn close(&mut self);
    /// Looked at after each thing that happens.
    fn look(&self) {}
}

/// A token: when it sets out, the activity it comes to at that time, how long its work takes there, and its deadline, counted from its coming.
#[derive(Clone, Copy, Debug)]
pub(super) struct Job {
    pub(super) comes: Ticks,
    pub(super) node: NodeId,
    pub(super) lasts: Ticks,
    pub(super) deadline: Option<Ticks>,
}

/// What came of the jobs.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Played {
    /// The jobs whose work began, in that order, with the time.
    pub(super) starts: Vec<(usize, Ticks)>,
    /// How long each job waited for its work to begin.
    pub(super) waits: Vec<Option<Ticks>>,
    /// How many jobs did their work to its end.
    pub(super) done: usize,
    /// How long the run was: its duration, or the time of the last thing that happened.
    pub(super) length: Ticks,
}

#[derive(Clone, Copy, Debug)]
enum What {
    /// The token sets out, and its way to the activity is made now.
    SetsOut,
    Comes,
    Ends,
    Deadline,
}

/// The jobs on their way: what is to happen, by its time, the deadlines last, then by its number.
struct Run<'a, S> {
    served: &'a mut S,
    jobs: &'a [Job],
    due: BTreeMap<(Ticks, bool, usize), (usize, What)>,
    made: usize,
    closed: bool,
    /// The job of each ticket that is given out. A ticket that came back is given out again first.
    held: Vec<Option<usize>>,
    free: Vec<u32>,
    tickets: Vec<Option<Ticket>>,
    played: Played,
}

impl<S: Served> Run<'_, S> {
    fn make(&mut self, at: Ticks, job: usize, what: What) {
        self.due.insert((at, matches!(what, What::Deadline), self.made), (job, what));
        self.made += 1;
    }

    /// The work of `job` begins, or would: at the duration itself none does.
    fn begin(&mut self, job: usize, now: Ticks) {
        assert!(!self.closed, "nobody starts at the end of the run");
        self.played.starts.push((job, now));
        self.played.waits[job] = Some(Ticks(now.0 - self.jobs[job].comes.0));
        self.make(now.later(self.jobs[job].lasts), job, What::Ends);
    }

    /// The token is gone, and its ticket is the next that is given out.
    fn end(&mut self, job: usize, now: Ticks, done: bool) {
        let Some(ticket) = self.tickets[job].take() else { return };
        let mut starts = Vec::new();
        if done {
            self.played.done += 1;
            self.served.give_back(ticket, now, &mut starts);
        } else {
            self.served.leave(ticket, now, &mut starts);
        }
        self.held[ticket.0 as usize] = None;
        self.free.push(ticket.0);
        for started in starts {
            self.begin(self.held[started.0 as usize].expect("who starts has a ticket"), now);
        }
    }

    fn happen(&mut self, job: usize, what: What, now: Ticks) {
        match what {
            What::SetsOut => self.make(now, job, What::Comes),
            What::Comes => {
                let ticket = Ticket(self.free.pop().unwrap_or(u32::try_from(self.held.len()).unwrap()));
                self.held.resize(self.held.len().max(ticket.0 as usize + 1), None);
                self.held[ticket.0 as usize] = Some(job);
                self.tickets[job] = Some(ticket);
                if let Some(deadline) = self.jobs[job].deadline {
                    self.make(now.later(deadline), job, What::Deadline);
                }
                if self.served.ask(ticket, self.jobs[job].node, now) {
                    self.begin(job, now);
                }
            }
            What::Ends => self.end(job, now, true),
            What::Deadline => self.end(job, now, false),
        }
    }
}

impl Served for Pools {
    fn ask(&mut self, ticket: Ticket, node: NodeId, now: Ticks) -> bool {
        Pools::ask(self, ticket, node, now)
    }

    fn give_back(&mut self, ticket: Ticket, now: Ticks, starts: &mut Vec<Ticket>) {
        Pools::give_back(self, ticket, now, starts);
    }

    fn leave(&mut self, ticket: Ticket, now: Ticks, starts: &mut Vec<Ticket>) {
        Pools::leave(self, ticket, now, starts);
    }

    fn close(&mut self) {
        Pools::close(self);
    }
}

/// Plays `jobs` until nothing is left to happen, or for `duration`.
pub(super) fn play<S: Served>(served: &mut S, jobs: &[Job], duration: Option<Ticks>) -> Played {
    let tickets = vec![None; jobs.len()];
    let played = Played { waits: vec![None; jobs.len()], ..Played::default() };
    let mut run = Run { served, jobs, due: BTreeMap::new(), made: 0, closed: false, held: Vec::new(), free: Vec::new(), tickets, played };
    for (job, it) in jobs.iter().enumerate() {
        run.make(it.comes, job, What::SetsOut);
    }
    while let Some(((now, ..), (job, what))) = run.due.pop_first() {
        if duration.is_some_and(|duration| now > duration) {
            break;
        }
        if duration == Some(now) && !run.closed {
            run.closed = true;
            run.served.close();
        }
        // What is due of a token that is gone is withdrawn, and does not move the clock.
        if matches!(what, What::SetsOut | What::Comes) || run.tickets[job].is_some() {
            run.happen(job, what, now);
            run.played.length = now;
            run.served.look();
        }
    }
    let mut played = run.played;
    played.length = duration.unwrap_or(played.length);
    played
}

/// A job that comes to `node` after `comes` minutes and works for `lasts` minutes.
pub(super) fn job(comes: u64, node: NodeId, lasts: u64) -> Job {
    Job { comes: at(comes), node, lasts: at(lasts), deadline: None }
}

/// The time `minutes` after the start.
pub(super) fn at(minutes: u64) -> Ticks {
    Ticks(minutes * TimeUnit::Minute.ticks())
}
