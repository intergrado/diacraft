use diacraft_mermaid::read_sequence;

use super::{BAR_WIDTH, LOOP, Plan, of};

/// The tag of 20 mm and 0.05: a left edge stands this far left of the first lifeline at it or right of it.
const CLEAR: f64 = 20.0 / 25.4 + 0.05;

/// A line of 8 point letters is 0.133 tall and a letter of it 0.07 wide; other sizes scale with their points.
fn by_hand(text: &str, points: f64) -> (f64, f64) {
    let widest = text.split('\n').map(|line| line.chars().count()).max().unwrap_or(0);
    let lines = text.split('\n').count();
    (widest as f64 * points * 0.00875, lines as f64 * points * 0.016625)
}

fn planned(text: &str) -> Plan {
    let sequence = read_sequence(text.as_bytes()).unwrap();
    of(&sequence, &mut by_hand)
}

fn near(got: f64, want: f64) -> bool {
    (got - want).abs() < 1e-6
}

fn assert_near(got: f64, want: f64, what: &str) {
    assert!(near(got, want), "{what}: got {got}, want {want}");
}

/// The depth of the line of each message, both ends of a message to its own sender.
fn lines(plan: &Plan) -> Vec<f64> {
    plan.runs.iter().map(|run| run.from.depth).collect()
}

fn assert_lines(plan: &Plan, want: &[f64]) {
    let got = lines(plan);
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (place, (got, want)) in got.iter().zip(want).enumerate() {
        assert_near(*got, *want, &format!("message {place}"));
    }
}

#[test]
fn messages_go_down_by_quarter_inches() {
    let plan = planned("sequenceDiagram\nA->>B: Hi\nB-->>A: Yes\nA-)B: Bye");
    assert_lines(&plan, &[0.5, 1.0, 1.5]);
    assert_near(plan.foot, 1.75, "foot");
    assert_near(plan.columns[0].x, 0.0, "first column");
    assert_near(plan.columns[1].x, 1.5, "second column");

    let bare = planned("sequenceDiagram\nA->>B:\nB-->>A:");
    assert_lines(&bare, &[0.25, 0.5]);
    assert_near(bare.foot, 1.0, "foot of a short diagram");
}

#[test]
fn a_bar_opened_by_a_plus_meets_both_messages_at_its_left_edge() {
    for text in ["sequenceDiagram\nA->>+J: Hello\nJ-->>-A: Great", "sequenceDiagram\nA->>J: Hello\nactivate J\nJ-->>A: Great\ndeactivate J"] {
        let plan = planned(text);
        assert_lines(&plan, &[0.5, 1.0]);
        assert_eq!(plan.bars.len(), 1, "{text}");
        let bar = &plan.bars[0];
        assert_eq!((bar.participant, bar.level, bar.below), (1, 1, None), "{text}");
        assert_near(bar.start, 0.5, "start");
        assert_near(bar.end, 1.0, "end");
        for end in [&plan.runs[0].to, &plan.runs[1].from] {
            assert_near(end.x, 1.440_945, "left edge of the bar");
            assert_eq!((end.bar, end.on_right), (Some(0), false), "{text}");
        }
        assert_near(plan.runs[0].from.x, 0.0, "A has no bar");
        assert_eq!(plan.runs[0].from.bar, None);
    }
}

#[test]
fn a_second_bar_stands_half_a_bar_to_the_right_and_on_the_first() {
    let plan = planned("sequenceDiagram\nA->>+J: 1\nA->>+J: 2\nJ-->>-A: 3\nJ-->>-A: 4");
    assert_lines(&plan, &[0.5, 1.0, 1.5, 2.0]);
    let [first, second] = plan.bars.as_slice() else { panic!("{} bars", plan.bars.len()) };
    assert_eq!((first.level, first.below), (1, None));
    assert_eq!((second.level, second.below), (2, Some(0)));
    assert_near(first.start, 0.5, "first starts");
    assert_near(first.end, 2.0, "first ends");
    assert_near(second.start, 1.0, "second starts");
    assert_near(second.end, 1.5, "second ends");
    assert_near(second.middle, 0.059_055, "middle of the second bar, right of the lifeline");
    for (place, run) in plan.runs.iter().enumerate() {
        let end = if place < 2 { &run.to } else { &run.from };
        assert_near(end.x, 1.440_945, "left edge of the first bar");
        assert_eq!(end.bar, Some(0), "message {place}");
    }
}

