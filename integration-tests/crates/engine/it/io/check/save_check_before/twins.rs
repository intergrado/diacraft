//! A dry run before each save changes none of them: random chains of saves, each run twice, once with a dry run before every save and once with none.

use std::path::Path;

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::across::Carried;
use diacraft_testkit_base::parts::Part;
use serde_json::{Value, json};

use super::{CHECK, kind_and_words, ledger_of};
use crate::io::disk::resave_sweep::{Chain, Edit, Files, Start, Step, TARGETS, add_live, assert_covers, chains_of, first_page, plain};
use crate::snapshot;

/// The seed of the chains the property below is run on.
const TWIN_SEED: u64 = 0x5EED_C4EC;

/// How many chains the property is run on in a test run. Each chain is run twice and writes about six files, so 150 took 14 seconds of CPU and a minute where the machine was busy (nextest ends a
/// test at 120 seconds); the chains are drawn one after another, so these are the first of the 150 that `a_dry_run_before_each_save_changes_none_of_them_over_the_old_150_chains` runs.
const TWIN_CASES: u32 = 60;

/// What of a session the twins of a chain must hold alike after every step: the drawing, the history, the revision, the length of the journal, the dirty flag, `file.status` and the bytes of the
/// file the drawing stands on. (Not the file's name: the twins write files of their own.)
#[derive(Debug, PartialEq)]
struct Kept {
    document: Option<Document>,
    undo: usize,
    redo: usize,
    revision: u64,
    journal: usize,
    dirty: bool,
    status: Value,
    file: Option<Vec<u8>>,
    ledger: Vec<(u32, u32)>,
}

/// What the twin chains did, counted: the dry runs that answered (and how many of those said something was checked, and something was carried) and the dry runs that were refused.
#[derive(Debug, Default)]
struct Tally {
    answered: usize,
    checked: usize,
    carried: usize,
    refused: usize,
}

/// The params of the command a step runs in the twin `tag`: a Save As writes a file of its own for each twin.
type ParamsOf<'a> = Box<dyn Fn(&str) -> Value + 'a>;

fn kept(s: &mut Session) -> Kept {
    let snap = snapshot(s);
    Kept {
        document: snap.document,
        undo: snap.undo_steps,
        redo: snap.redo_steps,
        revision: snap.revision,
        journal: snap.journal.len(),
        dirty: s.is_dirty(),
        status: s.execute("file.status", &json!({})).unwrap_or(Value::Null),
        file: snap.source.map(|(_, bytes)| bytes),
        ledger: ledger_of(s),
    }
}

/// The edit of a step, made in a session: the same as the chains make it, so that the twins make the same one. `picture` is the number of the picture an edit inserts.
fn make_edit(s: &mut Session, files: &Files, edit: Edit, which: usize, text: &str, picture: u8) {
    let page = first_page(s);
    let Some(doc) = s.document() else { return };
    let top: Vec<u32> = doc
        .pages
        .get(0)
        .map(|p| {
            p.shapes
                .iter()
                .filter(|shape| edit != Edit::Text || (shape.children.is_empty() && shape.foreign.is_none() && !plain(shape).contains("site")))
                .filter(|shape| edit != Edit::Move || shape.sheet.cell("BeginX").is_none())
                .map(|shape| shape.id)
                .collect()
        })
        .unwrap_or_default();
    let id = top.get(which % top.len().max(1)).copied();
    // (An edit that is refused or changes nothing leaves the twins as alike as one that is made.)
    let _ = match (edit, id) {
        (Edit::Move, Some(id)) => s.execute("shape.move", &json!({ "ids": [id], "dx": 0.25, "dy": 0.5, "page": page })),
        (Edit::Text, Some(id)) => s.execute("shape.set_text", &json!({ "id": id, "text": text, "page": page })),
        (Edit::Delete, Some(id)) => s.execute("shape.delete", &json!({ "ids": [id], "page": page })),
        (Edit::Picture, _) if picture < 8 => {
            s.execute("insert.picture", &json!({ "path": files.dir.path(&format!("edit-picture-{picture}.png")), "page": page, "x": 5.0, "y": 4.0 }))
        }
        _ => Ok(Value::Null),
    };
}

