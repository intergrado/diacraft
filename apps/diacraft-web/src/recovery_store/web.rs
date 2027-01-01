//! The browser's side of the recovery copies: its locks (`navigator.locks`), the page's clock, and when the page is hidden or left. It exists on `wasm32` only, and nothing here may panic: every
//! browser call that can fail is matched.
//!
//! A lock is held by a promise that never ends: the browser lets go of it when the page ends, however it ends, or when this page has no more use for it and ends the promise itself. The locks are
//! reached by name, as a browser may have none ([`PageSide::has_locks`]).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use diacraft_ui_egui::RecoveryStore;
use js_sys::{Array, Date, Function, Math, Object, Promise, Reflect};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast as _, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};

use super::{BEAT_MS, PageRecovery, PageSide};
use crate::browser_store::web::WebDatabase;
use crate::files::web::{call, call_async};
use crate::page::web::property;
use crate::prefs::web::LocalStorage;
use crate::web::{describe, wake};

/// The property of the page that holds the time of its newest recovery copy, as `loader.js` reads it.
const COPY_PROPERTY: &str = "diacraftCopy";

/// What the name of the lock starts with by which a page finds out which of the locks are its own.
const PAGE_LOCK: &str = "diacraft-page-";

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// What the browser holds for the store.
#[derive(Default)]
struct State {
    store: Option<Arc<PageRecovery>>,
    /// The locks this page holds or has asked for, by name.
    locks: BTreeMap<String, Lock>,
    /// How many locks have been asked for: a lock that comes after it was let go of is told from the next one of its name.
    asked: u32,
}

/// A lock this page holds or has asked for.
struct Lock {
    number: u32,
    /// What ends the promise that holds it; `None` until the browser has given it.
    end: Option<Function>,
}

/// The browser as the store sees it.
struct WebSide {
    ctx: egui::Context,
    has_locks: bool,
}

impl WebSide {
    /// Waits for `answer` without holding the page up, puts it on the channel, and goes on with the store.
    fn later<T: 'static>(&self, answer: impl Future<Output = T> + 'static) -> Receiver<T> {
        let (sender, receiver) = channel();
        let ctx = self.ctx.clone();
        spawn_local(async move {
            // The store may have dropped the channel: the answer is then for nobody.
            let _ = sender.send(answer.await);
            go_on();
            wake(Some(ctx));
        });
        receiver
    }
}

impl PageSide for WebSide {
    fn now(&self) -> f64 {
        Date::now()
    }

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a whole number from 0 to 2^53")]
    fn random(&self) -> u64 {
        (Math::random() * 9_007_199_254_740_992.0) as u64
    }

    fn has_locks(&self) -> bool {
        self.has_locks
    }

    fn held(&self) -> Receiver<Result<Vec<String>, String>> {
        self.later(async {
            let held = held_locks().await.map_err(|e| describe(&e))?;
            Ok(held.into_iter().map(|(name, _)| name).collect())
        })
    }

    fn claim(&self, id: &str) -> Receiver<bool> {
        if !self.has_locks {
            let (sender, receiver) = channel();
            let _ = sender.send(true);
            return receiver;
        }
        // Asked for now, and not when the answer is waited for.
        let asked = ask_for(id);
        self.later(is_given(asked))
    }

    fn release(&self, id: &str) {
        let lock = with(|state| state.locks.remove(id)).flatten();
        if let Some(end) = lock.and_then(|lock| lock.end)
            && let Err(e) = end.call0(&JsValue::UNDEFINED)
        {
            log::warn!("diacraft-web: a recovery copy is still held: {}", describe(&e));
        }
    }

    fn claim_again(&self, ids: Vec<String>) -> Receiver<Vec<String>> {
        let page = format!("{PAGE_LOCK}{}", self.random());
        self.later(async move {
            match claimed_again(&page, &ids).await {
                Ok(lost) => lost,
                Err(e) => {
                    log::warn!("diacraft-web: the recovery copies could not be taken again: {}", describe(&e));
                    Vec::new()
                }
            }
        })
    }

    fn show_copy(&self, written: Option<f64>) {
        let Some(window) = web_sys::window().map(JsValue::from) else { return };
        // Without locks the copy of a page that ended counts as held for three minutes more, so a reload would not offer it at once: the page says nothing then.
        let words = match written.filter(|_| self.has_locks) {
            Some(written) => {
                let time = Date::new(&JsValue::from_f64(written));
                JsValue::from_str(&format!("{:02}:{:02}", time.get_hours(), time.get_minutes()))
            }
            None => JsValue::UNDEFINED,
        };
        // `Err` only for a window that cannot be written to.
        let _ = Reflect::set(&window, &JsValue::from_str(COPY_PROPERTY), &words);
    }
}

/// The recovery copies of the page, in the browser's database. Nothing is asked of the browser yet: the window's first question is.
pub(crate) fn install(ctx: &egui::Context) -> Arc<dyn RecoveryStore> {
    let has_locks = locks().is_some();
    let side = WebSide { ctx: ctx.clone(), has_locks };
    let store = Arc::new(PageRecovery::new(Arc::new(WebDatabase::new(ctx, go_on)), Arc::new(side), Arc::new(LocalStorage)));
    let _ = with(|state| state.store = Some(store.clone()));
    if !has_locks && let Some(window) = web_sys::window() {
        let beat = Closure::<dyn FnMut()>::new(|| for_store(PageRecovery::beat));
        if let Err(e) = window.set_interval_with_callback_and_timeout_and_arguments_0(beat.as_ref().unchecked_ref(), BEAT_MS) {
            log::warn!("diacraft-web: other tabs may offer the recovery copies of this one: {}", describe(&e));
        }
        // The timer stays as long as the page does.
        beat.forget();
    }
    store
}

