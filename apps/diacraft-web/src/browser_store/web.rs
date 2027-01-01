//! The browser's database (IndexedDB) behind [`PageDatabase`], on `wasm32` only. Nothing here may panic: a browser call that fails is matched, and the failure is its call's answer.
//!
//! One connection serves the page, opened at the first call; until it is open the calls wait in a list. **Only a change makes the database**: a read or a list that finds none has the browser
//! undo the making, and answers that nothing is there. A page that has no database, is refused it, or hears nothing in a minute is refused for the rest of the visit, and so is one that a
//! newer DiaCraft in another tab asks to let go of it (`versionchange`); an older tab that holds it back (`blocked`) is waited for that minute. A connection that the browser ends itself
//! (`close`, as when the person clears the site's data) is opened anew by the next call. A change is answered when its transaction is complete and not when its requests have succeeded: a full disk
//! shows when the transaction is aborted.

use std::cell::RefCell;
use std::sync::mpsc::{Receiver, channel};

use diacraft_ui_egui::StoreRefusal;
use js_sys::{Array, JsString, Object, Reflect, Uint8Array};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast as _, JsValue};
use web_sys::{DomException, Event, IdbDatabase, IdbOpenDbRequest, IdbRequest, IdbTransaction, IdbTransactionMode, IdbVersionChangeEvent};

use super::{
    DATABASE, Field, Form, Kind, MOST_LISTED, OTHER_FORM, PageDatabase, Record, STORES, Step, VERSION, judge, judge_opening, missing_stores,
    unreadable,
};
use crate::files::web::call;
use crate::web::{describe, wake};

/// The longest the page waits for the database to open, by its own timer. The first opening for a site took up to 18 seconds on a busy disk, and nothing on the page stands still meanwhile.
const OPEN_WAIT_MS: i32 = 60_000;

/// The most UTF-16 units of a text field that is read into the program.
const MOST_TEXT: u32 = 1 << 24;

/// Why a record is not read when the program has no room for its bytes.
const NO_ROOM: &str = "does not fit in the memory";

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// The browser's database for the page. It holds nothing of the browser's: the connection is the page's, and there is one.
pub struct WebDatabase {
    ctx: egui::Context,
    /// Called after each answer, once it is on its channel.
    then: fn(),
}

/// The page's connection, and the handlers that must live as long as it does.
#[derive(Default)]
struct State {
    link: Link,
    /// How many open requests there have been: what an earlier one still says is not heard.
    attempt: u32,
    /// The making of the database was undone by this page: the open request fails, and that is no refusal.
    is_undone: bool,
    /// The handler of the events of the open request.
    opening: Option<Closure<dyn FnMut(Event)>>,
    /// The handler of `versionchange` of the connection.
    version_change: Option<Closure<dyn FnMut(IdbVersionChangeEvent)>>,
    /// The handler of `close` of the connection.
    closed: Option<Closure<dyn FnMut(Event)>>,
}

/// Where the connection stands.
#[derive(Default)]
enum Link {
    /// There is no connection: nothing has been asked of the database, or it was not there, or the browser ended the connection.
    #[default]
    NotAsked,
    /// The open request has not answered: these calls wait for it.
    Opening(Vec<Call>),
    Open(IdbDatabase),
    /// There is no database for the rest of the visit.
    Refused,
}

/// What a call does, given where the connection stands.
enum Turn {
    Open,
    Wait,
    Run(IdbDatabase, Job),
    Refuse(Job),
}

/// A call on the database.
struct Call {
    /// It needs the database, and makes one that is not there.
    makes: bool,
    job: Job,
}

/// Why a call is not given the database.
enum NoDatabase {
    /// It is not there, and the call does not make it.
    NotThere,
    Refused(StoreRefusal),
}

/// A step as the browser takes it: every value made before the transaction is, so that a value that cannot be made leaves no part of the change behind.
struct Asked {
    store: &'static str,
    key: JsValue,
    /// What a put keeps; `None` for a delete.
    value: Option<JsValue>,
}

