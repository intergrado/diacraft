//! **The menu rows and the drop dialog of a master**: the stencil index holds them as data (the generator writes what the family's catalogue
//! declares), and the handlers a row runs are found here by their keys. A key the program does not know leaves its row with no effect.

use std::collections::{HashMap, HashSet};

use super::{bpmn, charts, dims, extras, fittings, kinds, org, parking, poly_line, smart_roads, sticky, todo, topics};
use crate::draw::actions::{Behaviour, Bound, Dialog, Handler, Literal, Local, Maker, RowBehaviour, Teller};
use crate::draw::{floorplan, off_page, plumbing};
use crate::schedule::{gantt, timeline};
use crate::stencil::{ActionRow, MasterSpec, index};

/// Every handler a row of a built-in master's menu runs.
pub(super) static HANDLERS: &[Handler] = &[
    floorplan::FLIP_WALL,
    floorplan::ADD_DIMENSION,
    floorplan::AUTO_SIZE,
    floorplan::UNION,
    floorplan::SUBTRACT,
    floorplan::INTERSECT,
    plumbing::TURN,
    fittings::LET_GO,
    gantt::LINK,
    gantt::UNLINK,
    gantt::OUTDENT,
    gantt::INDENT,
    gantt::NEW_TASK,
    gantt::DELETE_TASK,
    gantt::SCROLL_TO_TASK,
    gantt::SCROLL_TO_START,
    gantt::SCROLL_TO_FINISH,
    gantt::SCROLL_LEFT,
    gantt::SCROLL_RIGHT,
    timeline::SYNCHRONISE,
    bpmn::EXCLUSIVE_DATA,
    bpmn::EXCLUSIVE_DATA_MARKER,
    bpmn::EXCLUSIVE_EVENT,
    bpmn::ACTIVITY_TASK,
    bpmn::ACTIVITY_SUB_PROCESS,
    extras::STRAIGHTEN_BOW,
    extras::STRAIGHTEN_WAVES,
    extras::EVEN_EXTENSIONS,
    org::DELETE_PICTURE,
    org::HIDE_PICTURE,
    sticky::RESTORE_COLOUR,
    topics::ADD_SUBTOPIC,
    topics::ADD_PEER,
    topics::NEXT_OUTLINE,
    dims::SET_PAGE_DEFAULT,
    dims::REVERT_TO_PAGE_DEFAULT,
    dims::RESET_TEXT_POSITION,
    charts::ADD_ONE_PER_CENT,
    todo::CHANGE_BULLETS,
    parking::ENCLOSE,
    smart_roads::CLASS_0,
    smart_roads::CLASS_1,
    smart_roads::CLASS_2,
    smart_roads::CLASS_3,
    smart_roads::CLASS_4,
    poly_line::ADD_POINT,
    poly_line::REMOVE_POINT,
    kinds::UML_AGGREGATION,
    kinds::UML_ASSOCIATION,
    kinds::UML_COMPOSITION,
    kinds::UML_DEPENDENCY,
    kinds::UML_DIRECTED,
    kinds::UML_INHERITANCE,
    kinds::UML_REALIZATION,
    kinds::UC_ASSOCIATION,
    kinds::UC_DEPENDENCY,
    kinds::UC_EXTEND,
    kinds::UC_GENERALIZATION,
    kinds::UC_INCLUDE,
    kinds::MESSAGE_ASYNC,
    kinds::MESSAGE_CALL,
    kinds::MESSAGE_RETURN,
    kinds::CROWS_BEGIN_DEFAULT,
    kinds::CROWS_BEGIN_ZERO_MANY,
    kinds::CROWS_BEGIN_ONE_MANY,
    kinds::CROWS_BEGIN_ONE,
    kinds::CROWS_BEGIN_ZERO_ONE,
    kinds::CROWS_END_DEFAULT,
    kinds::CROWS_END_ZERO_MANY,
    kinds::CROWS_END_ONE_MANY,
    kinds::CROWS_END_ONE,
    kinds::CROWS_END_ZERO_ONE,
    kinds::UB_BEGIN_AGGREGATION,
    kinds::UB_BEGIN_ASSOCIATION,
    kinds::UB_BEGIN_COMPOSITION,
    kinds::UB_BEGIN_DEPENDENCY,
    kinds::UB_BEGIN_INHERITANCE,
    kinds::UB_END_AGGREGATION,
    kinds::UB_END_ASSOCIATION,
    kinds::UB_END_COMPOSITION,
    kinds::UB_END_DEPENDENCY,
    kinds::UB_END_INHERITANCE,
];

/// Every handler a row runs that has words for the answer.
pub(super) static TELLERS: &[Teller] = &[fittings::JOIN_NEAREST, fittings::NEXT_END];

/// Every handler a row runs that makes shapes.
pub(super) static MAKERS: &[Maker] =
    &[org::TO_EXECUTIVE, org::TO_MANAGER, org::TO_POSITION, org::TO_ASSISTANT, org::TO_CONSULTANT, org::TO_VACANCY, org::TO_STAFF];