#[test]
fn a_bar_opened_by_a_statement_is_at_least_a_quarter_inch_tall() {
    let plan = planned("sequenceDiagram\nA->>B: 1\nactivate B\ndeactivate B\nB->>A: 2");
    assert_lines(&plan, &[0.5, 1.25]);
    let [bar] = plan.bars.as_slice() else { panic!("{} bars", plan.bars.len()) };
    assert_eq!(bar.participant, 1);
    assert_near(bar.start, 0.5, "start");
    assert_near(bar.end, 0.75, "end");
}

/// A bar that is not closed ends at the foot, and one that a message opens with no text ahead is never empty.
#[test]
fn an_open_bar_reaches_the_foot_and_no_bar_is_empty() {
    let plan = planned("sequenceDiagram\nA->>+B: x");
    assert_near(plan.bars[0].end, plan.foot, "open bar");

    let early = planned("sequenceDiagram\nactivate A\nA-->>-B:");
    let bar = &early.bars[0];
    assert!(bar.end - bar.start >= 0.25 - 1e-9, "from {} to {}", bar.start, bar.end);
}

#[test]
fn a_message_to_its_own_sender_takes_two_depths_and_both_ends_are_on_the_right() {
    let plan = planned("sequenceDiagram\nA->>B: 1\nB->>B: think\nB->>A: 2");
    assert_lines(&plan, &[0.5, 0.75, 1.5]);
    let own = &plan.runs[1];
    assert_near(own.from.depth, 0.75, "starts");
    assert_near(own.to.depth, 1.0, "ends");
    assert!(own.from.on_right && own.to.on_right);
    assert_near(own.from.x, plan.columns[1].x, "no bar");
}

/// A message to its own sender inside a bar leaves and arrives at its right edge.
#[test]
fn a_message_to_its_own_sender_leaves_the_right_edge_of_the_highest_bar() {
    let plan = planned("sequenceDiagram\nA->>+B: 1\nB->>+B: again\nB-->>-A: 2\nB-->>-A: 3");
    let own = &plan.runs[1];
    let lifeline = plan.columns[1].x;
    let half = 0.059_055_118;
    assert_near(own.from.x, lifeline + half, "right edge of the first bar");
    assert_near(own.to.x, lifeline + 2.0 * half, "right edge of the second, which starts at its end");
}

#[test]
fn a_note_takes_its_own_row_and_stands_beside_or_over_its_lifelines() {
    let plan = planned("sequenceDiagram\nA->>J: 1\nNote right of J: Text\nJ->>A: 2\nNote over A,J: Both");
    assert_lines(&plan, &[0.5, 1.25]);
    let [beside, over] = plan.notes.as_slice() else { panic!("{} notes", plan.notes.len()) };
    assert_near(beside.top, 0.6, "top");
    assert_near(beside.top + beside.height, 0.95, "lower edge");
    assert_near(beside.x - beside.width / 2.0, plan.columns[1].x + 0.2, "left edge");
    assert_near(over.width, 2.0, "over both");
    assert_near(over.x, 0.75, "middle");
}

/// A note left of a lifeline and one over a single lifeline.
#[test]
fn a_note_left_of_a_lifeline_ends_a_fifth_of_an_inch_short_of_it() {
    let plan = planned("sequenceDiagram\nparticipant A\nparticipant B\nNote left of B: l\nNote over A: o");
    let [left, over] = plan.notes.as_slice() else { panic!("{} notes", plan.notes.len()) };
    assert_near(left.x + left.width / 2.0, plan.columns[1].x - 0.2, "right edge");
    assert_near(over.x, plan.columns[0].x, "middle");
    assert_near(over.width, 1.0, "least width");
}