/// A call that waits for the connection: it is given the database, or why there is none.
type Job = Box<dyn FnOnce(Result<&IdbDatabase, NoDatabase>)>;

/// What a listing answers.
type Listed = Result<Vec<(String, Record)>, StoreRefusal>;

impl WebDatabase {
    /// The page's database, which calls `then` and asks `ctx` for a frame after each answer. Nothing is opened until the first call.
    pub fn new(ctx: &egui::Context, then: fn()) -> WebDatabase {
        WebDatabase { ctx: ctx.clone(), then }
    }

    /// The channel of a call, and what puts the answer there and wakes the window.
    fn reply<T: 'static>(&self) -> (Receiver<T>, impl FnOnce(T) + 'static) {
        let (sender, receiver) = channel();
        let (ctx, then) = (self.ctx.clone(), self.then);
        (receiver, move |answer| {
            // The caller may have dropped the channel: the answer is then for nobody.
            let _ = sender.send(answer);
            then();
            wake(Some(ctx));
        })
    }
}

impl PageDatabase for WebDatabase {
    fn prepare(&self) {
        with_database(true, Box::new(|_| {}));
    }

    fn change(&self, steps: Vec<Step>) -> Receiver<Result<(), StoreRefusal>> {
        let (receiver, reply) = self.reply();
        if steps.is_empty() {
            // The browser refuses a transaction over no store.
            reply(Ok(()));
        } else {
            with_database(
                true,
                Box::new(move |database| match database {
                    Ok(database) => change_in(database, &steps, reply),
                    Err(NoDatabase::Refused(refusal)) => reply(Err(refusal)),
                    Err(NoDatabase::NotThere) => reply(Err(StoreRefusal::Forbidden)),
                }),
            );
        }
        receiver
    }

    fn read(&self, store: &'static str, key: &str, form: Form) -> Receiver<Result<Option<Record>, StoreRefusal>> {
        let (receiver, reply) = self.reply();
        let key = key.to_owned();
        with_database(
            false,
            Box::new(move |database| match database {
                Ok(database) => read_in(database, store, key, form, reply),
                Err(NoDatabase::Refused(refusal)) => reply(Err(refusal)),
                Err(NoDatabase::NotThere) => reply(Ok(None)),
            }),
        );
        receiver
    }

    fn list(&self, store: &'static str, most: usize, form: Form) -> Receiver<Listed> {
        let (receiver, reply) = self.reply();
        let most = u32::try_from(most.min(MOST_LISTED)).unwrap_or_default();
        if most == 0 {
            // The browser reads a limit of 0 as none.
            reply(Ok(Vec::new()));
        } else {
            with_database(
                false,
                Box::new(move |database| match database {
                    Ok(database) => list_in(database, store, most, form, reply),
                    Err(NoDatabase::Refused(refusal)) => reply(Err(refusal)),
                    Err(NoDatabase::NotThere) => reply(Ok(Vec::new())),
                }),
            );
        }
        receiver
    }
}

/// Runs `f` on the page's state. `f` never calls anything that reaches the state again.
fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    // A state that is in use (a call inside a call) is left alone and the work is dropped: the page has one thread, so this is a bug that must not abort.
    STATE.with(|state| state.try_borrow_mut().ok().map(|mut state| f(&mut state)))
}

/// Gives `job` the database: now when it is open or refused, else when the open request answers. The first call opens it, and one that `makes` it has it made where it is not there.
fn with_database(makes: bool, job: Job) {
    let turn = with(|state| match std::mem::take(&mut state.link) {
        Link::NotAsked => {
            state.link = Link::Opening(vec![Call { makes, job }]);
            Turn::Open
        }
        Link::Opening(mut waiting) => {
            waiting.push(Call { makes, job });
            state.link = Link::Opening(waiting);
            Turn::Wait
        }
        Link::Open(database) => {
            state.link = Link::Open(database.clone());
            Turn::Run(database, job)
        }
        Link::Refused => {
            state.link = Link::Refused;
            Turn::Refuse(job)
        }
    });
    match turn {
        Some(Turn::Open) => open(),
        Some(Turn::Run(database, job)) => job(Ok(&database)),
        Some(Turn::Refuse(job)) => job(Err(NoDatabase::Refused(StoreRefusal::Forbidden))),
        // A call whose channel is dropped here reads as a closed one.
        Some(Turn::Wait) | None => {}
    }
}

