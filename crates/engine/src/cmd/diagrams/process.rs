//! Diagram validation: `process.check_diagram`, `process.issues`, `process.ignore_issue`, `process.stop_ignoring_issue`, `process.ignore_rule`, `process.stop_ignoring_rule`,
//! `process.show_ignored`, `process.rule_sets`, `process.rule_set_enable`, `process.import_rules` and `process.issue_shapes`. The rules are in `validate/` and in
//! `docs/commands/diagrams.md`, "Diagram validation".
//!
//! Each command that writes is one undo step. The window's Process tab, its Issues pane, the command line, the control channel and the MCP server send these.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Issue, Rule, RuleSet, Validation};
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::optional_bool;
use crate::cmd::{CommandSpec, has_document, required_text, required_u32};
use crate::error::{EngineError, Result, bad, failed};
use crate::validate::fixes::offers::Offers;
use crate::validate::rule_sets::{self, Served};
use crate::validate::{self, Runs};

// ------------------------------------------------------------------------------------------------------------ the rules

/// The rule sets and rules of a drawing by `ID`, read once for an answer: the rule of an issue is looked up here, never searched for among every set and rule.
struct Rules<'a> {
    sets: HashMap<u32, &'a RuleSet>,
    rules: HashMap<(u32, u32), &'a Rule>,
}

impl<'a> Rules<'a> {
    fn of(v: &'a Validation) -> Self {
        let mut sets = HashMap::new();
        let mut rules = HashMap::new();
        for set in &v.rule_sets {
            sets.entry(set.id).or_insert(&**set);
            for rule in &set.rules {
                crate::tally::core::rule_indexed();
                rules.entry((set.id, rule.id)).or_insert(rule);
            }
        }
        Self { sets, rules }
    }

    /// The set and the rule that raised `issue`, when the drawing still holds them.
    fn of_issue(&self, issue: &Issue) -> Option<(&'a RuleSet, &'a Rule)> {
        Some((*self.sets.get(&issue.rule_set)?, *self.rules.get(&(issue.rule_set, issue.rule))?))
    }

    /// Whether the issue's rule set is one that is checked, or one the drawing no longer holds.
    fn active(&self, issue: &Issue) -> bool {
        self.sets.get(&issue.rule_set).is_none_or(|s| s.enabled)
    }

    /// Whether the rule of the issue is ignored.
    fn ignored(&self, issue: &Issue) -> bool {
        self.rules.get(&(issue.rule_set, issue.rule)).is_some_and(|r| r.ignored)
    }
}