#[test]
fn a_block_of_one_fragment_reserves_its_rows() {
    let plan = planned("sequenceDiagram\nloop Every minute\nA->>B: x\nend");
    assert_lines(&plan, &[0.75]);
    let [frame] = plan.frames.as_slice() else { panic!("{} frames", plan.frames.len()) };
    assert_near(frame.top, 0.1, "top");
    assert_near(frame.bottom, 0.85, "bottom");
    assert!(frame.operands.is_empty());
    assert_near(plan.foot, 1.25, "foot");
}

#[test]
fn a_list_of_operands_reserves_a_row_for_each() {
    let plan = planned("sequenceDiagram\nalt is sick\nB->>A: no\nelse is well\nB->>A: yes\nend");
    assert_lines(&plan, &[1.0, 1.75]);
    let [frame] = plan.frames.as_slice() else { panic!("{} frames", plan.frames.len()) };
    assert_near(frame.top, 0.1, "top");
    assert_near(frame.bottom, 1.85, "bottom");
    let [first, second] = frame.operands.as_slice() else { panic!("{} operands", frame.operands.len()) };
    assert_near(*first, 0.344_488, "first operand");
    assert_near(*second, 1.1, "second operand");
}

/// A highlight starts a row and takes no height of its own; a section of a block with no list is no operand.
#[test]
fn a_highlight_takes_its_top_and_its_close() {
    let plan = planned("sequenceDiagram\nrect rgb(1,2,3)\nA->>B: x\nend");
    let [frame] = plan.frames.as_slice() else { panic!("{} frames", plan.frames.len()) };
    assert_near(frame.top, 0.1, "top");
    assert_near(frame.bottom, 0.6, "bottom");
    assert_lines(&plan, &[0.5]);
}

#[test]
fn a_created_participant_has_its_head_beside_the_message_that_makes_it() {
    let plan = planned("sequenceDiagram\nA->>B: 1\ncreate participant C\nA->>C: 2\ndestroy C\nA->>C: 3\nB->>A: 4");
    assert_lines(&plan, &[0.5, 1.0, 1.75, 2.25]);
    let made = &plan.columns[2];
    assert_near(made.head_top, 0.895_669, "top of the head");
    assert_near(made.head_bottom, 1.25, "lower edge of the head");
    assert_near(made.foot, 1.75, "destroyed");
    assert_near(plan.columns[0].foot, 2.5, "others");
    assert_near(plan.columns[1].foot, 2.5, "others");
    assert_near(plan.columns[0].head_bottom, 0.0, "a head in the row");
}

/// The figure of an actor that is made needs room above its head.
#[test]
fn a_created_actor_moves_the_message_down_until_its_figure_fits() {
    let plan = planned("sequenceDiagram\nA->>B: 1\ncreate actor C\nA->>C: 2");
    let made = &plan.columns[2];
    let figure = 14.0 / 25.4;
    assert!(made.head_top - figure >= 0.6 - 1e-9, "figure starts at {}", made.head_top - figure);
    assert!(plan.runs[1].from.depth > 1.0 + 1e-9, "line at {}", plan.runs[1].from.depth);
    assert!(near(plan.runs[1].from.depth * 4.0, (plan.runs[1].from.depth * 4.0).round()), "a point of the lifeline");
}

#[test]
fn two_hundred_messages_reach_fifty_inches() {
    let text = format!("sequenceDiagram\n{}", "A->>B:\n".repeat(200));
    let plan = planned(&text);
    assert_eq!(plan.runs.len(), 200);
    assert_near(plan.runs[199].from.depth, 50.0, "last line");
    assert_near(plan.foot, 50.25, "foot");
}

#[test]
fn every_head_is_as_tall_as_the_tallest_label_and_a_long_text_widens_the_gap() {
    let text = "a message of some thirty chars";
    let plan = planned(&format!("sequenceDiagram\nparticipant A as One<br>Two<br>Three\nparticipant B\nA->>B: {text}"));
    let three_lines = 3.0 * 12.0 * 0.016625;
    assert_near(plan.head, three_lines + 0.1, "heads");
    for column in &plan.columns {
        assert_near(column.head_bottom - column.head_top, plan.head, "every head");
    }
    let width = text.chars().count() as f64 * 8.0 * 0.00875;
    assert!(width > 1.0);
    assert_near(plan.columns[1].x, width + 0.5, "gap");
}