/// Asks for the database, and gives the request [`OPEN_WAIT_MS`].
fn open() {
    let attempt = with(|state| {
        state.attempt = state.attempt.wrapping_add(1);
        state.attempt
    })
    .unwrap_or_default();
    let Some(factory) = web_sys::window().and_then(|window| window.indexed_db().ok().flatten()) else {
        give_up(&StoreRefusal::Forbidden);
        return;
    };
    let request = match factory.open_with_u32(DATABASE, VERSION) {
        Ok(request) => request,
        Err(e) => {
            give_up(&opening_refusal(&e));
            return;
        }
    };
    let watched = request.clone();
    let handler = Closure::<dyn FnMut(Event)>::new(move |event: Event| on_open_event(&watched, attempt, &event));
    let function = handler.as_ref().unchecked_ref();
    request.set_onupgradeneeded(Some(function));
    request.set_onsuccess(Some(function));
    request.set_onerror(Some(function));
    let _ = with(|state| state.opening = Some(handler));
    // A timer that fired and finds the database open or refused, or a later request on its way, does nothing.
    let late = Closure::once_into_js(move || {
        if is_latest(attempt) {
            give_up(&StoreRefusal::Forbidden);
        }
    });
    let timer = web_sys::window().map(|window| window.set_timeout_with_callback_and_timeout_and_arguments_0(late.unchecked_ref(), OPEN_WAIT_MS));
    if !matches!(timer, Some(Ok(_))) {
        give_up(&StoreRefusal::Forbidden);
    }
}

fn is_latest(attempt: u32) -> bool {
    with(|state| state.attempt) == Some(attempt)
}

fn on_open_event(request: &IdbOpenDbRequest, attempt: u32, event: &Event) {
    match event.type_().as_str() {
        "upgradeneeded" => {
            let is_new = event.dyn_ref::<IdbVersionChangeEvent>().is_some_and(|event| event.old_version() == 0.0);
            upgrade(request, is_new && !is_wanted());
        }
        "success" => opened(request, attempt),
        _ => {
            // The page answers for the error itself: the browser need not report it.
            event.prevent_default();
            if !is_latest(attempt) {
                return;
            }
            if with(|state| std::mem::take(&mut state.is_undone)) == Some(true) {
                not_there();
                return;
            }
            let refusal = match request.error() {
                Ok(Some(e)) => judge_opening(&e.name(), &e.message()),
                _ => StoreRefusal::Forbidden,
            };
            give_up(&refusal);
        }
    }
}

/// Whether a call that waits needs a database, and has one made that is not there.
fn is_wanted() -> bool {
    with(|state| matches!(&state.link, Link::Opening(waiting) if waiting.iter().any(|call| call.makes))).unwrap_or(false)
}

/// The database is not there, and its making was undone: the calls that only look are told so. One that needs it may have come meanwhile, and has it made.
fn not_there() {
    let looks = with(|state| match std::mem::take(&mut state.link) {
        Link::Opening(waiting) => {
            let (makers, looks): (Vec<Call>, Vec<Call>) = waiting.into_iter().partition(|call| call.makes);
            let is_wanted = !makers.is_empty();
            if is_wanted {
                state.link = Link::Opening(makers);
            }
            (is_wanted, looks)
        }
        other => {
            state.link = other;
            (false, Vec::new())
        }
    });
    let Some((is_wanted, looks)) = looks else { return };
    if is_wanted {
        open();
    }
    for call in looks {
        (call.job)(Err(NoDatabase::NotThere));
    }
}