#[expect(clippy::too_many_lines, reason = "command table")]
pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!("process.check_diagram", "Check Diagram", ["Process", "Diagram Validation"], None, "none", has_document, check_diagram),
        cmd!(
            query "process.issues",
            "Issues",
            ["Process", "Diagram Validation"],
            None,
            "show_ignored: true or false, optional, whether ignored issues are listed (default the drawing's own setting, Show Ignored Issues). Answers {issues, ignored, show_ignored, last_validated, rule_sets_active, unread_rules}. unread_rules is true while the drawing holds rules that DiaCraft cannot read. Each \
             issue is {id, rule_set, rule, name_u, category, description, page, shape, ignored, ignored_by, note, fix}. Its ignored_by is issue or rule or null, and note says shape not found, page not found or not checked by \
             DiaCraft where that is so. Its fix is {action, command, params} for the issue's one fix button or null, worked out as the drawing stands. Its action is delete_connector, change_to_message_flow, change_to_sequence_flow, select_both, select_all, edit_text or create_page. The order is the pane's: the rules in order, and each rule's issues in order",
            has_document,
            issues
        ),
        cmd!(
            "process.ignore_issue",
            "Ignore This Issue",
            ["Process", "Diagram Validation"],
            None,
            "issue: whole number, the id of the issue as process.issues lists it. The issue is hidden until Show Ignored Issues is on, and a later check keeps it ignored. One undo step, Ignore Issue",
            has_issue,
            ignore_issue
        ),
        cmd!(
            "process.stop_ignoring_issue",
            "Stop Ignoring This Issue",
            ["Process", "Diagram Validation"],
            None,
            "issue: whole number, the id of an issue that was ignored on its own. An issue that is not, one whose rule is ignored instead, is refused in words. One undo step",
            has_ignored_issue,
            stop_ignoring_issue
        ),
        cmd!(
            "process.ignore_rule",
            "Ignore Rule",
            ["Process", "Diagram Validation"],
            None,
            "issue: whole number, the id of an issue, whose rule is ignored: every issue the rule raises is hidden. One undo step",
            has_issue,
            ignore_rule
        ),
        cmd!(
            "process.stop_ignoring_rule",
            "Stop Ignoring Rule",
            ["Process", "Diagram Validation"],
            None,
            "issue: whole number, the id of an issue whose rule is ignored. An issue whose rule is not ignored is refused in words. One undo step",
            has_ignored_rule,
            stop_ignoring_rule
        ),
        cmd!(
            "process.show_ignored",
            "Show Ignored Issues",
            ["Process", "Diagram Validation"],
            None,
            "on: true or false, whether the issues that are ignored are listed. A setting of the drawing, saved with it. One undo step",
            has_document,
            show_ignored
        ),
        cmd!(
            query "process.rule_sets",
            "Rules to Check",
            ["Process", "Diagram Validation"],
            None,
            "none",
            has_document,
            rule_sets_command
        ),
        cmd!(
            "process.rule_set_enable",
            "Rules to Check",
            ["Process", "Diagram Validation"],
            None,
            "rule_set: whole number, the id of the rule set as process.rule_sets lists it; enabled: true or false, whether the set is checked. One undo step, Choose Rules",
            has_document,
            rule_set_enable
        ),
        cmd!(
            "process.import_rules",
            "Import Rules",
            ["Process", "Diagram Validation"],
            None,
            "from: text, flowchart for the Flowchart Rule Set, diacraft for the DiaCraft Rule Set, bpmn for the BPMN 2.0 Rule Set, diacraft_bpmn for the DiaCraft BPMN Rule Set, the path of a drawing whose rule sets are all imported, or, in a window, drawing:<id> for the rule sets of another open drawing as it stands (the id under drawings of window.state). A set whose \
             universal name the drawing holds replaces it, so the same import twice leaves one set. Answers {imported, rule_sets}. One undo step",
            has_document,
            import_rules
        ),
        cmd!(
            query "process.issue_shapes",
            "Issue Shapes",
            ["Process", "Diagram Validation"],
            None,
            "issue: whole number, the id of an issue. Answers {page, shape, shapes}: the page and the shape of the issue and the shapes its \
             fix works on, which for an overlapping shape are the shape and every shape it overlaps and for a doubled one the shapes of its group, as the page stands, in the page's order",
            has_issue,
            issue_shapes
        ),
    ]
}

// ------------------------------------------------------------------------------------------------------------ enablement

/// The drawing holds an issue a person can act on: one of an active rule set, or one whose rule the drawing no longer holds.
fn has_issue(s: &Session) -> std::result::Result<(), String> {
    let doc = s.document().ok_or_else(|| "no document open".to_owned())?;
    if doc.validation.issues.is_empty() {
        return Err("the drawing has no issue".to_owned());
    }
    Ok(())
}

fn has_ignored_issue(s: &Session) -> std::result::Result<(), String> {
    has_issue(s)?;
    let doc = s.document().ok_or_else(|| "no document open".to_owned())?;
    if doc.validation.issues.iter().any(|i| i.ignored) { Ok(()) } else { Err("no issue is ignored on its own".to_owned()) }
}

fn has_ignored_rule(s: &Session) -> std::result::Result<(), String> {
    has_issue(s)?;
    let doc = s.document().ok_or_else(|| "no document open".to_owned())?;
    let v = &doc.validation;
    let rules = Rules::of(v);
    if v.issues.iter().any(|i| rules.ignored(i)) { Ok(()) } else { Err("no rule is ignored".to_owned()) }
}

// ------------------------------------------------------------------------------------------------------------ the answers