/// A head is its longest line and 0.2, and at least 18 mm.
#[test]
fn a_head_is_as_wide_as_its_text_and_at_least_eighteen_millimetres() {
    let plan = planned("sequenceDiagram\nparticipant A\nparticipant B as A name far longer than the least\nA->>B: x");
    assert_near(plan.columns[0].width, 18.0 / 25.4, "least");
    let long = "A name far longer than the least".chars().count() as f64 * 12.0 * 0.00875;
    assert_near(plan.columns[1].width, long + 0.2, "longest line");
    assert_near(plan.head, 9.0 / 25.4, "least height");
}

/// Every row of the table of distances.
#[test]
fn each_demand_of_the_table_moves_the_next_column() {
    let long = "x".repeat(40);
    let width = 40.0 * 8.0 * 0.00875;
    let note = width + 0.2;
    let cases: [(String, f64); 7] = [
        (format!("A->>A: {long}\nparticipant B"), width + 0.7),
        (format!("participant A\nparticipant B\nNote right of A: {long}"), note + 0.4),
        (format!("participant A\nparticipant B\nNote left of B: {long}"), note + 0.4),
        (format!("participant A\nparticipant B\nNote over A: {long}"), note / 2.0 + 0.2),
        (format!("participant A\nparticipant B\nNote over B: {long}"), note / 2.0 + 0.2),
        (format!("participant A\nparticipant B\nNote over A,B: {long}"), note - 0.5),
        (format!("participant A\ncreate participant B\nA->>B: {long}"), width + 0.5 + 18.0 / 25.4 / 2.0),
    ];
    for (statements, want) in cases {
        let plan = planned(&format!("sequenceDiagram\n{statements}"));
        assert_near(plan.columns[1].x, want.max(1.5), &statements);
    }
}

/// A message between two that are not neighbours asks of the two of them.
#[test]
fn a_long_message_over_three_columns_moves_the_last_one() {
    let long = "x".repeat(100);
    let plan = planned(&format!("sequenceDiagram\nparticipant A\nparticipant B\nparticipant C\nA->>C: {long}"));
    assert_near(plan.columns[1].x, 1.5, "neighbour");
    assert_near(plan.columns[2].x, 100.0 * 8.0 * 0.00875 + 0.5, "the two ends");
}

/// The left and the right edge of each frame, in the order the frames open.
fn widths(plan: &Plan) -> Vec<(f64, f64)> {
    plan.frames.iter().map(|frame| (frame.left, frame.right)).collect()
}

fn assert_widths(plan: &Plan, want: &[(f64, f64)]) {
    let got = widths(plan);
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (place, (got, want)) in got.iter().zip(want).enumerate() {
        assert_near(got.0, want.0, &format!("left of frame {place}"));
        assert_near(got.1, want.1, &format!("right of frame {place}"));
    }
}

/// 0.2 round the lifelines a message names and 0.15 round that on the right, and past the tag on the left.
#[test]
fn a_frame_stands_past_its_tag_on_the_left_and_a_third_of_an_inch_on_the_right() {
    let plan = planned("sequenceDiagram\nloop Every minute\nA->>B: x\nend");
    assert_widths(&plan, &[(-CLEAR, 1.85)]);
}

/// The frames in a frame are held with 0.15 round them.
#[test]
fn a_frame_holds_the_frames_in_it_with_room_on_either_side() {
    let plan = planned("sequenceDiagram\nloop o\nalt i\nA->>B: x\nelse j\nA->>B: y\nend\nend");
    assert_widths(&plan, &[(-CLEAR - 0.15, 2.0), (-CLEAR, 1.85)]);
}

/// A frame that holds nothing is the row of lifelines and 0.2 on either side.
#[test]
fn an_empty_frame_is_as_wide_as_the_row_of_lifelines() {
    let plan = planned("sequenceDiagram\nparticipant A\nparticipant B\nparticipant C\nloop\nend");
    assert_widths(&plan, &[(-CLEAR, 3.2)]);
}