/// The declarations of the index, by the master's id.
static DECLARED: index::Made<HashMap<&'static str, Declaration>> = index::Made::new();

/// The row lists of the Shape Data dialogs, each held once for the life of the program (the index says which, and it says no more of them than it holds).
#[derive(Default)]
struct Lists(HashSet<&'static [&'static str]>);

/// What one master declares: the rows of its menu that have an effect, and the dialog of its drop.
type Declaration = (Vec<RowBehaviour>, Option<Dialog>);

impl Lists {
    fn held(&mut self, rows: &'static [String]) -> &'static [&'static str] {
        let named: Vec<&'static str> = rows.iter().map(String::as_str).collect();
        if let Some(held) = self.0.get(named.as_slice()) {
            return held;
        }
        let held: &'static [&'static str] = Box::leak(named.into_boxed_slice());
        self.0.insert(held);
        held
    }
}

fn local(cell: &'static index::Local) -> Local {
    if cell.property { Local::Prop(&cell.name) } else { Local::User(&cell.name) }
}

fn literal(value: &'static index::Written) -> Literal {
    match value {
        index::Written::Number(n) => Literal::Number(*n),
        index::Written::Bool(on) => Literal::Bool(*on),
        index::Written::Text(text) => Literal::Text(text),
    }
}

fn dialog(opens: &'static index::Opens, lists: &mut Lists) -> Dialog {
    match opens {
        index::Opens::Data(rows) => Dialog::ShapeData(lists.held(rows)),
        index::Opens::Ends => Dialog::LineEnds,
        index::Opens::Own(name) => Dialog::Own(name),
    }
}

fn behaviour(does: &'static index::Does, lists: &mut Lists) -> Option<Behaviour> {
    Some(match does {
        index::Does::Size => Behaviour::RestoreDefaultSize,
        index::Does::Choose { cell, value } => Behaviour::Choose { cell: local(cell), value: literal(value) },
        index::Does::Toggle { cell } => Behaviour::Toggle { cell: local(cell) },
        index::Does::Step { cell, by, low, top, wrap } => {
            let high = match top {
                index::Top::Fixed(n) => Bound::Fixed(*n),
                index::Top::Of(other) => Bound::Cell(local(other)),
            };
            Behaviour::Step { cell: local(cell), by: *by, low: *low, high, wrap: *wrap }
        }
        index::Does::Open(opens) => Behaviour::Open(dialog(opens, lists)),
        index::Does::Run(key) => match HANDLERS.iter().find(|handler| handler.key == key) {
            Some(handler) => Behaviour::Run(*handler),
            None => Behaviour::Tell(*TELLERS.iter().find(|teller| teller.key == key)?),
        },
        index::Does::Make(key) => Behaviour::Make(*MAKERS.iter().find(|maker| maker.key == key)?),
    })
}

/// The declarations of the index, read once: only the masters that declare something are held.
fn read_index() -> HashMap<&'static str, Declaration> {
    let mut lists = Lists::default();
    let mut declared = HashMap::new();
    for master in index::records().unwrap_or_default().iter().flat_map(|stencil| stencil.masters.iter()) {
        if master.actions.is_empty() && master.on_drop.is_none() {
            continue;
        }
        let rows = master.actions.iter().filter_map(|action| {
            let Some(behaviour) = behaviour(&action.does, &mut lists) else {
                log::warn!("the row {} of {} names a handler the program does not hold", action.row, master.id);
                return None;
            };
            Some(RowBehaviour { row: &action.row, behaviour, formula: action.formula.as_deref() })
        });
        let rows: Vec<RowBehaviour> = rows.collect();
        let on_drop = master.on_drop.as_ref().map(|opens| dialog(opens, &mut lists));
        declared.entry(master.id.as_str()).or_insert((rows, on_drop));
    }
    declared
}

/// What the family's catalogue declares of `spec`, where the catalogue has no index: the rows of its menu that have an effect (`ActionRow::does`, each with the `Action` formula the
/// master writes in the row) and the dialog of its drop (`Catalog::on_drop`).
fn from_tables(spec: &MasterSpec) -> Declaration {
    let Some(catalog) = spec.catalog() else { return (Vec::new(), None) };
    let declared = |row: &'static ActionRow| row.does.map(|behaviour| RowBehaviour { row: row.row, behaviour, formula: row.action });
    (catalog.actions.iter().filter_map(declared).collect(), catalog.on_drop)
}

/// What the master `spec` declares: the rows of its menu that have an effect and the dialog of its drop. The drop of an off-page reference asks for its dialog by the one list of those masters
/// (`off_page::REFERENCES`), whatever the family's tables say of them.
pub(crate) fn declaration(spec: &MasterSpec) -> Declaration {
    let (rows, on_drop) = if super::indexed() { DECLARED.get(read_index).get(spec.id).cloned().unwrap_or_default() } else { from_tables(spec) };
    let reference = off_page::REFERENCES.contains(&spec.id).then_some(Dialog::Own(off_page::DIALOG));
    (rows, reference.or(on_drop))
}