/// The ids of the shapes of a page, nested ones too: what an issue's shape is looked for in.
fn ids_of_page(doc: &Document, page: u32) -> Option<HashSet<u32>> {
    let p = doc.page(page)?;
    let mut ids = HashSet::new();
    let mut stack: Vec<(&diacraft_doc::ShapeList, usize, usize)> = vec![(&p.shapes, 0, 1)];
    let mut seen = 0_usize;
    while let Some((list, at, depth)) = stack.pop() {
        let Some(shape) = list.get(at) else { continue };
        seen += 1;
        if seen > diacraft_doc::MAX_SHAPES_PER_PAGE {
            break;
        }
        stack.push((list, at + 1, depth));
        if !shape.del {
            ids.insert(shape.id);
        }
        if depth < diacraft_doc::MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0, depth + 1));
        }
    }
    Some(ids)
}

/// One issue as the answers give it.
fn issue_json(doc: &Document, rules: &Rules<'_>, issue: &Issue, pages: &mut HashMap<u32, Option<HashSet<u32>>>, offers: &mut Offers<'_>) -> Value {
    let found = rules.of_issue(issue);
    let rule_ignored = found.is_some_and(|(_, r)| r.ignored);
    let ignored_by = if issue.ignored {
        json!("issue")
    } else if rule_ignored {
        json!("rule")
    } else {
        Value::Null
    };
    let note = match (found, issue.page, issue.shape) {
        (None, ..) => Some(crate::said!("not checked by DiaCraft")),
        (Some(_), Some(page), shape) => match pages.entry(page).or_insert_with(|| ids_of_page(doc, page)) {
            None => Some("page not found"),
            Some(ids) => match shape {
                Some(shape) if !ids.contains(&shape) => Some(validate::SHAPE_NOT_FOUND),
                _ => None,
            },
        },
        _ => None,
    };
    json!({
        "id": issue.id,
        "rule_set": issue.rule_set,
        "rule": issue.rule,
        "name_u": found.map(|(_, r)| &*r.name_u),
        "category": found.map(|(_, r)| &*r.category),
        "description": found.map(|(_, r)| &*r.description),
        "page": issue.page,
        "shape": issue.shape,
        "ignored": issue.ignored || rule_ignored,
        "ignored_by": ignored_by,
        "note": note,
        "fix": found.and_then(|(s, r)| offers.of(s, r, issue)),
    })
}

/// The issues a person sees, in the pane's order: those of the active rule sets, and the ones whose rule the drawing no longer holds. Ignored ones only when `with_ignored`.
fn listed(doc: &Document, rules: &Rules<'_>, with_ignored: bool) -> Vec<Value> {
    let mut pages: HashMap<u32, Option<HashSet<u32>>> = HashMap::new();
    let mut offers = Offers::new(doc);
    doc.validation
        .issues
        .iter()
        .filter(|i| rules.active(i))
        .filter(|i| with_ignored || !(i.ignored || rules.ignored(i)))
        .map(|i| issue_json(doc, rules, i, &mut pages, &mut offers))
        .collect()
}

fn count_ignored(doc: &Document, rules: &Rules<'_>) -> usize {
    doc.validation.issues.iter().filter(|i| rules.active(i)).filter(|i| i.ignored || rules.ignored(i)).count()
}

/// How many issues a person sees in the pane, `None` for a drawing that was never checked.
pub(super) fn open_issues(doc: &Document) -> Option<usize> {
    doc.validation.last_validated()?;
    let rules = Rules::of(&doc.validation);
    Some(doc.validation.issues.iter().filter(|issue| rules.active(issue) && !issue.ignored && !rules.ignored(issue)).count())
}

/// How many issues each rule has, by rule set and rule: one pass over the issues, however many rules there are.
fn issues_by_rule(issues: &[Arc<Issue>]) -> HashMap<(u32, u32), usize> {
    let mut counts = HashMap::new();
    for issue in issues {
        crate::tally::core::issue_looked_at();
        *counts.entry((issue.rule_set, issue.rule)).or_insert(0) += 1;
    }
    counts
}

/// The name a rule set is listed under: its own, or its universal name where it has none, as the reference application's sets have none.
fn listed_name(set_name: &str, name_u: &str) -> String {
    if set_name.is_empty() { name_u.to_owned() } else { set_name.to_owned() }
}