/// The page is being hidden or left, or is back.
pub(crate) fn leave(on: bool) {
    for_store(|store| store.leave(on));
}

/// The page is inside its `beforeunload` step: the window ends what is typed before it writes the copies.
pub(crate) fn closing(on: bool) {
    for_store(|store| store.set_closing(on));
}

/// The browser had put the page aside and shows it again.
pub(crate) fn is_back() {
    for_store(PageRecovery::is_back);
}

/// Goes on with what the store was asked, after an answer of the browser.
fn go_on() {
    for_store(PageRecovery::advance);
}

fn for_store(f: impl FnOnce(&PageRecovery)) {
    // The store asks the browser, which reaches the state again: it is out of the state by then.
    if let Some(store) = with(|state| state.store.clone()).flatten() {
        f(&store);
    }
}

/// Runs `f` on the page's state. `f` never calls anything that reaches the state again.
fn with<R>(f: impl FnOnce(&mut State) -> R) -> Option<R> {
    // A state that is in use (a call inside a call) is left alone and the work is dropped: the page has one thread, so this is a bug that must not abort.
    STATE.with(|state| state.try_borrow_mut().ok().map(|mut state| f(&mut state)))
}

/// The browser's locks, where it has them.
fn locks() -> Option<JsValue> {
    let navigator = JsValue::from(web_sys::window()?.navigator());
    property(&navigator, "locks").filter(|locks| property(locks, "request").is_some() && property(locks, "query").is_some())
}

/// Every lock that a page of this site holds, with the browser's name for the page.
async fn held_locks() -> Result<Vec<(String, String)>, JsValue> {
    let locks = locks().ok_or_else(|| JsValue::from_str("the browser has no locks"))?;
    let state = call_async(&locks, "query", &[]).await?;
    let held: Array = Reflect::get(&state, &JsValue::from_str("held"))?.dyn_into()?;
    let text = |lock: &JsValue, name: &str| property(lock, name).and_then(|value| value.as_string());
    Ok(held.iter().filter_map(|lock| Some((text(&lock, "name")?, text(&lock, "clientId").unwrap_or_default()))).collect())
}

/// Asks for the lock `name`, if nobody holds it, and holds it until it is let go of. → a promise of whether this page has it.
fn ask_for(name: &str) -> Promise {
    let number = with(|state| {
        state.asked = state.asked.wrapping_add(1);
        state.locks.insert(name.to_owned(), Lock { number: state.asked, end: None });
        state.asked
    });
    let name = name.to_owned();
    Promise::new(&mut |answer: Function, _| {
        let (given, refused) = (answer.clone(), answer);
        let held = name.clone();
        let on_lock = Closure::once_into_js(move |lock: JsValue| -> JsValue {
            let holding = if lock.is_null() || lock.is_undefined() { None } else { hold(&held, number) };
            say(&given, holding.is_some());
            holding.map_or(JsValue::UNDEFINED, JsValue::from)
        });
        let options = Object::new();
        // `Err` only for an object that cannot be written to; this one was made here.
        let _ = Reflect::set(&options, &JsValue::from_str("ifAvailable"), &JsValue::TRUE);
        let asked = locks()
            .ok_or(JsValue::UNDEFINED)
            .and_then(|locks| call(&locks, "request", &[JsValue::from_str(&name), options.into(), on_lock]))
            .and_then(|asked| asked.dyn_into::<Promise>());
        // The browser's own promise ends with the lock. One that fails was never given: a page that is on its way out gets none.
        spawn_local(async move {
            let failed = match asked {
                Ok(asked) => JsFuture::from(asked).await.is_err(),
                Err(_) => true,
            };
            if failed {
                say(&refused, false);
            }
        });
    })
}

/// The promise that holds the lock `name`, asked for as `number`; `None` when this page has let go of it meanwhile.
fn hold(name: &str, number: Option<u32>) -> Option<Promise> {
    let is_wanted = with(|state| state.locks.get(name).map(|lock| lock.number)).flatten();
    if number.is_none() || is_wanted != number {
        return None;
    }
    Some(Promise::new(&mut |end: Function, _| {
        let _ = with(|state| {
            if let Some(lock) = state.locks.get_mut(name) {
                lock.end = Some(end);
            }
        });
    }))
}

fn say(answer: &Function, given: bool) {
    // A promise that has its answer already takes no second one, and says nothing about it.
    let _ = answer.call1(&JsValue::UNDEFINED, &JsValue::from_bool(given));
}

async fn is_given(asked: Promise) -> bool {
    JsFuture::from(asked).await.is_ok_and(|answer| answer.is_truthy())
}

/// Takes those of `ids` again that nobody holds. → those that another page holds. `page` is the name of a lock that no other page asks for: who holds it is this page.
async fn claimed_again(page: &str, ids: &[String]) -> Result<Vec<String>, JsValue> {
    if !is_given(ask_for(page)).await {
        return Err(JsValue::from_str("the browser gives this page no locks"));
    }
    let held = held_locks().await;
    let lock = with(|state| state.locks.remove(page)).flatten();
    if let Some(end) = lock.and_then(|lock| lock.end) {
        end.call0(&JsValue::UNDEFINED)?;
    }
    let held = held?;
    let this = held.iter().find(|(name, _)| name == page).map(|(_, client)| client.clone());
    let mut lost = Vec::new();
    for id in ids {
        match held.iter().find(|(name, _)| name == id) {
            Some((_, client)) if Some(client) == this.as_ref() => {}
            Some(_) => lost.push(id.clone()),
            None => {
                if !is_given(ask_for(id)).await {
                    lost.push(id.clone());
                }
            }
        }
    }
    Ok(lost)
}