/// The tag of 20 mm, 0.05, the guard with its margins and 0.1 move the right edge out.
#[test]
fn a_long_guard_moves_the_right_edge_of_its_frame_out() {
    let guard = "x".repeat(60);
    let plan = planned(&format!("sequenceDiagram\nloop {guard}\nA->>B: m\nend"));
    let text = 62.0 * 8.0 * 0.00875 + 8.0 / 72.0;
    assert_widths(&plan, &[(-CLEAR, -CLEAR + 20.0 / 25.4 + 0.05 + text + 0.1)]);

    let parts = planned(&format!("sequenceDiagram\nalt a\nA->>B: m\nelse {guard}\nA->>B: m\nend"));
    assert_widths(&parts, &[(-CLEAR, -CLEAR + 20.0 / 25.4 + 0.05 + text + 0.1)]);
}

/// The notes, the texts of messages and the loop of a self message are in the frame.
#[test]
fn a_frame_holds_the_notes_and_the_texts_of_its_messages() {
    let note = "x".repeat(40);
    let width = 40.0 * 8.0 * 0.00875 + 0.2;
    let plan = planned(&format!("sequenceDiagram\nloop\nNote right of B: {note}\nend\nparticipant A\nparticipant B"));
    let right = plan.columns[0].x + 0.2 + width;
    assert_widths(&plan, &[(plan.columns[0].x - CLEAR, right + 0.15)]);

    let own = planned(&format!("sequenceDiagram\nloop\nA->>A: {note}\nend"));
    let text = 40.0 * 8.0 * 0.00875;
    assert_widths(&own, &[(-CLEAR, 5.0 / 25.4 + 0.05 + text + 0.15)]);
}

/// A frame holds the loop of a message to its own sender even when the message has no text.
#[test]
fn a_frame_holds_the_loop_of_a_message_to_its_owner_with_no_text() {
    let plan = planned("sequenceDiagram\nactivate A\nactivate A\nactivate A\nactivate A\nloop\nA->>A:\nend");
    let x = plan.columns[0].x;
    assert_widths(&plan, &[(x - CLEAR, x + 2.0 * BAR_WIDTH + LOOP + 0.15)]);
}

/// A guard stands right of the activation bars of its lifeline, clear of them.
#[test]
fn a_guard_stands_beside_the_bars_of_its_lifeline() {
    let plan = planned("sequenceDiagram\nactivate A\nactivate A\nactivate A\nactivate A\nloop every day\nA->>A:\nend");
    let bars_right = plan.columns[0].x + 2.0 * BAR_WIDTH;
    assert_guards(&plan, &[Some(bars_right + 0.1)]);
}

/// One, two and three frames in each other, round the first, a middle and the last lifeline, and one with nothing in it.
#[test]
fn every_left_edge_stands_clear_of_the_lifelines_by_the_width_of_the_tag() {
    let each = planned("sequenceDiagram\nparticipant A\nparticipant B\nparticipant C\nloop\nA->>A:\nend\nloop\nB->>B:\nend\nloop\nC->>C:\nend");
    assert_widths(&each, &[(-CLEAR, 0.35), (1.5 - CLEAR, 1.85), (3.0 - CLEAR, 3.35)]);

    let nested = planned("sequenceDiagram\nloop\nloop\nloop\nA->>B:\nend\nend\nend");
    assert_widths(&nested, &[(-CLEAR - 0.3, 2.15), (-CLEAR - 0.15, 2.0), (-CLEAR, 1.85)]);

    let empty = planned("sequenceDiagram\nA->>B:\nloop\nend");
    assert_widths(&empty, &[(-CLEAR, 1.7)]);
}

