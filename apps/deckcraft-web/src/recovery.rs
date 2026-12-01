//! IndexedDB bridge and autosave policy for browser-local presentations.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use deckcraft_ui_egui::{BrowserDraft, BrowserRecoveryServices, DraftAction};
use js_sys::{Array, Promise, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use wasm_bindgen_futures::JsFuture;
use web_time::Instant;

#[wasm_bindgen(inline_js = "\
export async function recovery_call(method, args) {\
  const api = window.ppt4meRecovery;\
  if (!api || typeof api[method] !== 'function') throw new Error('Browser draft storage is unavailable');\
  return api[method](...args);\
}\
")]
extern "C" {
    #[wasm_bindgen(catch)]
    fn recovery_call(method: &str, args: &Array) -> Result<Promise, JsValue>;
}

#[derive(Default)]
struct State {
    drafts: Option<Vec<BrowserDraft>>,
    pending: Option<bool>,
    fragile: bool,
    language: String,
    refresh_locale: bool,
    active_uid: Option<u64>,
    actions: Vec<(DraftAction, String)>,
    opened: Option<(String, String, Vec<u8>)>,
    errors: Vec<String>,
}

#[derive(Clone)]
pub(crate) struct Recovery {
    state: Rc<RefCell<State>>,
    tracked: Rc<RefCell<HashMap<u64, TrackedDraft>>>,
}

#[derive(Clone)]
struct TrackedDraft {
    id: String,
    revision: u64,
    saved_revision: Option<u64>,
    failed_revision: Option<u64>,
    changed_at: Instant,
    first_dirty_at: Instant,
    writing: bool,
    was_dirty: bool,
}

impl Recovery {
    pub(crate) fn new(ctx: egui::Context, restored_id: Option<String>, language: &str) -> Self {
        let state = Rc::new(RefCell::new(State {
            drafts: None, pending: restored_id.as_ref().map(|_| false), language: language.to_owned(), ..Default::default()
        }));
        let tracked = Rc::new(RefCell::new(HashMap::new()));
        let recovery = Self { state: state.clone(), tracked };
        let language = language.to_owned();
        let refresh_state = state.clone();
        let refresh_ctx = ctx.clone();
        wasm_bindgen_futures::spawn_local(async move {
            match call("list", &[JsValue::from_str(&language)]).await.and_then(parse_drafts) {
                Ok(drafts) => refresh_state.borrow_mut().drafts = Some(drafts),
                Err(error) => refresh_state.borrow_mut().errors.push(error),
            }
            refresh_ctx.request_repaint();
        });
        let fragile_state = state.clone();
        let fragile_ctx = ctx;
        wasm_bindgen_futures::spawn_local(async move {
            match call("fragile", &[]).await {
                Ok(value) => fragile_state.borrow_mut().fragile = value.as_bool().unwrap_or(true),
                Err(_) => fragile_state.borrow_mut().fragile = true,
            }
            fragile_ctx.request_repaint();
        });
        recovery
    }

    pub(crate) fn services(&self) -> BrowserRecoveryServices {
        let drafts = self.state.clone();
        let actions = self.state.clone();
        let fragile = self.state.clone();
        let pending = self.state.clone();
        BrowserRecoveryServices {
            drafts: Box::new(move |language| {
                let mut state = drafts.borrow_mut();
                if state.language != language {
                    state.language = language.to_owned();
                    state.refresh_locale = true;
                }
                state.drafts.clone()
            }),
            act: Box::new(move |action, id| actions.borrow_mut().actions.push((action, id.to_owned()))),
            fragile: Box::new(move || fragile.borrow().fragile),
            open_draft: Box::new(move || pending.borrow().pending),
        }
    }

    pub(crate) fn begin_restore(&self, ctx: &egui::Context, id: &str) {
        let state = self.state.clone();
        let id = id.to_owned();
        let ctx = ctx.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let result = async {
                let value = call("read", &[JsValue::from_str(&id)]).await?;
                if value.is_null() || value.is_undefined() {
                    return Err("That browser draft is no longer available".to_owned());
                }
                let name = get_string(&value, "name").unwrap_or_else(|| "Presentation".to_owned());
                let buffer = Reflect::get(&value, &JsValue::from_str("bytes")).map_err(js_error)?;
                let bytes = Uint8Array::new(&buffer).to_vec();
                Ok((id, name, bytes))
            }.await;
            let mut state = state.borrow_mut();
            match result {
                Ok(opened) => state.opened = Some(opened),
                Err(error) => state.errors.push(error),
            }
            state.pending = None;
            ctx.request_repaint();
        });
    }

    pub(crate) fn take_opened(&self) -> Option<(String, String, Vec<u8>)> {
        self.state.borrow_mut().opened.take()
    }

    pub(crate) fn drive(&self, app: &mut deckcraft_ui_egui::SlideApp, ctx: &egui::Context) {
        if let Some((id, name, bytes)) = self.take_opened() {
            app.open_from_host(Some(&format!("{name}.deckcraft")), &bytes);
            if let Some(uid) = app.session.active().map(|doc| doc.uid) {
                self.tracked.borrow_mut().insert(uid, TrackedDraft {
                    id, revision: 0, saved_revision: None, failed_revision: None,
                    changed_at: Instant::now(), first_dirty_at: Instant::now(), writing: false, was_dirty: false,
                });
                let mut state = self.state.borrow_mut();
                state.active_uid = Some(uid);
                state.pending = Some(true);
            }
            ctx.request_repaint();
        }
        let active_uid = app.session.active().map(|doc| doc.uid);
        {
            let mut state = self.state.borrow_mut();
            if state.active_uid != active_uid {
                state.active_uid = active_uid;
                state.pending = None;
            }
        }
        if std::mem::take(&mut self.state.borrow_mut().refresh_locale) {
            let state = self.state.clone();
            let ctx = ctx.clone();
            wasm_bindgen_futures::spawn_local(async move {
                refresh(&state).await;
                ctx.request_repaint();
            });
        }
        self.run_action(ctx);
        self.autosave(app, ctx);
        let errors = std::mem::take(&mut self.state.borrow_mut().errors);
        for error in errors {
            app.notify(error);
        }
    }

    fn run_action(&self, ctx: &egui::Context) {
        let action = self.state.borrow_mut().actions.pop();
        let Some((action, id)) = action else { return };
        let state = self.state.clone();
        let ctx = ctx.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let result: Result<(), String> = match action {
                DraftAction::Discard => call("remove", &[JsValue::from_str(&id)]).await.map(|_| ()),
                DraftAction::DiscardAll => call("clear", &[]).await.map(|_| ()),
                DraftAction::Download => download_draft(&id).await,
                DraftAction::Open => {
                    let result = read_draft(&id).await;
                    if let Ok((id, name, bytes)) = result {
                        state.borrow_mut().opened = Some((id, name, bytes));
                        Ok(())
                    } else { result.map(|_| ()) }
                }
            };
            if let Err(error) = result {
                state.borrow_mut().errors.push(error);
            } else {
                refresh(&state).await;
            }
            ctx.request_repaint();
        });
    }

    fn autosave(&self, app: &deckcraft_ui_egui::SlideApp, ctx: &egui::Context) {
        let now = Instant::now();
        for doc in app.session.documents() {
            let dirty = doc.is_dirty();
            let tracked = {
                let mut all = self.tracked.borrow_mut();
                let entry = all.entry(doc.uid).or_insert_with(|| TrackedDraft {
                    id: doc.uid.to_string(), revision: doc.revision, saved_revision: None, failed_revision: None,
                    changed_at: now, first_dirty_at: now, writing: false, was_dirty: dirty,
                });
                if entry.revision != doc.revision {
                    entry.revision = doc.revision;
                    entry.changed_at = now;
                    if app.session.active().is_some_and(|active| active.uid == doc.uid) {
                        self.state.borrow_mut().pending = Some(false);
                    }
                }
                if dirty && !entry.was_dirty {
                    entry.changed_at = now;
                    entry.first_dirty_at = now;
                    if app.session.active().is_some_and(|active| active.uid == doc.uid) {
                        self.state.borrow_mut().pending = Some(false);
                    }
                }
                entry.was_dirty = dirty;
                entry.clone()
            };
            if !dirty { continue; }
            let due = now.duration_since(tracked.changed_at) >= Duration::from_secs(2)
                || now.duration_since(tracked.first_dirty_at) >= Duration::from_secs(10);
            if !due || tracked.writing || tracked.saved_revision == Some(doc.revision) || tracked.failed_revision == Some(doc.revision) { continue; }
            let bytes = match deckcraft_engine::cmd::file::save_bytes(&doc.doc, "deckcraft") {
                Ok(bytes) => bytes,
                Err(error) => {
                    if let Some(entry) = self.tracked.borrow_mut().get_mut(&doc.uid) { entry.failed_revision = Some(doc.revision); }
                    self.state.borrow_mut().errors.push(error.to_string());
                    continue;
                }
            };
            if bytes.len() > 64 * 1024 * 1024 {
                if let Some(entry) = self.tracked.borrow_mut().get_mut(&doc.uid) { entry.failed_revision = Some(doc.revision); }
                self.state.borrow_mut().errors.push("This browser draft is larger than 64 MiB".to_owned());
                continue;
            }
            if let Some(entry) = self.tracked.borrow_mut().get_mut(&doc.uid) { entry.writing = true; }
            let state = self.state.clone();
            let tracked = self.tracked.clone();
            let id = tracked.borrow().get(&doc.uid).map(|entry| entry.id.clone()).unwrap_or_else(|| doc.uid.to_string());
            let name = doc.title();
            let uid = doc.uid;
            let revision = doc.revision;
            let is_active = app.session.active().is_some_and(|active| active.uid == uid);
            if is_active { self.state.borrow_mut().pending = Some(false); }
            let ctx = ctx.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let data = Uint8Array::from(bytes.as_slice());
                let result = call("save", &[JsValue::from_str(&id), JsValue::from_str(&name), data.into()]).await;
                if let Some(entry) = tracked.borrow_mut().get_mut(&uid) {
                    entry.writing = false;
                    if result.is_ok() {
                        entry.saved_revision = Some(revision);
                        entry.failed_revision = None;
                        entry.first_dirty_at = Instant::now();
                    } else {
                        entry.changed_at = Instant::now();
                        entry.first_dirty_at = Instant::now();
                    }
                }
                match result {
                    Ok(_) => {
                        if is_active { state.borrow_mut().pending = Some(true); }
                        refresh(&state).await;
                    }
                    Err(error) => {
                        if is_active { state.borrow_mut().pending = Some(false); }
                        state.borrow_mut().errors.push(error);
                    }
                }
                ctx.request_repaint();
            });
        }
    }
}