fn rule_set_json(set: &RuleSet, counts: &HashMap<(u32, u32), usize>) -> Value {
    let rules: Vec<Value> = set
        .rules
        .iter()
        .map(|r| {
            let (runs, why) = match validate::how_it_runs(set, r) {
                Runs::Expressions | Runs::Code(_) => (true, None),
                Runs::No(why) => (false, Some(why)),
            };
            json!({
                "id": r.id, "name_u": &*r.name_u, "category": &*r.category, "description": &*r.description, "target": r.target, "ignored": r.ignored,
                "filter": &*r.filter, "test": &*r.test, "runs": runs, "why": why,
                "issues": counts.get(&(set.id, r.id)).copied().unwrap_or(0),
            })
        })
        .collect();
    json!({
        "id": set.id, "name": listed_name(&set.name, &set.name_u), "name_u": &*set.name_u, "description": &*set.description, "enabled": set.enabled, "hidden": set.hidden(), "rules": rules,
    })
}

fn rule_sets_answer(doc: &Document, only_active: bool) -> Vec<Value> {
    let v = &doc.validation;
    let counts = issues_by_rule(&v.issues);
    v.rule_sets.iter().filter(|s| !only_active || s.enabled).map(|s| rule_set_json(s, &counts)).collect()
}

// ------------------------------------------------------------------------------------------------------------ the commands

fn refused(cmd: &str, e: &diacraft_doc::ValidationError) -> EngineError {
    use diacraft_doc::ValidationError as E;
    match e {
        E::TooManyRuleSets | E::TooManyRules | E::TooManyIssues | E::TextTooLong | E::TotalTextTooLong | E::IdsExhausted => {
            failed(cmd, e.to_string())
        }
        E::DuplicateRuleSetId(_) | E::DuplicateRuleId { .. } | E::DuplicateIssueId(_) => failed(cmd, e.to_string()),
    }
}

fn check_diagram(s: &mut Session, _: &Value) -> Result<Value> {
    const ID: &str = "process.check_diagram";
    let now = s.now();
    let (checked, imported) = s.edit("Check Diagram", |doc| {
        let mut imported = false;
        if !doc.validation.rule_sets.iter().any(|set| set.enabled) {
            Arc::make_mut(&mut doc.validation).import_rule_set(rule_sets::diacraft()).map_err(|e| refused(ID, &e))?;
            imported = true;
        }
        let checked = validate::run(doc, now);
        // The check never makes more than the model holds, but a file may already hold nearly all it can.
        checked.validation.check().map_err(|e| refused(ID, &e))?;
        doc.validation = Arc::new(checked.validation.clone());
        Ok((checked, imported))
    })?;
    let doc = s.document_or(ID)?;
    let mut notes = checked.notes.clone();
    if imported {
        // i18n: A rule set is a named group of rules that a diagram is checked against.
        notes.insert(0, crate::said!("this drawing had no active rule set, so the DiaCraft Rule Set was imported and checked").to_owned());
    }
    // First of all, at every check while the bytes are there: the rules DiaCraft could not read were not used.
    if doc.holds_unread_rules() {
        notes.insert(0, validate::UNREAD_RULES.to_owned());
    }
    let rules = Rules::of(&doc.validation);
    let hidden = count_ignored(doc, &rules);
    let shown = listed(doc, &rules, false).len();
    Ok(json!({
        "issues": shown,
        "ignored": hidden,
        "checked_targets": checked.targets,
        "cut": checked.cut.is_some(),
        "cut_reason": checked.cut.map(validate::Cut::words),
        "notes": notes,
        "rule_sets": rule_sets_answer(doc, true),
        "imported": imported,
        "last_validated": doc.validation.last_validated(),
    }))
}

fn issues(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.issues";
    let doc = s.document_or(ID)?;
    let with_ignored = optional_bool(p, "show_ignored", ID)?.unwrap_or_else(|| doc.validation.show_ignored());
    let rules = Rules::of(&doc.validation);
    Ok(json!({
        "issues": listed(doc, &rules, with_ignored),
        "ignored": count_ignored(doc, &rules),
        "show_ignored": with_ignored,
        "last_validated": doc.validation.last_validated(),
        "rule_sets_active": doc.validation.rule_sets.iter().any(|set| set.enabled),
        "unread_rules": doc.holds_unread_rules(),
    }))
}