/// An edge that would begin on a lifeline that no statement of the frame names goes past it too.
#[test]
fn a_left_edge_goes_past_a_lifeline_that_no_statement_names() {
    let plan = planned("sequenceDiagram\nparticipant A\nparticipant B\nloop\nloop\nNote left of B: t\nend\nend");
    let note = &plan.notes[0];
    assert_near(note.x - note.width / 2.0, 0.3, "the note's left edge");
    assert_widths(&plan, &[(-CLEAR, 2.0), (0.15, 1.85)]);
}

/// Where the guards of the first frame are moved to: the left edge of each block that the drawing places, `None` for one that stands at its place of the master.
fn guards_at(plan: &Plan) -> Vec<Option<f64>> {
    plan.frames[0].guards.iter().map(|guard| guard.map(|guard| guard.at)).collect()
}

fn assert_guards(plan: &Plan, want: &[Option<f64>]) {
    let got = guards_at(plan);
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (place, (got, want)) in got.iter().zip(want).enumerate() {
        match (got, want) {
            (Some(got), Some(want)) => assert_near(*got, *want, &format!("guard {place}")),
            _ => assert_eq!(got, want, "guard {place}"),
        }
    }
}

/// A block or a part of `letters` letters: with its brackets and margins, `(letters + 2) * 0.07 + 8 / 72` wide in the hand's measure.
fn of_letters(letters: usize) -> String {
    "x".repeat(letters)
}

/// The guard of a frame with no parts stands 0.1 right of the lifeline where the next one leaves it room, and stays beside the tag where not.
#[test]
fn the_guard_of_one_fragment_moves_between_two_lifelines_when_it_fits() {
    let moved = [(5, Some(0.1)), (14, Some(0.1)), (15, None), (40, None)];
    for (letters, want) in moved {
        let plan = planned(&format!("sequenceDiagram\nloop {}\nA->>B:\nend", of_letters(letters)));
        assert_guards(&plan, &[want]);
    }
    let plan = planned(&format!("sequenceDiagram\nloop {}\nA->>B:\nend", of_letters(5)));
    let guard = plan.frames[0].guards[0].unwrap();
    assert_near(guard.width, 7.0 * 8.0 * 0.00875 + 8.0 / 72.0, "as wide as its text and margins");

    let bare = planned("sequenceDiagram\nloop\nA->>B:\nend");
    assert_guards(&bare, &[None]);
}

/// Each guard of a list stands for itself, at the frame's left edge when it is clear there or does not fit, else 0.1 right of the lifeline.
#[test]
fn the_guards_of_a_list_stand_each_for_itself() {
    let text = format!(
        "sequenceDiagram\nalt {}\nA->>B:\nelse {}\nA->>B:\nelse {}\nA->>B:\nelse {}\nA->>B:\nend",
        of_letters(5),
        of_letters(10),
        of_letters(15),
        of_letters(40)
    );
    assert_guards(&planned(&text), &[None, Some(0.1), None, None]);
}

/// Right of the last lifeline a guard always fits, and the frame's right edge moves out for it.
#[test]
fn a_guard_right_of_the_last_lifeline_always_fits() {
    let plan = planned(&format!("sequenceDiagram\nparticipant A\nparticipant B\nloop {}\nB->>B:\nend", of_letters(40)));
    assert_guards(&plan, &[Some(1.6)]);
    let width = 42.0 * 8.0 * 0.00875 + 8.0 / 72.0;
    assert_widths(&plan, &[(1.5 - CLEAR, 1.6 + width + 0.1)]);
}

/// A guard that no lifeline comes near at its place stays there, wherever the frame begins.
#[test]
fn a_guard_that_is_clear_at_its_place_stays_there() {
    let plan = planned(&format!("sequenceDiagram\nloop {}\nNote left of A: {}\nA->>B:\nend", of_letters(10), of_letters(40)));
    assert!(plan.frames[0].left < -3.0, "{}", plan.frames[0].left);
    assert_guards(&plan, &[None]);
}

/// A highlight has no tag and no guard.
#[test]
fn a_highlight_keeps_its_edges() {
    let plan = planned("sequenceDiagram\nrect rgb(1,2,3)\nA->>B:\nend");
    assert_widths(&plan, &[(-0.3, 1.8)]);
    assert!(plan.frames[0].guards.is_empty());
}