async fn call(method: &str, values: &[JsValue]) -> Result<JsValue, String> {
    let args = Array::new();
    for value in values { args.push(value); }
    let promise = recovery_call(method, &args).map_err(js_error)?;
    JsFuture::from(promise).await.map_err(js_error)
}

async fn refresh(state: &Rc<RefCell<State>>) {
    let language = state.borrow().language.clone();
    match call("list", &[JsValue::from_str(&language)]).await.and_then(parse_drafts) {
        Ok(drafts) => state.borrow_mut().drafts = Some(drafts),
        Err(error) => state.borrow_mut().errors.push(error),
    }
}

fn parse_drafts(value: JsValue) -> Result<Vec<BrowserDraft>, String> {
    let array: Array = value.dyn_into().map_err(js_error)?;
    let mut drafts = Vec::with_capacity(array.length() as usize);
    for item in array.iter() {
        drafts.push(BrowserDraft {
            id: get_string(&item, "id").ok_or_else(|| "A browser draft has no id".to_owned())?,
            name: get_string(&item, "name").unwrap_or_else(|| "Presentation".to_owned()),
            saved: get_string(&item, "saved").unwrap_or_default(),
        });
    }
    Ok(drafts)
}

fn get_string(value: &JsValue, key: &str) -> Option<String> {
    Reflect::get(value, &JsValue::from_str(key)).ok()?.as_string()
}