/// Runs `chain` in two sessions that start alike: in the first a dry run asks before every save (a Save As, a Save, and the Save after an edit), in the second the saves are made as they are. They must
/// agree after every step: the same result or the same error in the same words, the same bytes in the files the saves wrote, the same session; and the dry run's answer must be the first's save.
fn twin_chain(files: &Files, chain: &Chain, case: usize, tally: &mut Tally) -> Result<(), String> {
    let (mut a, mut b) = (files.open(chain.start, &format!("twin-{case}-a"))?, files.open(chain.start, &format!("twin-{case}-b"))?);
    if chain.live.any() {
        for s in [&mut a, &mut b] {
            add_live(s, chain.live, &files.picture).map_err(|w| format!("before the first step: {w}"))?;
        }
    }
    let mut pictures = 0u8;
    for (at, step) in chain.steps.iter().enumerate() {
        let here = |what: String| format!("step {at} ({step:?}): {what}");
        if let Step::Edit { edit, which } = *step {
            let text = format!("Edited {case} {at}");
            for s in [&mut a, &mut b] {
                make_edit(s, files, edit, which, &text, pictures);
            }
            pictures = pictures.saturating_add(u8::from(edit == Edit::Picture));
        }
        let (command, params_of): (&str, ParamsOf) = match *step {
            Step::SaveAs { target, drop_objects, drop_macros } => (
                "file.save_as",
                Box::new(
                    move |tag| json!({ "path": files.dir.path(&format!("twin-{case}-{at}-{tag}.{}", TARGETS[target])), "drop_objects": drop_objects, "drop_macros": drop_macros }),
                ),
            ),
            Step::Save | Step::Edit { .. } => {
                if a.path().is_none() {
                    continue;
                }
                ("file.save", Box::new(|_| json!({})))
            }
        };
        let asked = a.execute(CHECK, &params_of("a"));
        let saved_a = a.execute(command, &params_of("a"));
        let saved_b = b.execute(command, &params_of("b"));
        // The dry run said what the save then said.
        match (&asked, &saved_a) {
            (Ok(answer), Ok(saved)) => {
                tally.answered += 1;
                tally.checked += usize::from(!answer["checked"].is_null());
                tally.carried += usize::from(answer["carried"] != Carried::none().to_json());
                for field in ["carried", "checked", "bytes", "variant"] {
                    if answer[field] != saved[field] {
                        return Err(here(format!("the dry run's `{field}` is not the save's:\n dry run: {answer}\n save:    {saved}")));
                    }
                }
            }
            (Err(asked), Err(saved)) if kind_and_words(asked) == kind_and_words(saved) => tally.refused += 1,
            (asked, saved) => return Err(here(format!("the dry run and the save end differently: {asked:?} and {saved:?}"))),
        }
        // The save after a dry run is the save with none.
        match (&saved_a, &saved_b) {
            (Ok(with), Ok(without)) => {
                if with != without {
                    return Err(here(format!("the save after a dry run answers otherwise:\n with:    {with}\n without: {without}")));
                }
                let (path_a, path_b) = (a.path().map(Path::to_path_buf), b.path().map(Path::to_path_buf));
                let bytes = |path: &Option<std::path::PathBuf>| path.as_ref().and_then(|p| std::fs::read(p).ok());
                if bytes(&path_a) != bytes(&path_b) {
                    return Err(here("the save after a dry run wrote other bytes".to_owned()));
                }
            }
            (Err(with), Err(without)) if kind_and_words(with) == kind_and_words(without) => {}
            (with, without) => return Err(here(format!("the save after a dry run ends differently: {with:?} and {without:?}"))),
        }
        if kept(&mut a) != kept(&mut b) {
            return Err(here("the sessions differ after the step".to_owned()));
        }
    }
    Ok(())
}

/// The first `cases` chains of [`TWIN_SEED`], each with its place among them.
fn numbered_chains(cases: u32) -> impl Iterator<Item = (usize, Chain)> {
    chains_of(cases, TWIN_SEED).into_iter().enumerate()
}

/// How many chains a run of the property has: `DIACRAFT_CHECK_BEFORE_CASES`, else [`TWIN_CASES`].
fn twin_cases() -> u32 {
    std::env::var("DIACRAFT_CHECK_BEFORE_CASES").ok().and_then(|v| v.parse().ok()).unwrap_or(TWIN_CASES)
}

/// Runs `chains`, each with its place among those of the run, and gives the tally and each that failed with the words.
fn twin_sweep(chains: Vec<(usize, Chain)>) -> (Tally, Vec<(Chain, String)>) {
    let files = Files::new();
    let mut failures = Vec::new();
    let mut tally = Tally::default();
    for (case, chain) in chains {
        if let Err(words) = twin_chain(&files, &chain, case, &mut tally) {
            failures.push((chain, words));
        }
    }
    (tally, failures)
}