/// Makes the stores that are missing. When one cannot be made the upgrade is aborted, and the request then fails: a database that lacks a store is not kept. So it is when the database `is_unwanted`: it was
/// not there and nobody needs it, and the browser forgets it with the upgrade.
fn upgrade(request: &IdbOpenDbRequest, is_unwanted: bool) {
    if is_unwanted
        && let Some(transaction) = request.transaction()
        && transaction.abort().is_ok()
    {
        let _ = with(|state| state.is_undone = true);
        return;
    }
    let database = request.result().ok().and_then(|result| result.dyn_into::<IdbDatabase>().ok());
    let made = database.map(|database| {
        let there = database.object_store_names();
        missing_stores(STORES, |name| there.contains(name)).into_iter().try_for_each(|name| database.create_object_store(name).map(drop))
    });
    if !matches!(made, Some(Ok(())))
        && let Some(transaction) = request.transaction()
    {
        // `Err` only for a transaction that is over, which there is nothing to abort.
        let _ = transaction.abort();
    }
}

fn opened(request: &IdbOpenDbRequest, attempt: u32) {
    let Some(database) = request.result().ok().and_then(|result| result.dyn_into::<IdbDatabase>().ok()) else {
        if is_latest(attempt) {
            give_up(&StoreRefusal::Forbidden);
        }
        return;
    };
    if !is_latest(attempt) {
        database.close();
        return;
    }
    let waiting = with(|state| match std::mem::replace(&mut state.link, Link::Open(database.clone())) {
        Link::Opening(waiting) => Some(waiting),
        other => {
            state.link = other;
            None
        }
    });
    let Some(Some(waiting)) = waiting else {
        // The page gave up on this request before it answered: the connection is not used.
        database.close();
        return;
    };
    watch(&database);
    for call in waiting {
        (call.job)(Ok(&database));
    }
}

/// Refuses the database for the rest of the visit and answers the calls that wait, when the open request has not answered yet.
fn give_up(refusal: &StoreRefusal) {
    let waiting = with(|state| match std::mem::take(&mut state.link) {
        Link::Opening(waiting) => {
            state.link = Link::Refused;
            waiting
        }
        other => {
            state.link = other;
            Vec::new()
        }
    });
    for call in waiting.unwrap_or_default() {
        (call.job)(Err(NoDatabase::Refused(refusal.clone())));
    }
}

/// Lets go of the database at once when a newer DiaCraft in another tab upgrades it: that tab waits for this one. A connection that the browser ends itself is no refusal: the next call opens another.
fn watch(database: &IdbDatabase) {
    let held = database.clone();
    let handler = Closure::<dyn FnMut(IdbVersionChangeEvent)>::new(move |_: IdbVersionChangeEvent| {
        held.close();
        let _ = with(|state| state.link = Link::Refused);
    });
    database.set_onversionchange(Some(handler.as_ref().unchecked_ref()));
    let closed = Closure::<dyn FnMut(Event)>::new(|_: Event| {
        let _ = with(|state| {
            if matches!(state.link, Link::Open(_)) {
                state.link = Link::NotAsked;
            }
        });
    });
    database.set_onclose(Some(closed.as_ref().unchecked_ref()));
    let _ = with(|state| {
        state.version_change = Some(handler);
        state.closed = Some(closed);
    });
}

fn change_in(database: &IdbDatabase, steps: &[Step], done: impl FnOnce(Result<(), StoreRefusal>) + 'static) {
    match steps.iter().map(asked_of).collect::<Result<Vec<_>, _>>().and_then(|asked| transaction_of(database, &asked)) {
        Ok(transaction) => {
            when_over(&transaction, done);
            // Nothing more is asked of it: the browser need not wait for this turn of the page to end, which on a page that is being left may never be. `Err` only in a browser that has no
            // `commit`, or for a transaction that is over: it is complete, or aborted, without it.
            let _ = call(&transaction, "commit", &[]);
        }
        Err(e) => done(Err(refusal_of(&e))),
    }
}