async fn read_draft(id: &str) -> Result<(String, String, Vec<u8>), String> {
    let value = call("read", &[JsValue::from_str(id)]).await?;
    if value.is_null() || value.is_undefined() { return Err("That browser draft is no longer available".to_owned()); }
    let name = get_string(&value, "name").unwrap_or_else(|| "Presentation".to_owned());
    let buffer = Reflect::get(&value, &JsValue::from_str("bytes")).map_err(js_error)?;
    Ok((id.to_owned(), name, Uint8Array::new(&buffer).to_vec()))
}

async fn download_draft(id: &str) -> Result<(), String> {
    let (_, name, bytes) = read_draft(id).await?;
    let loaded = deckcraft_engine::cmd::file::loaded_file(&format!("{name}.deckcraft"), &bytes).map_err(|error| error.to_string())?;
    let pptx = deckcraft_engine::cmd::file::save_bytes(&loaded.doc, "pptx").map_err(|error| error.to_string())?;
    let data = Uint8Array::from(pptx.as_slice());
    let args = Array::of2(&JsValue::from_str(&format!("{name}.pptx")), data.as_ref());
    let promise = recovery_call("download", &args).map_err(js_error)?;
    JsFuture::from(promise).await.map(|_| ()).map_err(js_error)
}

fn js_error(error: JsValue) -> String {
    error.as_string().unwrap_or_else(|| format!("{error:?}"))
}
