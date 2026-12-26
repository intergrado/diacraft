use diacraft_testkit_base::rng::SplitMix;

use super::{Place, Queue};
use crate::NodeId;
use crate::pools::Ticket;
use crate::pools::request::{Request, Requests};
use crate::tally::steps_of;

/// Lets the request `number` ask with the ticket of the same number.
fn join(queue: &mut Queue, requests: &mut Requests, number: u32) {
    let ticket = Ticket(number);
    requests.open(ticket, Request { number: u64::from(number), node: NodeId(0), holds: 0..0 });
    queue.join(Place { number: u64::from(number), ticket });
}

/// Who leaves from anywhere lets the others keep their places, and those who are gone never fill the queue.
#[test]
fn a_queue_is_at_most_twice_as_long_as_those_who_wait() {
    let (mut queue, mut requests, mut waiting) = (Queue::default(), Requests::default(), Vec::new());
    let mut rng = SplitMix(1);
    let mut longest = 0;
    for number in 0..20_000 {
        join(&mut queue, &mut requests, number);
        waiting.push(number);
        // One stays for ever at the head, as before a resource that never comes free.
        while waiting.len() > 1 && rng.below(5) < 2 {
            let gone = waiting.remove(1 + rng.below(waiting.len() - 1));
            requests.close(Ticket(gone));
            queue.one_left(&requests);
            assert_eq!(queue.first().map(|place| place.number), Some(0));
        }
        if waiting.len() > 60 {
            for gone in waiting.drain(5..).rev() {
                requests.close(Ticket(gone));
                queue.one_left(&requests);
            }
        }
        assert!(queue.places.len() <= 2 * waiting.len(), "{} places for {}", queue.places.len(), waiting.len());
        longest = longest.max(queue.places.len());
    }
    assert!(longest > 60);
    let left: Vec<u32> = queue.places.iter().filter(|place| requests.waits(**place)).map(|place| place.ticket.0).collect();
    assert_eq!(left, waiting);
}

#[test]
fn the_next_in_the_queue_is_the_oldest_who_still_waits() {
    let (mut queue, mut requests) = (Queue::default(), Requests::default());
    assert_eq!(queue.first(), None);
    for number in 0..6 {
        join(&mut queue, &mut requests, number);
    }
    for (gone, first) in [(2, Some(0)), (0, Some(1)), (1, Some(3)), (5, Some(3)), (3, Some(4)), (4, None)] {
        requests.close(Ticket(gone));
        queue.one_left(&requests);
        assert_eq!(queue.first().map(|place| place.ticket.0), first, "after {gone}");
    }
    assert_eq!(queue, Queue::default());
}

/// The work of a queue is a count for each place, wherever the others leave from.
#[test]
fn each_place_costs_the_same_however_long_the_queue_is() {
    for from_the_end in [false, true] {
        let steps = steps_of(|| {
            let (mut queue, mut requests) = (Queue::default(), Requests::default());
            for number in 0..100_000 {
                join(&mut queue, &mut requests, number);
            }
            for number in 0..100_000 {
                requests.close(Ticket(if from_the_end { 99_999 - number } else { number }));
                queue.one_left(&requests);
            }
            assert_eq!(queue.first(), None);
        });
        assert!((200_000..=300_000).contains(&steps), "{steps} steps");
    }
}