fn asked_of(step: &Step) -> Result<Asked, JsValue> {
    Ok(match step {
        Step::Put { store, key, record } => Asked { store, key: JsValue::from_str(key), value: Some(object_of(record)?) },
        Step::Delete { store, key } => Asked { store, key: JsValue::from_str(key), value: None },
    })
}

/// A transaction with every step asked for in it. When one cannot be asked for, the transaction is aborted and none of them is there.
fn transaction_of(database: &IdbDatabase, asked: &[Asked]) -> Result<IdbTransaction, JsValue> {
    let names = Array::new();
    let mut named: Vec<&str> = Vec::new();
    for step in asked {
        if !named.contains(&step.store) {
            named.push(step.store);
            names.push(&JsValue::from_str(step.store));
        }
    }
    let transaction = database.transaction_with_str_sequence_and_mode(&names, IdbTransactionMode::Readwrite)?;
    let taken = asked.iter().try_for_each(|step| {
        let store = transaction.object_store(step.store)?;
        let request = match &step.value {
            Some(value) => store.put_with_key(value, &step.key),
            None => store.delete(&step.key),
        };
        request.map(drop)
    });
    if let Err(e) = taken {
        // `Err` only for a transaction that is over, which there is nothing to abort.
        let _ = transaction.abort();
        return Err(e);
    }
    Ok(transaction)
}

/// Answers when the transaction is over: complete, or aborted with the reason.
fn when_over(transaction: &IdbTransaction, done: impl FnOnce(Result<(), StoreRefusal>) + 'static) {
    let watched = transaction.clone();
    // A transaction ends in one of the two events, so the handler runs once and is then freed.
    let over = Closure::once_into_js(move |event: Event| {
        done(if event.type_() == "complete" { Ok(()) } else { Err(abort_reason(&watched)) });
    });
    transaction.set_oncomplete(Some(over.unchecked_ref()));
    transaction.set_onabort(Some(over.unchecked_ref()));
}

fn abort_reason(transaction: &IdbTransaction) -> StoreRefusal {
    transaction
        .error()
        .map_or_else(|| StoreRefusal::Failed("the browser stopped the transaction and gave no reason".to_owned()), |e| judge(&e.name(), &e.message()))
}

/// What an error that the browser threw means.
fn refusal_of(error: &JsValue) -> StoreRefusal {
    match error.dyn_ref::<DomException>() {
        Some(e) => judge(&e.name(), &e.message()),
        None => judge("Error", &describe(error)),
    }
}

fn opening_refusal(error: &JsValue) -> StoreRefusal {
    match error.dyn_ref::<DomException>() {
        Some(e) => judge_opening(&e.name(), &e.message()),
        None => StoreRefusal::Forbidden,
    }
}

fn read_in(database: &IdbDatabase, store: &'static str, key: String, form: Form, done: impl FnOnce(Result<Option<Record>, StoreRefusal>) + 'static) {
    match ask_read(database, store, &key) {
        Ok((transaction, request)) => {
            when_over(&transaction, move |over| done(over.and_then(|()| record_read(&request, store, &key, form))));
        }
        Err(e) => done(Err(refusal_of(&e))),
    }
}

fn ask_read(database: &IdbDatabase, store: &str, key: &str) -> Result<(IdbTransaction, IdbRequest), JsValue> {
    let transaction = database.transaction_with_str(store)?;
    let request = transaction.object_store(store)?.get(&JsValue::from_str(key))?;
    Ok((transaction, request))
}

fn record_read(request: &IdbRequest, store: &str, key: &str, form: Form) -> Result<Option<Record>, StoreRefusal> {
    let value = request.result().map_err(|e| refusal_of(&e))?;
    if value.is_undefined() {
        return Ok(None);
    }
    record_in(&value, form).map(Some).map_err(|why| unreadable(store, key, why))
}