/// The property of [`a_dry_run_before_each_save_changes_none_of_them`] over `chains`: every chain keeps it, and at least half as many dry runs answer as there are chains. Gives the tally.
fn dry_runs_change_none_of_the_saves(chains: Vec<(usize, Chain)>) -> Tally {
    let held = chains.len();
    let (tally, failures) = twin_sweep(chains);
    eprintln!("RESULT {held} chains: {tally:?}");
    let shown: Vec<String> =
        failures.iter().take(5).map(|(chain, words)| format!("{:?} {:?} {:?}\n  {words}", chain.start, chain.live, chain.steps)).collect();
    assert!(failures.is_empty(), "{} of {held} chains failed ({tally:?}):\n{}", failures.len(), shown.join("\n"));
    // The property is about dry runs that answered: a sweep of none of them would hold for nothing.
    assert!(tally.answered * 2 >= held, "{tally:?}");
    tally
}

/// Whether the tally holds dry runs that were refused, that checked and that carried data: the property is about those too.
fn every_outcome(tally: &Tally) -> bool {
    tally.checked > 0 && tally.carried > 0 && tally.refused > 0
}

/// **A dry run before each save changes none of them** (a property over the chains: random chains of two to six steps from every start, a fixed seed, and a case count that
/// `DIACRAFT_CHECK_BEFORE_CASES` sets, `TWIN_CASES` when it is not): each chain is run twice, once with a dry run before every save and once with none, and the saves write the same bytes, answer the same, and
/// leave the same session; and each dry run said what the save after it said.
fn a_dry_run_before_each_save_changes_none_of_them(part: Part) {
    dry_runs_change_none_of_the_saves(part.of(numbered_chains(twin_cases())).collect());
}
diacraft_testkit_base::in_parts!(a_dry_run_before_each_save_changes_none_of_them: part_1, part_2, part_3, part_4);

/// Whether `chain` is likely to hold a refused save: it starts from a drawing with a macro project and saves it as a type that holds none, without leaving the project out.
fn asks_for_a_refusal(chain: &Chain) -> bool {
    matches!(chain.start, Start::Vsdm | Start::VsdmMade | Start::DiacraftVsdm)
        && chain.steps.iter().any(|step| matches!(step, Step::SaveAs { target: 0 | 2 | 4, drop_macros: false, .. }))
}

/// **The chains of the run meet a refusal, a check and carried data**, so that the property is not held over none of them. The chains are run one after another until all three are met, which the
/// tally of all of them then holds too. Those likely to be refused go first, so that the three are met soon: the order of the chains changes no tally.
#[test]
fn the_chains_of_the_dry_run_property_meet_a_refusal_a_check_and_carried_data() {
    let files = Files::new();
    let mut tally = Tally::default();
    let mut chains: Vec<(usize, Chain)> = numbered_chains(twin_cases()).collect();
    chains.sort_by_key(|(_, chain)| !asks_for_a_refusal(chain));
    for (case, chain) in chains {
        twin_chain(&files, &chain, case, &mut tally)
            .unwrap_or_else(|words| panic!("{:?} {:?} {:?}\n  {words}", chain.start, chain.live, chain.steps));
        if every_outcome(&tally) {
            break;
        }
    }
    assert!(every_outcome(&tally), "{tally:?}");
}

/// What the chains cover is counted, so fewer chains are no less a test: each start, Save As type, edit and Save As option is in them at least once.
#[test]
fn the_chains_of_the_dry_run_property_cover_every_start_type_and_edit() {
    assert_covers(&chains_of(TWIN_CASES, TWIN_SEED), 1);
}

/// **The chains the property was run on before its count was cut**: 150 (the 60 of the test above are the first of them), 14 seconds of CPU and a minute or more where the machine is busy
/// (`#[ignore]`: nextest ends a test at 120 seconds).
/// `cargo test -p diacraft-engine --test it save_check_before::twins::a_dry_run_before_each_save_changes_none_of_them_over_the_old_150_chains -- --ignored`.
#[test]
#[ignore = "the 150 chains the property was run on before its count was cut: a minute where the machine is busy"]
fn a_dry_run_before_each_save_changes_none_of_them_over_the_old_150_chains() {
    let tally = dry_runs_change_none_of_the_saves(numbered_chains(150).collect());
    assert!(every_outcome(&tally), "{tally:?}");
}