/// The position of the issue `id` in the list, or the refusal that says there is none.
fn find_issue(v: &Validation, id: u32, cmd: &str) -> Result<usize> {
    v.issues.iter().position(|i| i.id == id).ok_or_else(|| bad(cmd, format!("no issue has id {id}")))
}

/// Sets `Ignored` of an issue.
fn set_issue_ignored(s: &mut Session, label: &str, cmd: &str, id: u32, on: bool) -> Result<Value> {
    let changed = s.edit_if(label, |doc| {
        let at = find_issue(&doc.validation, id, cmd)?;
        let current = doc.validation.issues.get(at).map(|i| i.ignored);
        if on == current.unwrap_or(on) {
            if !on {
                return Err(bad(cmd, format!("issue {id} is not ignored on its own")));
            }
            return Ok((false, false));
        }
        if let Some(slot) = Arc::make_mut(&mut doc.validation).issues.get_mut(at) {
            Arc::make_mut(slot).ignored = on;
        }
        Ok((true, true))
    })?;
    Ok(json!({"issue": id, "ignored": on, "changed": changed}))
}

fn ignore_issue(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.ignore_issue";
    let id = required_u32(p, "issue", ID)?;
    set_issue_ignored(s, crate::step!("Ignore Issue"), ID, id, true)
}

fn stop_ignoring_issue(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.stop_ignoring_issue";
    let id = required_u32(p, "issue", ID)?;
    set_issue_ignored(s, crate::step!("Stop Ignoring Issue"), ID, id, false)
}

/// Sets `Ignored` of the rule of an issue.
fn set_rule_ignored(s: &mut Session, label: &str, cmd: &str, id: u32, on: bool) -> Result<Value> {
    let changed = s.edit_if(label, |doc| {
        let at = find_issue(&doc.validation, id, cmd)?;
        let Some((set_id, rule_id)) = doc.validation.issues.get(at).map(|i| (i.rule_set, i.rule)) else { return Ok((false, false)) };
        let Some(rule) = doc.validation.rule(set_id, rule_id) else {
            return Err(failed(cmd, format!("the rule of issue {id} is not in this drawing")));
        };
        if rule.ignored == on {
            if !on {
                return Err(bad(cmd, format!("the rule of issue {id} is not ignored")));
            }
            return Ok((false, false));
        }
        let v = Arc::make_mut(&mut doc.validation);
        if let Some(set) = v.rule_sets.iter_mut().find(|s| s.id == set_id) {
            let set = Arc::make_mut(set);
            if let Some(r) = set.rules.iter_mut().find(|r| r.id == rule_id) {
                r.ignored = on;
            }
        }
        Ok((true, true))
    })?;
    Ok(json!({"issue": id, "rule_ignored": on, "changed": changed}))
}

fn ignore_rule(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.ignore_rule";
    let id = required_u32(p, "issue", ID)?;
    set_rule_ignored(s, "Ignore Rule", ID, id, true)
}

fn stop_ignoring_rule(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.stop_ignoring_rule";
    let id = required_u32(p, "issue", ID)?;
    set_rule_ignored(s, "Stop Ignoring Rule", ID, id, false)
}

fn show_ignored(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.show_ignored";
    let on = optional_bool(p, "on", ID)?.ok_or_else(|| bad(ID, "missing `on`"))?;
    let changed = s.edit_if("Show Ignored Issues", |doc| {
        if doc.validation.show_ignored() == on {
            return Ok((false, false));
        }
        Arc::make_mut(&mut doc.validation).properties_mut().show_ignored = Some(on);
        Ok((true, true))
    })?;
    Ok(json!({"show_ignored": on, "changed": changed}))
}

fn rule_sets_command(s: &mut Session, _: &Value) -> Result<Value> {
    let doc = s.document_or("process.rule_sets")?;
    Ok(json!({"rule_sets": rule_sets_answer(doc, false), "unread_rules": doc.holds_unread_rules()}))
}