fn list_in(database: &IdbDatabase, store: &'static str, most: u32, form: Form, done: impl FnOnce(Listed) + 'static) {
    match ask_list(database, store, most) {
        Ok((transaction, keys, values)) => {
            when_over(&transaction, move |over| done(over.and_then(|()| records_read(&keys, &values, store, form))));
        }
        Err(e) => done(Err(refusal_of(&e))),
    }
}

/// The first `most` keys and records of `store`, in one transaction, so that they are of one moment and in the same order.
fn ask_list(database: &IdbDatabase, store: &str, most: u32) -> Result<(IdbTransaction, IdbRequest, IdbRequest), JsValue> {
    let transaction = database.transaction_with_str(store)?;
    let held = transaction.object_store(store)?;
    let every = JsValue::UNDEFINED;
    let keys = held.get_all_keys_with_key_and_limit(&every, most)?;
    let values = held.get_all_with_key_and_limit(&every, most)?;
    Ok((transaction, keys, values))
}

/// The records that have the form asked for. Each other one is left out, with a line in the console.
fn records_read(keys: &IdbRequest, values: &IdbRequest, store: &str, form: Form) -> Listed {
    let list = |request: &IdbRequest| request.result().and_then(|result| result.dyn_into::<Array>()).map_err(|e| refusal_of(&e));
    let (keys, values) = (list(keys)?, list(values)?);
    let records = keys.iter().zip(values.iter()).filter_map(|(key, value)| {
        let Some(key) = key.as_string() else {
            log::warn!("diacraft-web: a record of {store} has a key that is no text and is left out");
            return None;
        };
        match record_in(&value, form) {
            Ok(record) => Some((key, record)),
            Err(why) => {
                log::warn!("diacraft-web: the record \"{key}\" of {store} {why} and is left out");
                None
            }
        }
    });
    Ok(records.collect())
}

/// The object the database keeps for `record`.
fn object_of(record: &Record) -> Result<JsValue, JsValue> {
    let object = Object::new();
    for (name, field) in record {
        let value = match field {
            Field::Text(text) => JsValue::from_str(text),
            Field::Bytes(bytes) => Uint8Array::from(bytes.as_slice()).into(),
            Field::Number(number) => JsValue::from_f64(*number),
        };
        Reflect::set(&object, &JsValue::from_str(name), &value)?;
    }
    Ok(object.into())
}

/// The fields `form` asks for in `value`, or why they are not read.
fn record_in(value: &JsValue, form: Form) -> Result<Record, &'static str> {
    if !value.is_object() {
        return Err(OTHER_FORM);
    }
    form.iter()
        .map(|&(name, kind)| {
            let held = Reflect::get(value, &JsValue::from_str(name)).map_err(|_| OTHER_FORM)?;
            field_in(&held, kind).map(|field| (name, field))
        })
        .collect()
}

fn field_in(held: &JsValue, kind: Kind) -> Result<Field, &'static str> {
    match kind {
        Kind::Text => {
            if !held.is_string() {
                return Err(OTHER_FORM);
            }
            if held.unchecked_ref::<JsString>().length() > MOST_TEXT {
                return Err(NO_ROOM);
            }
            held.as_string().map(Field::Text).ok_or(OTHER_FORM)
        }
        Kind::Bytes => {
            let array = held.dyn_ref::<Uint8Array>().ok_or(OTHER_FORM)?;
            let length = usize::try_from(array.length()).map_err(|_| NO_ROOM)?;
            let mut bytes = Vec::new();
            bytes.try_reserve_exact(length).map_err(|_| NO_ROOM)?;
            bytes.resize(length, 0);
            array.copy_to(&mut bytes);
            Ok(Field::Bytes(bytes))
        }
        Kind::Number => held.as_f64().map(Field::Number).ok_or(OTHER_FORM),
    }
}