fn rule_set_enable(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.rule_set_enable";
    let id = required_u32(p, "rule_set", ID)?;
    let on = optional_bool(p, "enabled", ID)?.ok_or_else(|| bad(ID, "missing `enabled`"))?;
    let changed = s.edit_if("Choose Rules", |doc| {
        // i18n: A rule set is a named group of rules that a diagram is checked against.
        let Some(current) = doc.validation.rule_set(id).map(|set| set.enabled) else { return Err(bad(ID, format!("no rule set has id {id}"))) };
        if current == on {
            return Ok((false, false));
        }
        if let Some(set) = Arc::make_mut(&mut doc.validation).rule_sets.iter_mut().find(|s| s.id == id) {
            Arc::make_mut(set).enabled = on;
        }
        Ok((true, true))
    })?;
    Ok(json!({"rule_set": id, "enabled": on, "changed": changed}))
}

/// The rule sets a drawing on disk holds, all of them.
fn sets_of_file(s: &Session, path: &str, cmd: &str) -> Result<Vec<RuleSet>> {
    let mut other = Session::with_budget(s.budget().clone());
    other
        .execute("file.open", &json!({"path": path}))
        // i18n: A rule set is a named group of rules that a diagram is checked against.
        .map_err(|e| failed(cmd, format!("the drawing could not be opened to take its rule sets: {e}")))?;
    other.rule_sets_offered()
}

fn import_rules(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.import_rules";
    let from = required_text(p, "from", ID)?;
    if let Some(shipped) = rule_sets::shipped().iter().find(|set| set.word == from) {
        return s.import_rule_sets(vec![(shipped.make)()]);
    }
    // Only the window knows its open drawings, and it takes their sets itself (`Session::import_rule_sets`).
    if from.starts_with("drawing:") {
        // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
        return Err(failed(ID, "only a window has open drawings: send process.import_rules on its own to the window, or give the path of a drawing"));
    }
    let sets = sets_of_file(s, from, ID)?;
    s.import_rule_sets(sets)
}

/// The one step of `process.import_rules` and [`Session::import_rule_sets`]: the sets put into the drawing, and what the command answers.
pub(crate) fn import_sets(s: &mut Session, sets: Vec<RuleSet>) -> Result<Value> {
    const ID: &str = "process.import_rules";
    let ids = s.edit("Import Rules", |doc| {
        let v = Arc::make_mut(&mut doc.validation);
        let mut ids = Vec::new();
        for set in sets {
            let name_u = set.name_u.clone();
            let name = listed_name(&set.name, &set.name_u);
            let id = v.import_rule_set(set).map_err(|e| refused(ID, &e))?;
            ids.push(json!({"id": id, "name_u": &*name_u, "name": name}));
        }
        Ok(ids)
    })?;
    let doc = s.document_or(ID)?;
    Ok(json!({"imported": ids, "rule_sets": rule_sets_answer(doc, false)}))
}

fn issue_shapes(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.issue_shapes";
    let id = required_u32(p, "issue", ID)?;
    let doc = s.document_or(ID)?;
    let at = find_issue(&doc.validation, id, ID)?;
    let Some(issue) = doc.validation.issues.get(at) else { return Err(bad(ID, format!("no issue has id {id}"))) };
    let mut shapes: Vec<u32> = Vec::new();
    if let (Some(page), Some(shape)) = (issue.page, issue.shape) {
        let served =
            doc.validation.rule_set(issue.rule_set).and_then(|set| doc.validation.rule(issue.rule_set, issue.rule).and_then(|r| Served::of(set, r)));
        shapes.push(shape);
        if let Some(served) = served {
            let with = served.found_with(doc, page, shape);
            // In the page's order: the shape and those the rule finds with it, each once.
            let mut ordered: Vec<u32> = Vec::new();
            if let Some(p) = doc.page(page) {
                for sh in p.shapes.iter() {
                    if sh.id == shape || with.contains(&sh.id) {
                        ordered.push(sh.id);
                    }
                }
            }
            if !ordered.is_empty() {
                shapes = ordered;
            }
        }
    }
    Ok(json!({"page": issue.page, "shape": issue.shape, "shapes": shapes}))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/diagrams/process/tests.rs"]
mod tests;
